// Spec 028, criteria 10 to 12: the rule cards on the table (once per rule
// and device, one at a time, the coach first, "Več", "Ne kaži več"), the
// switch in the settings and the list "Pravila na karticah". With the real
// engine in-process; written before the code.
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { gsap } from 'gsap'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import TableView from '../../src/components/table/TableView.vue'
import type { Explanation, TableState } from '../../src/engine/types'
import { RULE_CARDS, ruleCard } from '../../src/game/rule-cards'
import { SLOT } from '../../src/game/slots'
import { SETTINGS_KEY, useSettings } from '../../src/lib/settings'
import { idbStore } from '../../src/lib/storage'
import { DEFAULT_RULES, rulesText } from '../../src/lib/rules'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { useRulesStore } from '../../src/stores/rules'
import LearnView from '../../src/views/LearnView.vue'
import RulesView from '../../src/views/RulesView.vue'
import SettingsView from '../../src/views/SettingsView.vue'
import { disposeWorkers, inProcessClient, type InProcessWorker } from './engine-helper'

type Game = ReturnType<typeof useGameStore>
/** A deal of the rule bots that becomes klop when the user passes and bids klop (see rule-cards.test.ts). */
const KLOP_SEED = 7n
const CARD = '[data-test=rule-card]'
let db = 0

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`rule-cards-${++db}`))
  setSleep(async () => {})
  // The shared setup turns the cards off for the other tests; here is a new device.
  localStorage.clear()
  document.body.innerHTML = ''
  vi.spyOn(crypto, 'getRandomValues').mockImplementation((a) => {
    ;(a as unknown as BigUint64Array)[0] = KLOP_SEED
    return a
  })
})

const open: VueWrapper[] = []
afterEach(async () => {
  open.splice(0).forEach((w) => w.unmount())
  vi.restoreAllMocks()
  useGameStore().leaveTable()
  await ticks(50)
  disposeWorkers()
})

const ticks = async (n: number) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setTimeout(r, 0))
}
const saved = () => JSON.parse(localStorage.getItem(SETTINGS_KEY) ?? '{}') as { ruleCards?: boolean; seenCards?: string[] }

async function engine(): Promise<{ game: Game; worker: InProcessWorker }> {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  game.connect(client)
  await game.hello()
  await game.init()
  return { game, worker }
}

function table(): VueWrapper {
  const w = mount(TableView, { attachTo: document.body })
  open.push(w)
  return w
}

/** Lets the bots and the user's bids go on until `there`, or the bots wait for a card. */
async function until(game: Game, there: () => boolean) {
  for (let i = 0; i < 3000 && !there(); i++) {
    if (game.canAct) {
      const { legal } = game.live!
      const slot = [SLOT.pass, SLOT.bid(0)].find((s) => legal.includes(s)) ?? legal[0]
      await game.act([slot])
    }
    await ticks(1)
  }
  expect(there()).toBe(true)
}

/** A klop dealt and bid at the mounted table; the card "Klop" is open. */
async function klop(rules?: string) {
  const { game, worker } = await engine()
  await game.start('rules', undefined, rules)
  const w = table()
  await until(game, () => game.card === 'klop')
  await nextTick()
  return { game, worker, w }
}

/** The live state with one more finished trick: škis, mond and pagat, in a normal game. */
function trulaTrick(game: Game): TableState {
  const st = structuredClone(JSON.parse(JSON.stringify(game.live))) as TableState
  st.view.contract = 2
  st.view.phase = 'play'
  st.view.tricks.push({ leader: 0, cards: [21, 20, 0, 5], winner: 2, gift: null })
  return st
}

