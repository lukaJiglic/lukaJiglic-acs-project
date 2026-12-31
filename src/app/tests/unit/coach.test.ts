// Spec 026, criteria 10 to 19: "Vodena igra" in the store, on the table and
// on the setup sheet, with the real engine and the shipped model in-process.
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import TableView from '../../src/components/table/TableView.vue'
import type { Explanation, Judgement } from '../../src/engine/types'
import { banner } from '../../src/explain/banner'
import { label, ownMove } from '../../src/explain/clauses'
import { gradeWord } from '../../src/explain/grades'
import { verdict, type Strictness } from '../../src/explain/judge'
import { SLOT } from '../../src/game/slots'
import { t } from '../../src/i18n'
import { useSettings } from '../../src/lib/settings'
import { idbStore } from '../../src/lib/storage'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { useTableStore } from '../../src/stores/table'
import LearnView from '../../src/views/LearnView.vue'
import PlayView from '../../src/views/PlayView.vue'
import SettingsView from '../../src/views/SettingsView.vue'
import { disposeWorkers, inProcessClient, type InProcessWorker } from './engine-helper'

const SLOW = 120_000
type Game = ReturnType<typeof useGameStore>
let db = 0
let seed = 1n

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`coach-${++db}`))
  setSleep(async () => {})
  window.location.hash = ''
  document.body.innerHTML = ''
  vi.spyOn(crypto, 'getRandomValues').mockImplementation((a) => {
    ;(a as unknown as BigUint64Array)[0] = seed
    return a
  })
})

afterEach(async () => {
  vi.restoreAllMocks()
  const game = useGameStore()
  game.leaveTable()
  for (let i = 0; i < 2000 && (i < 5 || game.busy); i++) await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
})

async function page(tune: (w: InProcessWorker) => void = () => {}) {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  tune(worker)
  game.connect(client)
  await game.hello()
  await game.init()
  await game.loadModel()
  return { game, worker }
}

async function settle(game: Game) {
  for (let i = 0; i < 5000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
    if (game.pause) game.clearPause()
    await new Promise((r) => setTimeout(r, 0))
  }
}

const explain = (game: Game) => game.request<Explanation>({ kind: 'explain' })
const agentsOwn = (e: Explanation) => e.discardChain?.map((l) => SLOT.discard(l.card)) ?? [e.choice]

/** The move the agent likes least. In the discard: the legal cards it likes least. */
async function worst(game: Game): Promise<number[]> {
  const e = await explain(game)
  const n = e.discardChain?.length ?? 1
  return [...e.actions].sort((a, b) => a.pi - b.pi).slice(0, n).map((a) => a.slot)
}

/** The bid of a contract; −1 is "naprej". */
const bidSlot = (bid: number) => (bid < 0 ? SLOT.pass : SLOT.bid(bid))

/**
 * Plays coached deals, the user as the agent would but for a bid of `bid`,
 * until the worst move at a decision in `phase` is held.
 */
async function reachStop(game: Game, phase: string, opts: { bid?: number; contract?: (c: number | null) => boolean; first?: number } = {}) {
  for (let s = opts.first ?? 1; s < 400; s++) {
    seed = BigInt(s)
    await game.start('rules', undefined, undefined, 'medium')
    await settle(game)
    while (!game.live!.isOver) {
      const { view, legal } = game.live!
      if (view.phase === phase && (opts.contract?.(view.contract) ?? true)) {
        const slots = await worst(game)
        await game.act(slots)
        if (game.held) return slots
        await settle(game)
        if (phase === 'play') continue
      } else {
        // Straight to the engine's answer: the coach is not asked about the way there.
        const bid = view.phase === 'bidding' && opts.bid !== undefined && legal.includes(bidSlot(opts.bid))
        await game.make(bid ? [bidSlot(opts.bid!)] : agentsOwn(await explain(game)))
        await settle(game)
      }
      if (phase !== 'play' && game.live!.view.phase === 'play') break
    }
  }
  throw new Error(`no stop in ${phase}`)
}

