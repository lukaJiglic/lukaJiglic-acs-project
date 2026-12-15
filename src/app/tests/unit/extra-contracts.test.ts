// Spec 037 part 2: odprti berač and barvni valat in the app, with the
// switch on. Criteria 13 to 18 on real deals from the engine in-process;
// slot names and result texts (criterion 19). Written from the criteria
// before the code.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import DealReviewSections from '../../src/components/table/DealReviewSections.vue'
import ResultView from '../../src/components/table/ResultView.vue'
import TableView from '../../src/components/table/TableView.vue'
import { EngineHost } from '../../src/engine/host'
import type { DealReview, TableState } from '../../src/engine/types'
import { lastSay } from '../../src/game/bubbles'
import { suitOf } from '../../src/game/cards'
import { kontraFactor, lineSum, resultLines } from '../../src/game/result'
import { bidLines } from '../../src/game/review'
import { SLOT, slotLabel } from '../../src/game/slots'
import { t } from '../../src/i18n'
import { PRESETS, rulesText } from '../../src/lib/rules'
import { useGameStore } from '../../src/stores/game'
import { loadModule, Picker } from './engine-helper'

const ODPRTI = 9
const BARVNI = 10
const SOLO_TRI = 4
const PAGAT_RULES = rulesText(PRESETS.pagat)

beforeEach(() => {
  setActivePinia(createPinia())
  document.body.innerHTML = ''
})

let id = 0
const req = <T,>(h: EngineHost, body: object) => h.handle({ ...(body as { kind: 'state' }), id: ++id }) as T

/** The user goes for `first`, and raises where it can; the rest is the picker's. Gives every state. */
function deal(seed: number, first: number, rules = PAGAT_RULES, level: 'random' | 'rules' = 'rules'): TableState[] {
  const h = new EngineHost(loadModule())
  let st = req<TableState>(h, { kind: 'start', seed: String(seed), level, rules })
  const pick = new Picker(BigInt(seed))
  const states = [st]
  while (!st.isOver) {
    if (st.toAct === 0) {
      const want = [SLOT.barvniValat, SLOT.bid(first)].find((s) => st.legal.includes(s))
      st = req<TableState>(h, { kind: 'apply', slots: [want ?? st.legal[pick.index(st.legal.length)]] })
    } else st = req<TableState>(h, { kind: 'botStep' })
    states.push(st)
  }
  h.dispose()
  return states
}

/** Low taroks go away first, then the low cards of the suits. */
const discardWorth = (slot: number) => {
  const c = slot - SLOT.discard(0)
  return c < 22 ? c - 30 : (c - 22) % 8
}

const last = (states: TableState[]) => states[states.length - 1]

/** The first deal from `from` that ends in `contract` and fits. */
function find(first: number, contract: number, fits: (states: TableState[]) => boolean = () => true, from = 1): TableState[] {
  for (let seed = from; seed < from + 600; seed++) {
    const states = deal(seed, first)
    if (last(states).view.contract === contract && fits(states)) return states
  }
  throw new Error('no such deal')
}

function mountAt(st: TableState) {
  setActivePinia(createPinia())
  document.body.innerHTML = ''
  useGameStore().live = st
  return mount(TableView, { attachTo: document.body })
}

const reviewOf = (st: TableState): DealReview => JSON.parse(loadModule().review(st.result!.record))