describe('criterion 11: the card on the table', () => {
  it('stands in the place of the strip, above the hand, with title, sentences and three ways on', async () => {
    const { w } = await klop()
    const card = w.find(CARD)
    const text = ruleCard('klop', DEFAULT_RULES)
    expect(card.find('h2').text()).toBe(text.title)
    expect(card.findAll('p').map((p) => p.text())).toEqual(text.sentences)
    expect(w.find('[data-test=strip]').exists()).toBe(false)
    const hand = w.find('[data-test=hand]').element
    expect(hand.contains(card.element)).toBe(false)
    expect(card.element.compareDocumentPosition(hand) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    for (const b of ['close', 'more', 'off']) expect(card.find(`[data-test=rule-card-${b}]`).exists(), b).toBe(true)
    expect(card.attributes('role')).toBe('dialog')
    expect(card.element.getAttribute('aria-labelledby')).toBe(card.find('h2').attributes('id'))
  })

  it('takes the focus; closing it, also by Esc, gives it back to the strip', async () => {
    const { w } = await klop()
    expect(document.activeElement).toBe(w.find(CARD).element)
    await w.find(CARD).trigger('keydown', { key: 'Escape' })
    await flushPromises()
    expect(w.find(CARD).exists()).toBe(false)
    expect(document.activeElement).toBe(w.find('[data-test=strip]').element)
  })

  it('leaves the focus where it is when a sheet lies over the table', async () => {
    const { game } = await engine()
    await game.start('rules')
    document.body.insertAdjacentHTML('beforeend', '<div data-test="sheet"><button id="there">x</button></div>')
    const there = document.getElementById('there')!
    const w = table()
    there.focus()
    game.setLive(trulaTrick(game))
    await nextTick()
    expect(w.find(CARD).exists()).toBe(true)
    expect(document.activeElement).toBe(there)
  })

  it('the bots wait while it is open, and go on when it is closed', async () => {
    const { game, worker, w } = await klop()
    if (game.live!.toAct === 0) await game.act([game.live!.legal[0]])
    // The next card of the rules (a seeded deal): open one by hand if none is.
    if (!game.card) game.cards = ['valat']
    await until(game, () => game.live!.toAct !== 0 && !!game.card)
    await ticks(5)
    const before = worker.sent.length
    await ticks(30)
    expect(worker.sent.length).toBe(before)
    game.closeCard()
    await ticks(30)
    expect(worker.sent.length).toBeGreaterThan(before)
    expect(w.find(CARD).exists()).toBe(false)
  })

  it('the user may act without closing it: the action closes it', async () => {
    const { game } = await klop()
    if (game.live!.toAct !== 0) {
      game.closeCard()
      await until(game, () => game.canAct)
      game.cards = ['klop']
      await nextTick()
    }
    expect(game.canAct).toBe(true)
    await game.act([game.live!.legal[0]])
    expect(game.card).not.toBe('klop')
  })

  it('the trick it is about stays until it is closed, and the result sheet waits', async () => {
    const { game } = await engine()
    await game.start('rules')
    const w = table()
    const flight = vi.spyOn(gsap, 'to')
    game.setLive(trulaTrick(game))
    // The pause of the trick is over by now.
    await ticks(10)
    expect(game.pause?.trick.cards).toEqual([21, 20, 0, 5])
    // Nor do its cards fly to the winner under the open card.
    expect(w.findAll('[data-test=trick] .slot')).toHaveLength(4)
    expect(flight).not.toHaveBeenCalled()
    expect(game.card).toBe('trula-v-stihu')
    // Two at once: the second waits (criterion 11).
    expect(w.findAll(CARD)).toHaveLength(1)
    game.closeCard()
    await nextTick()
    expect(game.card).toBe('mondfang')
    expect(w.find(`${CARD} h2`).text()).toBe(ruleCard('mondfang', DEFAULT_RULES).title)
    expect(document.activeElement).toBe(w.find(CARD).element)
    expect(game.pause).not.toBeNull()
    game.closeCard()
    await nextTick()
    expect(game.pause).toBeNull()
    expect(game.card).toBeNull()
  })

  it('the result sheet comes after the card of the last trick', async () => {
    const { game, w } = await klop()
    game.closeCard()
    await until(game, () => !!game.live!.isOver)
    await ticks(10)
    await nextTick()
    expect(game.card).toBe('radelc')
    expect(w.find('[data-test=result]').exists()).toBe(false)
    await w.find('[data-test=rule-card-close]').trigger('click')
    await flushPromises()
    expect(w.find('[data-test=result]').exists()).toBe(true)
  })
})

describe('a card and the end of the deal', () => {
  /** The deal played to its end; the card "Radelc" is open on it. */
  async function over() {
    const { game, w } = await klop()
    game.closeCard()
    await until(game, () => !!game.live!.isOver)
    await ticks(10)
    await nextTick()
    expect(game.card).toBe('radelc')
    await w.find('[data-test=score]').trigger('click')
    return { game, w }
  }

  it('the next deal, begun from the score, starts without the old card, trick and sheet', async () => {
    const { game, w } = await over()
    await w.find('[data-test=next-deal]').trigger('click')
    await until(game, () => game.live!.info.deal === 2)
    await flushPromises()
    expect(game.card).not.toBe('radelc')
    expect(game.pause?.trick ?? null).toBeNull()
    expect(w.find('[data-test=sheet]').exists()).toBe(false)
    await until(game, () => game.canAct || !!game.card || !!game.live!.isOver)
  })

  it('the end of the session drops the cards', async () => {
    const { game } = await over()
    game.cards.push('valat')
    await game.endSession()
    expect(game.cards).toEqual([])
    expect(saved().seenCards).not.toContain('valat')
  })
})

describe('the finished trick at "počasi"', () => {
  it('stays on the table until the tap', async () => {
    const { game } = await engine()
    useSettings().speed.value = 'pocasi'
    useSettings().ruleCards.value = false
    await game.start('rules')
    table()
    const flight = vi.spyOn(gsap, 'to')
    game.setLive(trulaTrick(game))
    await ticks(3)
    expect(game.pause?.tap).toBe(true)
    expect(flight).not.toHaveBeenCalled()
    useSettings().speed.value = 'normalno'
    game.clearPause()
    setSleep(() => new Promise(() => {}))
    const st = trulaTrick(game)
    game.setLive(st)
    await ticks(3)
    expect(flight).toHaveBeenCalledTimes(1)
  })
})

describe('a double tap on "Zapri"', () => {
  it('leaves the next card open and unread cards unclosed', async () => {
    const { game } = await engine()
    await game.start('rules')
    const w = table()
    game.setLive(trulaTrick(game))
    await nextTick()
    await w.find('[data-test=rule-card-close]').trigger('click')
    await w.find('[data-test=rule-card-close]').trigger('click')
    expect(game.card).toBe('mondfang')
    vi.spyOn(Date, 'now').mockReturnValue(Date.now() + 1000)
    await w.find('[data-test=rule-card-close]').trigger('click')
    expect(game.card).toBeNull()
  })
})

describe('criterion 11 and reading 6: once per rule and device', () => {
  it('is kept in localStorage: not again in a new session, nor after a reload', async () => {
    const { game } = await klop()
    expect(saved().seenCards).toEqual(['klop'])
    game.closeCard()
    for (let load = 0; load < 2; load++) {
      if (load === 1) {
        open.splice(0).forEach((w) => w.unmount())
        await ticks(20)
        setActivePinia(createPinia())
      }
      const again = load === 0 ? game : (await engine()).game
      await again.start('rules')
      if (load === 1) table()
      await until(again, () => again.live!.view.contract === 0)
      expect(again.card).toBeNull()
    }
  })

  it('a card that waited is shown later, also after the table was left; the one shown is not', async () => {
    const { game } = await engine()
    await game.start('rules')
    table()
    game.setLive(trulaTrick(game))
    await nextTick()
    expect(saved().seenCards).toEqual(['trula-v-stihu'])
    game.stop()
    expect(game.card).toBe('mondfang')
    // A new session starts with none waiting.
    await game.start('rules')
    expect(game.card).toBeNull()
  })

  it('a list of an older or a broken version counts as empty', () => {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify({ speed: 'hitro', seenCards: 'klop' }))
    const s = useSettings()
    expect(s.seenCards.value).toEqual([])
    expect(s.ruleCards.value).toBe(true)
  })
})