describe('criterion 11: the store judges before it acts', () => {
  it(
    'the agent’s own moves are made at once, with a tick; a bad one is held and nothing is made',
    async () => {
      const { game, worker } = await page()
      seed = 5n
      await game.start('rules', undefined, undefined, 'medium')
      await settle(game)
      expect(game.live!.info.coach).toBe('medium')
      const e = await explain(game)
      const before = worker.sent.length
      expect(await game.act(agentsOwn(e))).toBe(true)
      const kinds = worker.sent.slice(before).map((r) => r.kind)
      expect(kinds.slice(0, 2)).toEqual(['judge', 'apply'])
      expect(game.agreed).toBe(e.actions.length > 1)
      expect(game.held).toBeNull()

      const slots = await reachStop(game, 'play')
      const held = game.held!
      expect(held.slots).toEqual(slots)
      expect(game.canAct).toBe(false)
      expect(worker.sent[worker.sent.length - 1]).toMatchObject({ kind: 'coachNote', what: 'stop' })
      const state = await game.request<typeof game.live>({ kind: 'state' })
      expect(state!.view).toEqual(game.live!.view)
      expect(game.live!.info).toMatchObject({ stops: expect.any(Number), takenBack: 0 })
      expect(game.live!.info.stops).toBeGreaterThan(0)
    },
    SLOW,
  )

  it('a session that is not coached is never judged', async () => {
    const { game, worker } = await page()
    await game.start('rules')
    await settle(game)
    await game.act([game.live!.legal[0]])
    expect(worker.sent.some((r) => r.kind === 'judge' || r.kind === 'coachNote')).toBe(false)
    expect(game.live!.info.coach).toBeNull()
  })

  it(
    'the strictness decides: the same gap stops at strogo and not at blago',
    async () => {
      const { game } = await page()
      const stopped = async (coach: Strictness) => {
        let stops = 0
        for (const s of [1n, 2n, 3n]) {
          seed = s
          await game.start('rules', undefined, undefined, coach)
          await settle(game)
          while (!game.live!.isOver) {
            // The second choice of the agent where it has one.
            const e = await explain(game)
            const list = e.actions.filter((a) => a.slot !== e.choice && a.pi >= 0.01).sort((a, b) => b.pi - a.pi)
            await game.act(e.discardChain || !list.length ? agentsOwn(e) : [list[0].slot])
            if (game.held) {
              stops++
              expect(game.held.verdict.gap).toBeGreaterThanOrEqual(coach === 'strict' ? 6 : 13)
              await game.playHeld()
            }
            await settle(game)
          }
        }
        return stops
      }
      const strict = await stopped('strict')
      const mild = await stopped('mild')
      expect(strict).toBeGreaterThan(mild)
    },
    SLOW,
  )
})

describe('criterion 13: "Vzemi nazaj" and "Vseeno igraj"', () => {
  it(
    'taking back opens the decision, counts once, and the next move is judged again',
    async () => {
      const { game, worker } = await page()
      const slots = await reachStop(game, 'play')
      const { view } = game.live!
      const stops = game.live!.info.stops!
      await game.takeBack()
      expect(game.held).toBeNull()
      expect(game.canAct).toBe(true)
      expect(game.live!.view).toEqual(view)
      expect(game.live!.info).toMatchObject({ stops, takenBack: 1 })
      // A hint asked before the stop stays marked: the deal counts it.
      await game.askHint()
      expect(game.hint?.status).toBe('ready')
      // The same again: held again, counted once.
      expect(await game.act(slots)).toBe(false)
      expect(game.hint).toMatchObject({ status: 'ready', open: false })
      expect(game.live!.info).toMatchObject({ stops, takenBack: 1 })
      // Any way: made without a second question.
      const asked = worker.sent.filter((r) => r.kind === 'judge').length
      const n = worker.sent.length
      await game.playHeld()
      expect(worker.sent.filter((r) => r.kind === 'judge')).toHaveLength(asked)
      expect(worker.sent[n]).toMatchObject({ kind: 'apply', slots })
      expect(game.held).toBeNull()
    },
    SLOW,
  )
})