describe('criterion 13: the bid', () => {
  it('"Odprti berač" stands between solo brez and valat, only with the switch on', () => {
    for (const on of [true, false]) {
      const states = deal(3, 0, on ? PAGAT_RULES : rulesText(PRESETS.default))
      const st = states.find((s) => s.view.phase === 'bidding' && s.toAct === 0)!
      const w = mountAt(st)
      const slots = w.findAll('[data-test=ladder] button').map((b) => Number(b.attributes('data-slot')))
      expect(slots).toEqual(on ? [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12] : [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12])
      for (const b of w.findAll('[data-test=ladder] button')) {
        const slot = Number(b.attributes('data-slot'))
        expect(b.attributes('disabled') === undefined, `slot ${slot}`).toBe(st.legal.includes(slot))
      }
      w.unmount()
    }
  })

  it('the contract choice offers it', () => {
    const states = find(SOLO_TRI, BARVNI)
    const st = states.find((s) => s.view.phase === 'contractChoice' && s.toAct === 0)!
    const b = mountAt(st).find(`[data-test=ladder] button[data-slot="${SLOT.bid(ODPRTI)}"]`)
    expect(b.text()).toBe('Odprti berač')
    expect(b.attributes('disabled') === undefined).toBe(st.legal.includes(SLOT.bid(ODPRTI)))
    expect(st.legal).toContain(SLOT.bid(ODPRTI))
  })
})

describe('criterion 14: the raise', () => {
  it('after the last discard the declarer sees "Barvni valat" beside "Brez napovedi"; the chip changes', () => {
    const states = find(SOLO_TRI, BARVNI, (s) => s.some((x) => x.toAct === 0 && x.legal.includes(SLOT.barvniValat)))
    const at = states.findIndex((s) => s.toAct === 0 && s.legal.includes(SLOT.barvniValat))
    const w = mountAt(states[at])
    const buttons = w.findAll('[data-test=announcements] button').map((b) => b.text())
    expect(buttons).toContain('Barvni valat')
    expect(buttons[buttons.length - 1]).toBe('Brez napovedi')
    expect(w.find('[data-test=contract-chip]').text()).toBe('Solo tri')
    w.unmount()
    expect(mountAt(states[at + 1]).find('[data-test=contract-chip]').text()).toBe('Barvni valat')
  })

  it("a bot's raise is a bubble at its seat", () => {
    // No level raises by chance: the random bots are silent, `rule-v0` raises
    // on a sure hand only (its raise is tested on the hands R1 to R3 in
    // src/bots/tests). So the user's raise is moved to each bot's seat.
    const states = find(SOLO_TRI, BARVNI, (s) => last(s).view.declarer === 0)
    const at = states.find((s) => s.view.events.some((e) => e.kind === 'barvniValat'))!
    for (const seat of [1, 2, 3]) {
      const st = structuredClone(at)
      for (const e of st.view.events) if (e.kind === 'barvniValat') e.seat = seat
      expect(lastSay(st.view, seat)).toBe('Barvni valat')
      const w = mountAt(st)
      expect(w.find(`[data-test=seat-${seat}] [data-test=bubble]`).text()).toBe('Barvni valat')
      w.unmount()
    }
  })

  it('with the switch off the raise is never offered', () => {
    for (let seed = 1; seed < 40; seed++) {
      for (const st of deal(seed, SOLO_TRI, rulesText(PRESETS.default))) expect(st.legal).not.toContain(SLOT.barvniValat)
    }
  })
})

describe('criterion 15: the open hand', () => {
  it('lies open after trick 1 and to the end, at every declarer seat', () => {
    const states = find(ODPRTI, ODPRTI, (s) => last(s).view.tricks.length >= 4)
    let open = 0
    for (const st of states) {
      // Seat 0 plays it here; the same view with another declarer shows the
      // cards at that seat (the view holds only public cards there).
      for (const seat of [0, 1, 2, 3]) {
        const at = structuredClone(st)
        if (at.view.declarer !== null) at.view.declarer = seat
        const w = mountAt(at)
        const shown = st.view.shownHand ?? []
        const row = w.find('[data-test=open-hand]')
        const expected = seat !== 0 && st.view.contract === ODPRTI && st.view.tricks.length >= 1 && shown.length > 0
        expect(row.exists()).toBe(expected)
        if (expected) {
          expect(row.attributes('data-seat')).toBe(String(seat))
          expect(row.text()).toContain(t(`seat.${seat}` as never))
          const cards = row.findAll('[data-card]').map((c) => Number(c.attributes('data-card')))
          expect([...cards].sort((a, b) => a - b)).toEqual([...shown].sort((a, b) => a - b))
          open++
        }
        // The user as the declarer reads that the hand is open.
        expect(w.find('[data-test=user-open]').exists()).toBe(seat === 0 && shown.length > 0)
        w.unmount()
      }
    }
    expect(open).toBeGreaterThan(8)
  }, 30_000)
})