describe('reading 6: "Ne kaži več" and the switch', () => {
  it('"Ne kaži več" turns every card off, those that wait too', async () => {
    const { game } = await engine()
    await game.start('rules')
    const w = table()
    game.setLive(trulaTrick(game))
    await nextTick()
    await w.find('[data-test=rule-card-off]').trigger('click')
    await flushPromises()
    expect(useSettings().ruleCards.value).toBe(false)
    expect(w.find(CARD).exists()).toBe(false)
    expect(game.pause).toBeNull()
    expect(document.activeElement).toBe(w.find('[data-test=strip]').element)
    await game.start('rules')
    await until(game, () => game.live!.view.contract === 0)
    expect(game.card).toBeNull()
  })

  it('the switch in the settings turns them off, and on again they are shown again', async () => {
    const { game } = await klop()
    game.closeCard()
    const settings = mount(SettingsView)
    open.push(settings)
    const box = settings.find<HTMLInputElement>('[data-test=rule-cards-switch] input')
    expect(box.element.checked).toBe(true)
    await box.setValue(false)
    expect(saved().ruleCards).toBe(false)
    expect(saved().seenCards).toEqual(['klop'])
    await box.setValue(true)
    expect(saved()).toMatchObject({ ruleCards: true, seenCards: [] })
    await game.start('rules')
    await until(game, () => game.card === 'klop')
  })
})