describe('criterion 15: every phase, with the banner’s words', () => {
  const cases: [string, string, Parameters<typeof reachStop>[2]][] = [
    ['bidding', 'bidding', {}],
    ['the contract choice', 'contractChoice', { bid: 1 }],
    ['the king call', 'kingCall', { bid: 1 }],
    ['the talon pick', 'talonPick', { bid: 1 }],
    ['the discard', 'discard', { bid: 1 }],
    ['the announcements', 'announcements', {}],
    ['card play', 'play', {}],
    ['klop', 'play', { bid: -1, contract: (c) => c === 0 }],
    ['a solo contract', 'play', { bid: 5, contract: (c) => c !== null && c >= 4 && c <= 6 }],
    ['berač', 'play', { bid: 7, contract: (c) => c === 7 }],
  ]
  it.each(cases)(
    '%s',
    async (_, phase, opts) => {
      const { game } = await page()
      const slots = await reachStop(game, phase, opts)
      const { judgement: j, verdict: v } = game.held!
      expect(j.explanation.phase).toBe(phase)
      expect([...j.steps.map((s) => s.slot)].sort()).toEqual([...slots].sort())
      const text = banner(j, v)
      expect(text).toMatch(/^Agent bi .+\. (Tvoja poteza: .+(, približno −\d+ točk.?| \(.+\))\.|Poteze ».+« skoraj nikoli ne izbere\.)$/)
      expect(text).toContain(label(j.explanation, j.steps[0].slot))
      // A rare move shows no number (reading 3), and card play none at all (D318).
      expect(/−\d/.test(text)).toBe(!v.rare && phase !== 'play')
      await game.playHeld()
      expect(game.held).toBeNull()
    },
    SLOW,
  )
})

describe('criterion 12: the banner with a number', () => {
  it('names the agent’s move, the user’s and the rounded loss', async () => {
    const { game } = await page()
    await reachStop(game, 'play')
    const j = JSON.parse(JSON.stringify(game.held!.judgement)) as Judgement
    const step = { ...j.steps[0], pi: 0.2, q: 1.2, choiceQ: 14 }
    // The network's card stayed, and the user's lost 12.8 on the redrawn hands.
    j.explanation.play = { decider: 'network', network: j.explanation.choice, draws: 32, pool: 0, guessed: false, better: 0, worse: 0, cards: [{ slot: step.slot, loss: 12.8, error: 2, better: 4, worse: 20 }] }
    const says = `Agent bi igral: ${label(j.explanation, j.explanation.choice)}.`
    const own = `${says} Tvoja poteza: ${ownMove(j)}`
    const v = verdict({ ...j, steps: [step] })
    // Card play: the word, no number (D318).
    expect(v).toMatchObject({ rare: false, points: null, grade: 'mistake' })
    expect(banner({ ...j, steps: [step] }, v)).toBe(`${own} (${gradeWord(v)}).`)
    const before = verdict({ ...j, explanation: { ...j.explanation, phase: 'bidding', play: null }, steps: [step] })
    expect(before.points).toBe(13)
    expect(banner({ ...j, steps: [step] }, before)).toBe(`${own}, približno −13 točk.`)
    expect(banner({ ...j, steps: [step] }, { ...v, kind: 'unjudged' })).toContain('agent ne zna oceniti')
    // Spec 040, criterion 11: where the search changed the card, the banner says so.
    const changed = { ...j, explanation: { ...j.explanation, play: { ...j.explanation.play!, decider: 'search' as const, network: step.slot, better: 11, worse: 5 } } }
    expect(banner({ ...changed, steps: [step] }, v)).toMatch(/^Agent bi .*Mreža sama bi igrala: .*boljša 11-krat, slabša 5-krat.*Tvoja poteza: /)
    // Spec 047: so does a search before the first card.
    const [first, second] = [SLOT.packet(0), SLOT.packet(1)]
    const actions = [{ slot: first, pi: 0.7, q: 3, choosable: true }, { slot: second, pi: 0.3, q: 2, choosable: true }]
    const talon = { ...j.explanation, phase: 'talonPick' as const, play: { ...changed.explanation.play, network: first }, actions, choice: second }
    expect(banner({ ...j, explanation: talon, steps: [{ ...step, slot: first, choice: second }] }, v)).toMatch(/^Agent bi .*Mreža sama bi izbrala: .*boljša 11-krat, slabša 5-krat, sicer enaka\. Tvoja poteza: /)
  }, SLOW)
})

