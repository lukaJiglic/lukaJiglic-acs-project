// Spec 025, criteria 13, 16, 18 to 20, 22: the panel at the table and in the
// review, on real decisions from the engine in-process. Written from the
// criteria.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterAll, beforeEach, describe, expect, it } from 'vitest'
import DealReviewSections from '../../src/components/table/DealReviewSections.vue'
import ExplainPanel from '../../src/components/table/ExplainPanel.vue'
import TableView from '../../src/components/table/TableView.vue'
import { EngineHost } from '../../src/engine/host'
import type { RequestBody } from '../../src/engine/protocol'
import type { DealReview, Explanation, TableState } from '../../src/engine/types'
import { SHIPPED_SIGNALS } from '../../src/model/shipped'
import { explainPanel } from '../../src/explain/clauses'
import { bidRows } from '../../src/game/review'
import { SLOT } from '../../src/game/slots'
import { t } from '../../src/i18n'
import { useGameStore } from '../../src/stores/game'
import { useTableStore } from '../../src/stores/table'
import { loadModule, modelFile, Picker } from './engine-helper'

const host = new EngineHost(loadModule())
host.setModel(modelFile().bytes, 'shipped', modelFile().sha256, SHIPPED_SIGNALS)
afterAll(() => host.dispose())
const ask = <T,>(body: RequestBody) => structuredClone(host.handle({ ...body, id: 1 })) as T

beforeEach(() => {
  setActivePinia(createPinia())
  document.body.innerHTML = ''
})

/** Plays on from a fresh session; `at` sees every state of the user's turn, true stops. */
function playUntil(seed: string, at: (st: TableState) => boolean): TableState {
  const pick = new Picker(BigInt(seed))
  let st = ask<TableState>({ kind: 'start', seed, level: 'rules' })
  while (!st.isOver) {
    if (st.toAct !== 0) st = ask<TableState>({ kind: 'botStep' })
    else if (at(st)) return st
    else {
      const slots = st.view.phase === 'discard' ? st.legal.slice(0, st.view.packetSize!) : [st.legal[pick.index(st.legal.length)]]
      st = ask<TableState>({ kind: 'apply', slots })
    }
  }
  return st
}

/** A state of the user's turn in `phase`, from the first deal that has one. */
function stateIn(phase: string): TableState {
  for (let seed = 1; seed < 300; seed++) {
    const st = playUntil(String(seed), (s) => s.view.phase === phase && s.legal.length > 1)
    if (!st.isOver) return st
  }
  throw new Error(`no ${phase}`)
}

/** The table on `st`, with the store's engine in-process. */
function table(st: TableState): { w: VueWrapper; game: ReturnType<typeof useGameStore>; sent: string[] } {
  const game = useGameStore()
  const sent: string[] = []
  game.request = (async (body: RequestBody) => {
    sent.push(body.kind)
    return ask(body)
  }) as typeof game.request
  game.save = async () => {}
  game.live = st
  game.model = { state: 'ready', name: 'shipped', rules: null }
  game.signals = SHIPPED_SIGNALS
  return { w: mount(TableView, { attachTo: document.body }), game, sent }
}