describe('criterion 12: the coach comes first', () => {
  it('while the banner holds an action the card waits; it is back when the move is taken back, and gone when it is made', async () => {
    const { game } = await engine()
    await game.loadModel()
    await game.start('rules', undefined, undefined, 'strict')
    const w = table()
    // The agent's least liked move at the user's decisions, until the coach holds one.
    for (let i = 0; i < 200 && !game.held; i++) {
      await until(game, () => game.canAct)
      const { actions, discardChain } = await game.request<Explanation>({ kind: 'explain' })
      game.cards = ['klop']
      await nextTick()
      expect(w.find(CARD).exists()).toBe(true)
      const n = discardChain?.length ?? 1
      await game.act([...actions].sort((a, b) => a.pi - b.pi).slice(0, n).map((a) => a.slot))
      if (game.live!.isOver) await game.nextDeal()
    }
    expect(game.held).not.toBeNull()
    await nextTick()
    expect(w.find('[data-test=coach-banner]').exists()).toBe(true)
    expect(w.find(CARD).exists()).toBe(false)
    await w.find('[data-test=coach-back]').trigger('click')
    await flushPromises()
    expect(w.find(CARD).exists()).toBe(true)
    expect(game.canAct).toBe(true)
    await game.make([game.live!.legal[0]])
    expect(game.cards).not.toContain('klop')
  }, 60_000)
})

describe('criterion 10: "Več" and the list', () => {
  it('"Več" opens the card in the list of the session’s rules, under those rules', async () => {
    const session = { ...DEFAULT_RULES, S28: 'a' }
    const { game, w } = await klop(rulesText(session))
    expect(w.find(CARD).text()).toContain('več kot 35 točk')
    await w.find('[data-test=rule-card-more]').trigger('click')
    expect(window.location.hash).toBe('#/pravila-seje')
    expect(game.card).toBeNull()
    const list = mount(RulesView, { props: { session }, attachTo: document.body })
    open.push(list)
    await flushPromises()
    const card = list.find('#pravilo-klop')
    expect(document.activeElement).toBe(card.element)
    expect(card.text()).toContain('več kot 35 točk')
  })

  it('the list has the eleven cards, in the rules of the next session, and follows them', async () => {
    const w = mount(RulesView)
    open.push(w)
    const section = w.find('[data-test=rule-cards]')
    expect(section.attributes('aria-hidden')).toBeUndefined()
    expect(section.find('h2').text()).toBe('Pravila na karticah')
    expect(section.findAll('article').map((a) => a.attributes('id'))).toEqual(RULE_CARDS.map((id) => `pravilo-${id}`))
    for (const id of RULE_CARDS) {
      const { title, sentences } = ruleCard(id, DEFAULT_RULES)
      const card = section.find(`#pravilo-${id}`)
      expect(card.find('h3').text()).toBe(title)
      expect(card.findAll('p').map((p) => p.text())).toEqual(sentences)
    }
    useRulesStore().set('S29', 'b')
    await nextTick()
    expect(section.find('#pravilo-mondfang').text()).toContain('−21')
  })

  it('the hub links to the list', async () => {
    const hub = mount(LearnView)
    open.push(hub)
    await hub.find('[data-test=learn-rule-cards]').trigger('click')
    expect(window.location.hash).toBe('#/pravila')
    const w = mount(RulesView, { attachTo: document.body })
    open.push(w)
    await flushPromises()
    expect(document.activeElement).toBe(w.find('[data-test=rule-cards] h2').element)
  })
})