describe('criteria 16 and 18: the reload and the snapshot', () => {
  it(
    'a reload at the banner comes back to the open decision; the stop stays counted',
    async () => {
      const { game } = await page()
      await reachStop(game, 'play')
      const { view, info } = game.live!
      setActivePinia(createPinia())
      const next = (await page()).game
      expect(next.resumable).toMatchObject({ mode: 'coached' })
      expect(await next.resume()).toBe(true)
      expect(next.held).toBeNull()
      expect(next.live!.view).toEqual(view)
      expect(next.live!.info).toMatchObject({ coach: 'medium', stops: info.stops, takenBack: 0 })
      await settle(next)
      expect(next.canAct).toBe(true)
    },
    SLOW,
  )

  it('leaving the table at the banner makes nothing', async () => {
    const { game } = await page()
    await reachStop(game, 'bidding')
    const { view } = game.live!
    game.leaveTable()
    expect(game.held).toBeNull()
    game.sit()
    await game.resume()
    expect(game.live!.view).toEqual(view)
  }, SLOW)

  it('an answer that comes after the table was left makes nothing', async () => {
    const { game, worker } = await page()
    await game.start('rules', undefined, undefined, 'medium')
    await settle(game)
    const going = game.act(agentsOwn(await explain(game)))
    game.leaveTable()
    expect(await going).toBe(false)
    expect(worker.sent.some((r) => r.kind === 'apply')).toBe(false)
  })
})

describe('reading 8 and criterion 19: the coach is the model', () => {
  it('with bots of the level Agent: the session starts, is resumed, and stays coached', async () => {
    const { game } = await page()
    await game.start('net', 0, undefined, 'strict')
    await settle(game)
    expect(game.live!.info).toMatchObject({ level: 'net', coach: 'strict' })
    expect(await game.act(agentsOwn(await explain(game)))).toBe(true)
    await settle(game)
    setActivePinia(createPinia())
    const next = (await page()).game
    expect(await next.resume()).toBe(true)
    await settle(next)
    expect(next.live!.info).toMatchObject({ level: 'net', coach: 'strict' })
    expect(next.coachOff).toBe(false)
  }, SLOW)

  it('the tick and the word about the coach end with the deal and the session', async () => {
    const { game } = await page()
    await game.start('rules', undefined, undefined, 'medium')
    await settle(game)
    while (!game.live!.isOver) {
      await game.make(agentsOwn(await explain(game)))
      await settle(game)
    }
    game.agreed = true
    await game.nextDeal()
    expect(game.agreed).toBe(false)
    game.agreed = true
    game.coachOff = true
    await game.start('rules', undefined, undefined, 'medium')
    expect(game.agreed).toBe(false)
    expect(game.coachOff).toBe(false)
  }, SLOW)

  it('a model that fails on a resumed session: the deal goes on without the coach and says so', async () => {
    const { game } = await page()
    await game.start('rules', undefined, undefined, 'medium')
    await settle(game)
    setActivePinia(createPinia())
    const next = (await page((w) => (w.modelFails = true))).game
    expect(await next.resume()).toBe(true)
    expect(next.notice).toBeNull()
    expect(next.coachOff).toBe(true) // before the first move
    await settle(next)
    const before = next.live!.view
    expect(await next.act([next.live!.legal[0]])).toBe(true)
    expect(next.coachOff).toBe(true)
    expect(next.live!.view).not.toEqual(before)
  })

  it('a resumed coached session waits for the model', async () => {
    const { game } = await page()
    await game.start('rules', undefined, undefined, 'strict')
    await settle(game)
    setActivePinia(createPinia())
    const next = useGameStore()
    next.connect(inProcessClient().client)
    await next.hello()
    await next.init()
    const resumed = next.resume()
    await flushPromises()
    expect(next.waitingModel).toBe(true)
    expect(next.live).toBeNull()
    await next.loadModel()
    expect(await resumed).toBe(true)
    expect(next.live!.info.coach).toBe('strict')
  })
})