describe('criteria 18 and 19: "Namig"', () => {
  it('says that the model loads, then offers the hint; a failed model offers nothing', async () => {
    const { w, game } = table(stateIn('play'))
    game.model.state = 'loading'
    await flushPromises()
    expect(w.find('[data-test=hint]').exists()).toBe(false)
    expect(w.find('[data-test=hint-wait]').text()).toBe('nalaganje modela')
    game.model.state = 'ready'
    await flushPromises()
    expect(w.find('[data-test=hint]').text()).toBe('Namig')
    expect(w.find('[data-test=explain]').exists()).toBe(false)
    game.model.state = 'failed'
    await flushPromises()
    expect(w.find('[data-test=hint]').exists()).toBe(false)
    expect(w.find('[data-test=hint-wait]').exists()).toBe(false)
  })

  it.each(['bidding', 'contractChoice', 'kingCall', 'talonPick', 'discard', 'announcements', 'play'])(
    '%s: a tap opens layer 1 and marks the choice with a word',
    async (phase) => {
      const { w, game } = table(stateIn(phase))
      await w.find('[data-test=hint]').trigger('click')
      await flushPromises()
      const e = game.hint!.explanation!
      const panel = w.find('[data-test=explain]')
      const ids = panel.findAll('[data-test=layer1] [data-test=clause]').map((c) => c.attributes('data-id'))
      expect(ids).toContain('T1')
      expect(ids).toContain('T9')
      expect(panel.find('[data-test=layer2]').exists()).toBe(false)
      const chosen = e.discardChain ? e.discardChain.map((l) => 23 + l.card) : [e.choice]
      const tags = w.findAll('[data-test=agent-tag]')
      expect(tags.map((x) => x.text())).toEqual(chosen.map(() => 'agent'))
      for (const slot of chosen) expect(w.find(`button.agent[data-slot="${slot}"]`).exists(), `slot ${slot}`).toBe(true)
      expect(w.findAll('button.agent')).toHaveLength(chosen.length)
      // The panel lies in the seats' part of the table, not in the hand's.
      expect(w.find('.stage').element.contains(panel.element)).toBe(true)
      expect(w.find('.stage').element.contains(w.find('[data-test=hand]').element)).toBe(false)
    },
    60_000,
  )

  it('closing keeps the mark and the count; acting clears both the panel and the mark', async () => {
    const { w, game, sent } = table(stateIn('play'))
    await w.find('[data-test=hint]').trigger('click')
    await flushPromises()
    expect(game.live!.info.hints).toBe(1)
    await w.find('[data-test=explain-close]').trigger('click')
    expect(w.find('[data-test=explain]').exists()).toBe(false)
    expect(w.findAll('[data-test=agent-tag]')).toHaveLength(1)
    // The same decision again: it opens, the engine is not asked twice.
    await w.find('[data-test=hint]').trigger('click')
    await flushPromises()
    expect(w.find('[data-test=explain]').exists()).toBe(true)
    expect(sent.filter((k) => k === 'explain')).toHaveLength(1)
    expect(game.live!.info.hints).toBe(1)
    void game.act([game.live!.legal[0]])
    await flushPromises()
    expect(game.hint).toBeNull()
    expect(w.find('[data-test=explain]').exists()).toBe(false)
    expect(w.find('[data-test=agent-tag]').exists()).toBe(false)
    game.stop()
  })

  it('an answer that comes after the user acted is dropped', async () => {
    const { w, game } = table(stateIn('play'))
    const request = game.request
    let answer = () => {}
    game.request = (async (body: RequestBody) => {
      if (body.kind === 'explain') await new Promise<void>((r) => (answer = r))
      return request(body as never)
    }) as typeof game.request
    void game.askHint()
    await flushPromises()
    expect(w.find('[data-test=explain-status]').text()).toBe('nalaganje razlage')
    game.hint = null
    answer()
    await flushPromises()
    expect(game.hint).toBeNull()
    expect(w.find('[data-test=explain]').exists()).toBe(false)
  })

  it('an engine error is a line, and the next tap asks again', async () => {
    const { w, game, sent } = table(stateIn('play'))
    const request = game.request
    game.request = (async () => Promise.reject(new Error('x'))) as typeof game.request
    await w.find('[data-test=hint]').trigger('click')
    await flushPromises()
    expect(w.find('[data-test=explain-status]').text()).toBe('Razlage ni bilo mogoče sestaviti.')
    await w.find('[data-test=explain-close]').trigger('click')
    game.request = request
    await w.find('[data-test=hint]').trigger('click')
    await flushPromises()
    expect(sent).toContain('explain')
    expect(w.find('[data-test=layer1]').exists()).toBe(true)
  })
})

describe('criterion 13: layer 2', () => {
  it('"Več" opens one row per legal action; "Manj" closes it', async () => {
    const { w, game } = table(stateIn('play'))
    await w.find('[data-test=hint]').trigger('click')
    await flushPromises()
    const more = w.find('[data-test=explain-more]')
    expect(more.text()).toBe('Več')
    await more.trigger('click')
    const e = game.hint!.explanation!
    const rows = [...w.findAll('[data-test=action-row]'), ...w.findAll('[data-test=rare-row]')].map((r) => Number(r.attributes('data-slot')))
    expect([...rows].sort((a, b) => a - b)).toEqual(e.actions.map((a) => a.slot))
    expect(w.findAll('[data-test=choice-tag]')).toHaveLength(1)
    expect(w.findAll('[data-test=layer2] [data-id=M2]')).toHaveLength(1)
    for (const r of w.findAll('[data-test=rare-row]')) expect(r.text()).not.toMatch(/[+−]\d|%/)
    await w.find('[data-test=layer2-close]').trigger('click')
    expect(w.find('[data-test=layer2]').exists()).toBe(false)
  })
})