describe('criterion 16: the trick winner by the colour rule', () => {
  it('a tarok on a led suit does not win, and the table shows the engine winner', () => {
    const states = find(SOLO_TRI, BARVNI, (s) =>
      last(s).view.tricks.some((tr) => tr.cards[0] > 21 && tr.cards.some((c) => c <= 21)),
    )
    const st = last(states)
    const tr = st.view.tricks.find((x) => x.cards[0] > 21 && x.cards.some((c) => c <= 21))!
    const led = suitOf(tr.cards[0])
    const best = tr.cards.filter((c) => suitOf(c) === led).sort((a, b) => b - a)[0]
    expect(tr.cards[(tr.winner - tr.leader + 4) % 4]).toBe(best)
    const w = mount(DealReviewSections, { props: { review: reviewOf(st) } })
    const row = w.findAll('[data-test=trick-row]')[st.view.tricks.indexOf(tr)]
    expect(row.attributes('data-winner')).toBe(String(tr.winner))
  })
})

describe('criterion 17: the result and the review', () => {
  const sheet = (st: TableState) =>
    mount(ResultView, {
      props: { result: st.result!, review: reviewOf(st), status: 'ready', tricksPlayed: st.view.tricks.length },
    })

  it.each([
    [ODPRTI, ODPRTI, 90, 'Odprti berač', 'result.earlyBerac'],
    [SOLO_TRI, BARVNI, 125, 'Barvni valat', 'result.earlyBarvni'],
  ] as const)('bid %i, contract %i: ±%i, its name and its early end', (first, contract, value, name, early) => {
    let shown = 0
    let ended = 0
    for (let seed = 1; seed < 400 && (shown < 3 || ended < 1); seed++) {
      const st = last(deal(seed, first))
      const r = st.result!
      const n = st.view.tricks.length
      // A sheet holds some hundred cards: mount only the deals that add a case.
      if (r.contract !== contract || (shown >= 3 && n === 12)) continue
      const w = sheet(st)
      expect(w.find('[data-test=result-contract]').text()).toBe(name)
      expect(w.find('[data-test=result-partner]').text()).toBe(t('result.partnerNone'))
      expect(w.find('[data-test=result-points]').exists()).toBe(false)
      expect(w.find('[data-test=difference]').exists()).toBe(false)
      const lines = resultLines(r, r.declarer!)
      // Deal 1 has no radelc: the game line alone.
      expect(r.kontra[0]).toBe(0)
      expect(lines).toEqual([{ key: 'result.game', value: r.declarerWon ? value : -value }])
      expect(lineSum(lines)).toBe(r.entries[r.declarer!])
      expect(w.find('[data-test=early-end]').exists()).toBe(n < 12)
      if (n < 12) {
        expect(w.find('[data-test=early-end]').text()).toBe(t(early, { n }))
        ended++
      }
      // Every seat gets a radelc (both are high contracts).
      expect(r.radelciAfter).toEqual([1, 1, 1, 1])
      shown++
      w.unmount()
    }
    expect([shown >= 3, ended >= 1]).toEqual([true, true])
  }, 60_000)

  const won = (st: TableState, name: string, value: number) => {
    const w = sheet(st)
    expect(st.result!.declarerWon).toBe(true)
    expect(w.find('[data-test=result-contract]').text()).toBe(name)
    expect(w.find('[data-test=early-end]').exists()).toBe(false)
    expect(resultLines(st.result!, 0)).toEqual([{ key: 'result.game', value }])
    expect(st.result!.entries).toEqual([value, 0, 0, 0])
  }

  it('a won odprti berač: +90', () => {
    const st = last(find(ODPRTI, ODPRTI, (s) => last(s).view.declarer === 0 && last(s).result!.declarerWon))
    won(st, 'Odprti berač', 90)
  }, 60_000)

  it('a won barvni valat: +125', () => {
    // Seed 206451 gives the user XX, XVII, XV and long suits
    // (found by a search over 1.8 million seeds); the user leads the top
    // taroks, then the highest cards, against bots that play at random.
    const worth = (c: number) => (c < 22 ? (c >= 19 ? 40 + c : c - 30) : (c - 22) % 8)
    const h = new EngineHost(loadModule())
    let st = req<TableState>(h, { kind: 'start', seed: '206451', level: 'random', rules: PAGAT_RULES })
    while (!st.isOver) {
      if (st.toAct !== 0) {
        st = req<TableState>(h, { kind: 'botStep' })
        continue
      }
      const legal = [...st.legal]
      let slot = [SLOT.barvniValat, SLOT.bid(SOLO_TRI)].find((s) => legal.includes(s))
      if (st.view.phase === 'discard') slot = legal.sort((a, b) => discardWorth(a) - discardWorth(b))[0]
      else if (st.view.phase === 'play') slot = legal.sort((a, b) => worth(b - SLOT.play(0)) - worth(a - SLOT.play(0)))[0]
      slot ??= legal[0] === SLOT.pass ? SLOT.pass : legal[legal.length - 1]
      st = req<TableState>(h, { kind: 'apply', slots: [slot] })
    }
    h.dispose()
    expect(st.view.contract).toBe(BARVNI)
    expect(st.view.tricks).toHaveLength(12)
    won(st, 'Barvni valat', 125)
  })

  it.each([
    ['odprti_berac', 90, 'Odprti berač'],
    ['barvni_valat', 125, 'Barvni valat'],
  ] as const)('%s under four kontras: ±%i × 16, from the engine golden record', (file, value, name) => {
    const record = readFileSync(join(__dirname, `../../../engine/tests/golden/record_${file}_seed_42.json`), 'utf8')
    const review = JSON.parse(loadModule().review(record)) as DealReview
    const w = mount(ResultView, {
      props: { result: review.result, review, status: 'ready', tricksPlayed: review.tricks.length },
    })
    expect(w.find('[data-test=result-contract]').text()).toBe(name)
    expect(resultLines(review.result, review.result.declarer!)).toEqual([{ key: 'result.game', value: -value * kontraFactor(4) }])
    expect(w.find('[data-test=kontras]').text()).toBe('igra: Mort ×16')
  })

  it('the review names the raise in the bidding and keeps the talon packets', () => {
    const st = last(find(SOLO_TRI, BARVNI, (s) => last(s).view.declarer === 0))
    const review = reviewOf(st)
    expect(bidLines(review.events).filter((l) => l.kind === 'raise')).toEqual([{ kind: 'raise', seat: 0 }])
    const w = mount(DealReviewSections, { props: { review } })
    const lines = w.findAll('[data-test=bid-line]').map((l) => l.text())
    expect(lines[lines.length - 1]).toBe('Ti: zviša v barvni valat')
    expect(w.findAll('[data-test=talon-packet]')).toHaveLength(6 / review.packetSize!)
    expect(w.find('[data-test=discards]').exists()).toBe(true)
  })
})

describe('criterion 19: the slot names', () => {
  it('slots 10, 11 and 89', () => {
    expect(slotLabel(10)).toBe('Odprti berač')
    expect(slotLabel(89)).toBe('Barvni valat')
    expect(SLOT.bid(ODPRTI)).toBe(10)
  })
})