describe('criterion 10: the hub, the setup sheet and the strictness', () => {
  it('the hub leads to "Vodena igra" and "Pregledi"', async () => {
    const w = mount(LearnView)
    await w.find('[data-test=learn-coached]').trigger('click')
    expect(window.location.hash).toBe('#/vodena-igra')
    await w.find('[data-test=learn-reviews]').trigger('click')
    expect(window.location.hash).toBe('#/pregledi')
  })

  it('the sheet shows one sentence, the strictness and "Začni"; the choice is kept and starts the session', async () => {
    const { game } = await page()
    const w = mount(PlayView, { props: { coached: true }, attachTo: document.body })
    await flushPromises()
    expect(w.find('[data-test=coach-intro]').text()).toBe(t('coach.intro'))
    expect(w.find('[data-test=strictness-medium]').attributes('aria-pressed')).toBe('true')
    await w.find('[data-test=strictness-strict]').trigger('click')
    expect(useSettings().strictness.value).toBe('strict')
    expect(w.find('[data-test=strictness-hint]').text()).toContain('6')
    useTableStore().level = 'rules'
    await w.find('[data-test=start]').trigger('click')
    for (let i = 0; i < 200 && !game.live; i++) await new Promise((r) => setTimeout(r, 0))
    expect(game.live!.info.coach).toBe('strict')
    expect(w.find('[data-test=mode-badge]').text()).toBe('Vodena')
    w.unmount()
    // "Igra" does not show the coached table, and "Vodena igra" does.
    const play = mount(PlayView)
    expect(play.find('[data-test=table]').exists()).toBe(false)
    expect(play.find('[data-test=setup]').exists()).toBe(true)
    expect(play.find('[data-test=coach-intro]').exists()).toBe(false)
    play.unmount()
    const again = mount(PlayView, { props: { coached: true } })
    expect(again.find('[data-test=table]').exists()).toBe(true)
    again.unmount()
  })

  it('without the model it says so and does not start', async () => {
    await page((w) => (w.modelFails = true))
    const w = mount(PlayView, { props: { coached: true } })
    expect(w.find('[data-test=coach-no-model]').text()).toBe(t('coach.noModel'))
    expect(w.find('[data-test=start]').attributes('disabled')).toBeDefined()
    w.unmount()
  })

  it('Settings hold the strictness too; an unknown stored value is the default', async () => {
    const w = mount(SettingsView)
    await w.find('[data-test=coach-settings] [data-test=strictness-mild]').trigger('click')
    expect(useSettings().strictness.value).toBe('mild')
    w.unmount()
    localStorage.setItem('tarok.settings', JSON.stringify({ strictness: 'brutal' }))
    expect(useSettings().strictness.value).toBe('medium')
  })
})