describe('criterion 20: "s pomočjo"', () => {
  it('stands on the result sheet and in the session table with the count', async () => {
    // A deal with a hint at every third decision of the user.
    let n = 0
    let hints = 0
    const st = playUntil('11', () => {
      if (n++ % 3 === 0) {
        ask<Explanation>({ kind: 'explain' })
        hints++
      }
      return false
    })
    expect(st.info.hints).toBe(hints)
    expect(st.info.rows[0].hints).toBe(hints)
    const { w } = table(st)
    await flushPromises()
    expect(w.find('[data-test=helped]').text()).toBe(`s pomočjo · namigov: ${hints}`)
    expect(w.find('[data-test=row-helped]').text()).toBe(`s pomočjo · namigov: ${hints}`)
  })

  it('a deal without a hint says nothing', async () => {
    const { w } = table(playUntil('11', () => false))
    await flushPromises()
    expect(w.find('[data-test=result]').exists()).toBe(true)
    expect(w.find('[data-test=helped]').exists()).toBe(false)
    expect(w.find('[data-test=row-helped]').exists()).toBe(false)
  })
})

describe('criterion 22: "Zakaj?"', () => {
  it('every decision that a row shows has its button, and no other', () => {
    // Over deals with klop, normal contracts and beračs; decisions with no row
    // are the passes in the announcements after a seat said something.
    for (let seed = 1; seed < 40; seed++) {
      const st = playUntil(String(seed), () => false)
      const review = ask<DealReview>({ kind: 'review', record: st.result!.record })
      const w = mount(DealReviewSections, { props: { review, explainable: true } })
      const got = w.findAll('[data-test=why]').map((b) => Number(b.attributes('data-decision')))
      const d = review.decisions
      const want = [...d.events.filter((x) => x !== null), ...d.discards, ...d.silent.map((s) => s.decision)]
      for (const tr of d.tricks) want.push(...tr)
      expect(new Set(got).size, `seed ${seed}: each once`).toBe(got.length)
      expect([...got].sort((a, b) => a - b), `seed ${seed}`).toEqual([...new Set(want)].sort((a, b) => a! - b!))
      w.unmount()
    }
  }, 60_000)

  it('without a model there is no button', () => {
    const st = playUntil('1', () => false)
    const review = ask<DealReview>({ kind: 'review', record: st.result!.record })
    expect(mount(DealReviewSections, { props: { review } }).find('[data-test=why]').exists()).toBe(false)
  })

  it('opens both layers at that decision: the seat, its level, what it played, no loss', async () => {
    const st = playUntil('5', () => false)
    const { w } = table(st)
    await flushPromises()
    const play = w.findAll('[data-test=trick-play]').find((p) => p.attributes('data-seat') === '2')!
    const button = play.find('[data-test=why]')
    ;(button.element as HTMLElement).focus()
    await button.trigger('click')
    await flushPromises()
    const panel = w.find('[data-test=explain]')
    expect(panel.find('h2').text()).toBe('Razlaga: Zgornji (pravila)')
    expect(panel.find('[data-test=layer2]').exists()).toBe(true)
    const ids = panel.findAll('[data-test=clause]').map((c) => c.attributes('data-id'))
    expect(ids).toContain('R1')
    const taken = panel.find('[data-id=R1]').text()
    expect(taken).toMatch(/^Odigrano: .+\.$/)
    // "izgubljeni mond" is the name of a score part, not a loss of this card.
    expect(panel.text().replaceAll('izgubljeni mond', '')).not.toMatch(/izgub|napak[ao] igralca/)
    await panel.find('[data-test=explain-close]').trigger('click')
    expect(w.find('[data-test=explain]').exists()).toBe(false)
    expect(document.activeElement).toBe(button.element)
  })
})

describe('the component', () => {
  it('a forced decision shows "Edina možnost" and no certainty', () => {
    let e: Explanation | null = null
    for (let seed = 1; !e; seed++) {
      playUntil(String(seed), (s) => {
        if (s.legal.length === 1) e = ask<Explanation>({ kind: 'explain' })
        return e !== null
      })
    }
    const w = mount(ExplainPanel, { props: { mode: 'hint', status: 'ready', explanation: e, signals: SHIPPED_SIGNALS } })
    const ids = w.findAll('[data-test=clause]').map((c) => c.attributes('data-id'))
    expect(ids.slice(0, 2)).toEqual(['T2', 'T9'])
  })
})