describe('criteria 11 to 14: the table', () => {
  async function tableAtStop(phase: string, opts = {}) {
    const { game } = await page()
    useSettings().confirmPlay.value = true
    const slots = await reachStop(game, phase, opts)
    await game.takeBack()
    const w = mount(TableView, { attachTo: document.body })
    await flushPromises()
    return { game, w, slots }
  }
  async function until(f: () => boolean) {
    for (let i = 0; i < 2000 && !f(); i++) await new Promise((r) => setTimeout(r, 0))
    expect(f()).toBe(true)
  }

  it(
    'the banner stands in the strip’s place; the lifted card stays; "Zakaj?" counts no hint',
    async () => {
      const { game, w, slots } = await tableAtStop('play')
      const card = w.find(`[data-test=hand] button[data-slot="${slots[0]}"]`)
      await card.trigger('click')
      await card.trigger('click')
      await until(() => w.find('[data-test=coach-banner]').exists())
      expect(w.find('[data-test=strip]').exists()).toBe(false)
      const hints = game.live!.info.hints // the test's own questions to the engine
      expect(w.find('[data-test=coach-text]').text()).toBe(banner(game.held!.judgement, game.held!.verdict))
      expect(document.activeElement?.getAttribute('data-test')).toBe('coach-banner')
      expect(useTableStore().lifted).toBe(slots[0] - SLOT.play(0))

      await w.find('[data-test=coach-why]').trigger('click')
      expect(w.find('[data-test=explain]').exists()).toBe(true)
      // Nothing was made yet, so the panel does not say it was.
      expect(w.find('[data-id=R1]').exists()).toBe(false)
      await w.find('[data-test=explain-more]').trigger('click')
      expect(w.findAll('[data-test=choice-tag]')).toHaveLength(1)
      expect(w.findAll('[data-test=own-tag]')).toHaveLength(1)
      const row = w.find('[data-test=own-tag]').element.closest('[data-slot]')!
      expect(row.getAttribute('data-slot')).toBe(String(slots[0]))
      await w.find('[data-test=explain-close]').trigger('click')
      expect(w.find('[data-test=explain]').exists()).toBe(false)
      expect((await game.request<typeof game.live>({ kind: 'state' }))!.info.hints).toBe(hints)

      await w.find('[data-test=coach-back]').trigger('click')
      await until(() => !game.busy)
      expect(w.find('[data-test=coach-banner]').exists()).toBe(false)
      expect(useTableStore().lifted).toBe(slots[0] - SLOT.play(0))
      await until(() => document.activeElement?.getAttribute('data-slot') === String(slots[0]))

      // Esc is the safe answer too.
      await game.act(slots)
      await until(() => w.find('[data-test=coach-banner]').exists())
      await w.find('[data-test=coach-banner]').trigger('keydown', { key: 'Escape' })
      await until(() => !game.held && !game.busy)

      await w.find('[data-test=play-card], [data-test=hand] button[aria-pressed=true]').trigger('click')
      await until(() => w.find('[data-test=coach-banner]').exists())
      await w.find('[data-test=coach-play]').trigger('click')
      await until(() => !game.held && !game.busy)
      expect(useTableStore().lifted).toBeNull()
      await until(() => document.activeElement?.getAttribute('data-test') === 'strip')
      w.unmount()
    },
    SLOW,
  )

  it(
    'the discard tray stays after "Vzemi nazaj"',
    async () => {
      const { game, w, slots } = await tableAtStop('discard', { bid: 1 })
      for (const s of slots) await w.find(`[data-test=hand] button[data-slot="${s}"]`).trigger('click')
      const tray = [...useTableStore().tray]
      expect(tray).toHaveLength(slots.length)
      await w.find('[data-test=discard-confirm]').trigger('click')
      await until(() => w.find('[data-test=coach-banner]').exists())
      // Locked while the banner asks: "Vseeno igraj" lays away what is shown.
      expect(w.find('.tray-card').attributes('disabled')).toBeDefined()
      await w.find('[data-test=coach-back]').trigger('click')
      await until(() => !game.busy)
      expect(useTableStore().tray).toEqual(tray)
      expect(w.find('.tray-card').attributes('disabled')).toBeUndefined()
      w.unmount()
    },
    SLOW,
  )
})

describe('reading 9: the note of D98', () => {
  it('stands in a coached session with rule bots too: the coach is the network', async () => {
    const { game } = await page()
    const { PRESETS, rulesText } = await import('../../src/lib/rules')
    const App = (await import('../../src/App.vue')).default
    const { navigate } = await import('../../src/lib/router')
    for (const [coach, noted] of [['medium', true], [undefined, false]] as const) {
      // pagat.com: the shipped network was not trained with its S6 a.
      await game.start('rules', undefined, rulesText(PRESETS.pagat), coach)
      navigate('sessionRules')
      const w = mount(App)
      await flushPromises()
      expect(w.findAll('[data-test=untrained]').length > 0).toBe(noted)
      w.unmount()
    }
    navigate('home')
  })
})