// The findings of the review pass of 15 Dec.
describe('a hint leaves what the user has begun', () => {
  it('the discard tray stays through a hint', async () => {
    const st = stateIn('discard')
    const { w, game } = table(st)
    const ui = useTableStore()
    ui.tray.push(st.legal[0] - SLOT.discard(0))
    await w.get('[data-test=hint]').trigger('click')
    await flushPromises()
    expect(game.hint?.status).toBe('ready')
    expect(ui.tray).toEqual([st.legal[0] - SLOT.discard(0)])
    w.unmount()
  })

  it('the hint panel takes the focus, and Esc closes it', async () => {
    const { w, game } = table(stateIn('play'))
    await w.get('[data-test=hint]').trigger('click')
    await flushPromises()
    expect(document.activeElement).toBe(w.get('[data-test=explain]').element)
    await w.get('[data-test=explain]').trigger('keydown', { key: 'Escape' })
    await flushPromises()
    expect(game.hint?.open).toBe(false)
    expect(document.activeElement).toBe(w.get('[data-test=hint]').element)
    w.unmount()
  })

  it('the worker reads the deal ahead at the user’s turn, and no hint is counted', async () => {
    const { w, game, sent } = table(stateIn('play'))
    await game.drive()
    await flushPromises()
    expect(sent.filter((k) => k === 'warm')).toHaveLength(1)
    expect(ask<TableState>({ kind: 'state' }).info.hints ?? 0).toBe(0)
    expect(game.hint).toBeNull()
    w.unmount()
  })
})

describe('criterion 13: the rows show their own values', () => {
  it('each row, part and clause on the page is the one the templates give', () => {
    const st = stateIn('play')
    const e = ask<Explanation>({ kind: 'explain' })
    expect(st.isOver).toBe(false)
    const p = explainPanel(e, SHIPPED_SIGNALS)
    const w = mount(ExplainPanel, { props: { mode: 'review', status: 'ready', explanation: e, signals: SHIPPED_SIGNALS } })
    const texts = (sel: string) => w.findAll(`[data-test=${sel}]`).map((x) => x.text())
    expect(texts('row-pi')).toEqual(p.actions.map((a) => a.pi))
    // Card play: no estimate per move (D365).
    expect(texts('row-q')).toEqual([])
    expect(w.get('[data-test=layer2]').text()).not.toContain('v točkah')
    expect(texts('part')).toEqual(p.parts.map((r) => r.value))
    expect(w.findAll('[data-test=action-row]').map((r) => Number(r.attributes('data-slot')))).toEqual(p.actions.map((a) => a.slot))
    expect(texts('clause').sort()).toEqual([...p.layer1, ...p.notes].map((c) => t(c.key, c.params)).sort())
    w.unmount()
  })
})

describe('D365: before the first card each row keeps its estimate', () => {
  it('a bidding decision in the review', () => {
    stateIn('bidding')
    const e = ask<Explanation>({ kind: 'explain' })
    const p = explainPanel(e, SHIPPED_SIGNALS)
    const w = mount(ExplainPanel, { props: { mode: 'review', status: 'ready', explanation: e, signals: SHIPPED_SIGNALS } })
    expect(w.findAll('[data-test=row-q]').map((x) => x.text())).toEqual(p.actions.map((a) => a.q))
    expect(w.findAll('[data-test=row-q]').length).toBeGreaterThan(0)
    w.unmount()
  })
})

describe('open point J: a discard whose first card is forced', () => {
  it('names the whole set, not "Edina možnost"', () => {
    stateIn('discard')
    const e = ask<Explanation>({ kind: 'explain' })
    const chain = [e.discardChain![0], { ...e.discardChain![0], card: e.discardChain![0].card + 1 }]
    const forced = { ...e, actions: e.actions.filter((a) => a.slot === e.choice), discardChain: chain }
    const ids = explainPanel(forced, SHIPPED_SIGNALS).layer1.map((c) => c.id)
    expect(ids.slice(0, 3)).toEqual(['T1', 'D1', 'T9'])
    expect(explainPanel({ ...forced, discardChain: chain.slice(0, 1) }, SHIPPED_SIGNALS).layer1[0].id).toBe('T2')
  })
})

describe('criterion 22 with spec 037: the raise to barvni valat', () => {
  it('its review row opens the decision of the raise', () => {
    const record = readFileSync(join(__dirname, '../../../engine/tests/golden/record_barvni_valat_seed_42.json'), 'utf8')
    const review = ask<DealReview>({ kind: 'review', record })
    const raise = bidRows(review).filter((r) => r.line.kind === 'raise')
    expect(raise).toHaveLength(1)
    const chosen = (JSON.parse(record) as { decisions: { chosen: number }[] }).decisions.map((d) => d.chosen)
    expect(chosen[raise[0].decision!]).toBe(SLOT.barvniValat)
    const e = ask<Explanation>({ kind: 'explainRecord', record, decision: raise[0].decision! })
    // The shipped network never trained with the raise: it is listed without a number.
    const p = explainPanel(e, SHIPPED_SIGNALS)
    expect(p.rare.find((r) => r.slot === SLOT.barvniValat)?.untrained).toBe(true)
    const w = mount(ExplainPanel, { props: { mode: 'review', status: 'ready', explanation: e, signals: SHIPPED_SIGNALS } })
    expect(w.get('[data-id=R1]').text()).toContain('barvni valat')
    w.unmount()
  })
})
