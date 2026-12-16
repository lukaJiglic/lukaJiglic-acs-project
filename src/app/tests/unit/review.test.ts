// Spec 023: the review of a finished deal on the result sheet. The deals
// come from the real engine in-process (the WASM module under Node):
// criteria 4 to 10 on seeded deals (15), the reported kralji case and its
// mirror (14), the earlier deals of a session (13), and the review of the
// deal just finished after "Naslednja igra" (17, fourth fault).
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import DealReviewSections from '../../src/components/table/DealReviewSections.vue'
import ResultView from '../../src/components/table/ResultView.vue'
import SessionTable from '../../src/components/table/SessionTable.vue'
import TableView from '../../src/components/table/TableView.vue'
import type { DealReview } from '../../src/engine/types'
import { KINGS } from '../../src/game/cards'
import { SLOT } from '../../src/game/slots'
import { signed, t, type Key } from '../../src/i18n'
import { idbStore } from '../../src/lib/storage'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { useTableStore } from '../../src/stores/table'
import { disposeWorkers, inProcessClient, loadModule, Picker } from './engine-helper'

let db = 0

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`review-${++db}`))
  setSleep(async () => {})
  document.body.innerHTML = ''
})

afterEach(async () => {
  useGameStore().stop()
  await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
})

const seat = (s: number) => t(`seat.${s}` as Key)
const SOLO_TRI = 4

/** A whole deal of the raw game: `choose` picks each slot. */
function rawDeal(
  seed: number,
  choose: (phase: string, toAct: number, legal: number[], pick: Picker) => number,
  radelci: number[] = [0, 0, 0, 0],
): string {
  const { RawGame } = loadModule()
  const g = new RawGame(BigInt(seed), seed % 4, radelci)
  const pick = new Picker(BigInt(seed) ^ 0x23n)
  while (!g.isOver()) {
    const legal = Array.from(g.legal())
    g.apply(choose(g.phase(), g.toAct(), legal, pick))
  }
  const record = g.record()
  g.free()
  return record
}

const randomDeal = (seed: number) => rawDeal(seed, (_p, _s, legal, pick) => legal[pick.index(legal.length)])

/** Raw deals that pass often, so normal contracts, klop and announcements occur. */
const passingDeal = (seed: number) =>
  rawDeal(seed, (phase, _s, legal, pick) => {
    if (phase === 'bidding' && legal.includes(SLOT.pass) && pick.index(10) < 7) return SLOT.pass
    return legal[pick.index(legal.length)]
  })

/** Raw deals with no announcements and the given radelci: normal contracts that end with a difference line. */
const quietDeal = (seed: number, radelci: number[]) =>
  rawDeal(
    seed,
    (phase, _s, legal, pick) => {
      if (phase === 'bidding' && legal.includes(SLOT.pass) && pick.index(10) < 7) return SLOT.pass
      if (phase === 'announcements' && legal.includes(SLOT.done)) return SLOT.done
      return legal[pick.index(legal.length)]
    },
    radelci,
  )

/** A deal of a session at a level, the user by the picker. */
function sessionDeal(seed: number, level: 'random' | 'rules'): string {
  const { Session } = loadModule()
  const s = new Session(BigInt(seed), level)
  const pick = new Picker(BigInt(seed))
  while (!s.isOver()) {
    if (s.toAct() === 0) {
      const legal = s.legal()
      s.apply(legal[pick.index(legal.length)])
    } else s.botStep()
  }
  const record = JSON.parse(s.result()!).record as string
  s.free()
  return record
}

const reviewOf = (record: string): DealReview => JSON.parse(loadModule().review(record))

/**
 * The reported case (criterion 14): a solo tri, kralji announced by
 * `announcer` ('declarer' or 'opponent'), a kontra by the other side, the
 * cards at random. The first seed whose announcer's side misses a king.
 */
function kraljiCase(announcer: 'declarer' | 'opponent'): DealReview {
  for (let seed = 0; seed < 20_000; seed++) {
    let declarer = -1
    let announced = false
    let kontra = false
    const record = rawDeal(seed, (phase, toAct, legal, pick) => {
      const has = (s: number) => legal.includes(s)
      if (phase === 'bidding') {
        if (declarer < 0 && has(SLOT.bid(SOLO_TRI))) {
          declarer = toAct
          return SLOT.bid(SOLO_TRI)
        }
        return has(SLOT.pass) ? SLOT.pass : legal[0]
      }
      if (phase === 'contractChoice') return has(SLOT.bid(SOLO_TRI)) ? SLOT.bid(SOLO_TRI) : legal[0]
      if (phase === 'announcements') {
        const mine = (toAct === declarer) === (announcer === 'declarer')
        if (!announced && mine && has(SLOT.announce(1))) {
          announced = true
          return SLOT.announce(1)
        }
        if (announced && !kontra && !mine && has(SLOT.kontra(2))) {
          kontra = true
          return SLOT.kontra(2)
        }
        return has(SLOT.done) ? SLOT.done : legal[0]
      }
      return legal[pick.index(legal.length)]
    })
    const r = reviewOf(record)
    const res = r.result
    if (res.contract !== SOLO_TRI || res.kontra[2] !== 1 || res.declarer === null) continue
    const pile = announcer === 'declarer' ? r.declarerPile : r.opponentsPile
    if (KINGS.every((k) => pile.includes(k)) || res.parts[res.declarer][6] !== 0) continue
    return r
  }
  throw new Error(`no deal for ${announcer}`)
}

function mountResult(review: DealReview) {
  return mount(ResultView, {
    attachTo: document.body,
    props: { result: review.result, review, status: 'ready', tricksPlayed: review.tricks.length },
  })
}

describe('spec 023, criterion 14: the reported kralji case', () => {
  it("an opponent's failed kralji under kontra: +40 in the declarer's box, named, and failed", () => {
    const r = kraljiCase('opponent')
    const d = r.result.declarer!
    const by = r.result.announced[1]!
    expect(by).not.toBe(d)
    expect(r.result.parts[d][3]).toBe(40)
    const w = mountResult(r)
    const line = w.find(`[data-test=lines-${d}]`).findAll('[data-test=line]').find((l) => l.text().startsWith('kralji'))!
    expect(line.text()).toContain(t('result.kralji.announced', { seat: seat(by) }))
    expect(line.text()).toContain('+40')
    const a = w.find('[data-test=announcement][data-bonus="1"]')
    expect(a.attributes('data-outcome')).toBe('failed')
    expect(a.find('[data-test=announcement-by]').text()).toBe(t('review.announcedBy', { bonus: t('bonus.1'), seat: seat(by) }))
    expect(a.find('[data-test=announcement-kontra]').text()).toContain(t('review.kontraSaid', { level: t('kontra.0'), seat: seat(d) }))
    const held = KINGS.filter((k) => r.opponentsPile.includes(k)).length
    expect(held).toBeLessThan(4)
    expect(a.find('[data-test=announcement-fact]').text()).toBe(t('review.fact.held', { n: held, of: 4 }))
  }, 60_000)

  it("the declarer's failed kralji under kontra: −40, failed", () => {
    const r = kraljiCase('declarer')
    const d = r.result.declarer!
    expect(r.result.announced[1]).toBe(d)
    expect(r.result.parts[d][3]).toBe(-40)
    const w = mountResult(r)
    const line = w.find(`[data-test=lines-${d}]`).findAll('[data-test=line]').find((l) => l.text().startsWith('kralji'))!
    expect(line.text()).toContain(t('result.kralji.announced', { seat: seat(d) }))
    expect(line.text()).toContain(signed(-40))
    expect(w.find('[data-test=announcement][data-bonus="1"]').attributes('data-outcome')).toBe('failed')
  }, 60_000)
})

/**
 * A normal contract with pagat ultimo announced by the first seat that may,
 * the cards at random: the first seed where the announcer is `who` and the
 * bonus is `won` (spec 041).
 */
function pagatCase(who: 'declarer' | 'partner' | 'opponent', won: boolean): DealReview {
  for (let seed = 0; seed < 40_000; seed++) {
    let announced = false
    const r = reviewOf(
      rawDeal(seed, (phase, _s, legal, pick) => {
        if (phase === 'bidding' && legal.includes(SLOT.pass) && pick.index(10) < 7) return SLOT.pass
        if (phase === 'announcements') {
          if (!announced && legal.includes(SLOT.announce(3))) {
            announced = true
            return SLOT.announce(3)
          }
          return legal.includes(SLOT.done) ? SLOT.done : legal[0]
        }
        return legal[pick.index(legal.length)]
      }),
    )
    const res = r.result
    const by = res.announced[3]
    if (by === null || res.contract === null || res.contract > 3 || res.parts[res.declarer!][6] !== 0) continue
    const role = by === res.declarer ? 'declarer' : by === res.partner ? 'partner' : 'opponent'
    const side = [res.declarer, res.partner]
    const last = r.tricks[r.tricks.length - 1]
    const took = side.includes(last.winner) === side.includes(by)
    // With the pagat in it: how it is won with another card is the engine's test.
    if (role === who && took === won && last.cards.includes(0)) return r
  }
  throw new Error(`no deal for ${who}, ${won}`)
}

describe('spec 041, criterion 6: pagat ultimo stands in the row of its player only', () => {
  for (const who of ['declarer', 'partner', 'opponent'] as const) {
    for (const won of [true, false]) {
      it(`${who}, ${won ? 'won' : 'lost'}`, () => {
        const r = pagatCase(who, won)
        const by = r.result.announced[3]!
        const w = mountResult(r)
        for (let s = 0; s < 4; s++) {
          const lines = w.find(`[data-test=lines-${s}]`).findAll('[data-test=line]').filter((l) => l.text().includes('pagat ultimo'))
          expect(lines).toHaveLength(s === by ? 1 : 0)
          if (s !== by) continue
          expect(lines[0].text()).toContain(t('result.pagatUltimo.announced', { seat: seat(by) }))
          expect(lines[0].text()).toContain(signed(won ? 50 : -50))
        }
        expect(w.find('[data-test=announcement][data-bonus="3"]').attributes('data-outcome')).toBe(won ? 'made' : 'failed')
      }, 60_000)
    }
  }
})

describe('spec 023, criteria 4 to 10: the sections on seeded deals', () => {
  const N = 40
  let cache: DealReview[] | null = null
  const reviews = () =>
    (cache ??= [
      ...Array.from({ length: N }, (_, i) => reviewOf(sessionDeal(5000 + i, 'rules'))),
      ...Array.from({ length: N }, (_, i) => reviewOf(sessionDeal(6000 + i, 'random'))),
      ...Array.from({ length: N }, (_, i) => reviewOf(passingDeal(7000 + i))),
      ...Array.from({ length: N }, (_, i) => reviewOf(randomDeal(8000 + i))),
      // Radelci on some seats: the difference line names the doubling.
      ...Array.from({ length: N / 2 }, (_, i) => reviewOf(quietDeal(9000 + i, [1, 0, 1, 0]))),
    ])

  it('criterion 4: every trick, its four cards with their seats in order of play, the winner marked', () => {
    let gifts = 0
    for (const r of reviews()) {
      const w = mount(DealReviewSections, { props: { review: r } })
      const rows = w.findAll('[data-test=trick-row]')
      expect(rows).toHaveLength(r.tricks.length)
      rows.forEach((row, i) => {
        const tr = r.tricks[i]
        expect(row.find('[data-test=trick-winner]').text()).toBe(t('review.wins', { seat: seat(tr.winner) }))
        const plays = row.findAll('[data-test=trick-play]')
        expect(plays.map((p) => Number(p.attributes('data-seat')))).toEqual([0, 1, 2, 3].map((k) => (tr.leader + k) % 4))
        expect(plays.map((p) => Number(p.find('[data-card]').attributes('data-card')))).toEqual(tr.cards)
        const marked = plays.filter((p) => p.classes('wins'))
        expect(marked).toHaveLength(1)
        expect(Number(marked[0].attributes('data-seat'))).toBe(tr.winner)
        if (tr.gift !== null) {
          gifts++
          expect(Number(row.find('[data-test=trick-gift] [data-card]').attributes('data-card'))).toBe(tr.gift)
        }
      })
      w.unmount()
    }
    expect(gifts).toBeGreaterThan(0)
  }, 120_000)

  it('criterion 5: the difference before and after rounding, the kontra, the radelc; klop points', () => {
    let normal = 0
    let klop = 0
    let radelcs = 0
    for (const r of reviews()) {
      const res = r.result
      const w = mountResult(r)
      const line = w.find('[data-test=difference]')
      const normalContract = res.contract !== null && res.contract >= 1 && res.contract <= 6 && res.parts[res.declarer!][6] === 0
      expect(line.exists()).toBe(normalContract)
      if (normalContract) {
        normal++
        const exact = res.declarerPoints - 35
        const rounded = Math.floor((exact + 2) / 5) * 5
        expect(line.text()).toContain(t('review.difference', { points: res.declarerPoints, exact: signed(exact), rounded: signed(rounded) }))
        // The last number is the engine's difference part.
        expect(line.text().endsWith(signed(res.parts[res.declarer!][1]))).toBe(true)
        // A radelc is named exactly when the declarer had one.
        const radelc = res.radelciBefore[res.declarer!] > 0
        expect(line.text().includes(t('review.differenceRadelc', { total: signed(res.parts[res.declarer!][1]) }))).toBe(radelc)
        if (radelc) radelcs++
      }
      if (res.contract === 0) {
        klop++
        for (let s = 0; s < 4; s++) expect(w.find(`[data-test=klop-points-${s}]`).text()).toBe(`${seat(s)} ${r.seatPoints![s]}`)
        // The rule that decided each entry, read against the engine's klop part.
        const rules = w.findAll('[data-test=klop-rule]').map((l) => ({ kind: l.attributes('data-kind'), text: l.text() }))
        // A radelc doubles a seat's klop part (its only part).
        const klopPart = (s: number) => res.parts[s][8] / (res.doubled[s] ? 2 : 1)
        const full = [0, 1, 2, 3].filter((s) => r.seatPoints![s] >= 35)
        const empty = [0, 1, 2, 3].filter((s) => !full.includes(s) && r.tricks.every((x) => x.winner !== s))
        for (const s of full) {
          expect(klopPart(s)).toBe(-70)
          expect(rules.some((l) => l.kind === 'full' && l.text.startsWith(`${seat(s)}:`))).toBe(true)
        }
        for (const s of empty) {
          expect(klopPart(s)).toBe(70)
          expect(rules.some((l) => l.kind === 'empty' && l.text.startsWith(`${seat(s)}:`))).toBe(true)
        }
        if (!full.length && !empty.length) {
          expect(rules.map((l) => l.kind)).toEqual(['points'])
          for (let s = 0; s < 4; s++) expect(klopPart(s)).toBe(-(Math.floor((r.seatPoints![s] + 2) / 5) * 5))
        } else {
          expect(rules.filter((l) => l.kind === 'rest')).toHaveLength(full.length + empty.length < 4 ? 1 : 0)
          for (let s = 0; s < 4; s++) if (!full.includes(s) && !empty.includes(s)) expect(klopPart(s)).toBe(0)
        }
      }
      w.unmount()
    }
    expect(normal).toBeGreaterThan(0)
    expect(klop).toBeGreaterThan(0)
    expect(radelcs).toBeGreaterThan(0)
  }, 120_000)

  it('criterion 6: each announcement with its announcer, kontras and outcome, decided on its fact', () => {
    let seen = 0
    for (const r of reviews()) {
      const res = r.result
      if (res.declarer === null) continue
      const w = mount(DealReviewSections, { props: { review: r } })
      const side = new Set([res.declarer, ...(res.partner !== null ? [res.partner] : [])])
      res.announced.forEach((by, b) => {
        if (by === null) return
        seen++
        const a = w.find(`[data-test=announcement][data-bonus="${b}"]`)
        expect(a.find('[data-test=announcement-by]').text()).toContain(seat(by))
        const kontras = r.events.filter((e) => e.kind === 'kontra' && e.value === b + 1)
        expect(a.findAll('[data-test=announcement-kontra]')).toHaveLength(kontras.length ? 1 : 0)
        const owner = side.has(by)
        // Pagat ultimo stands with its announcer (spec 041), the rest with the declarer.
        const part = b === 3 && !owner ? -res.parts[by][5] : res.parts[res.declarer!][2 + b] || res.parts[by][2 + b]
        const outcome = a.attributes('data-outcome')
        expect(outcome).toBe(part === 0 ? 'void' : part > 0 === owner ? 'made' : 'failed')
        if (outcome === 'void') return
        // The fact agrees with the engine's outcome.
        const pile = owner ? r.declarerPile : r.opponentsPile
        const last = r.tricks[r.tricks.length - 1]
        const made = outcome === 'made'
        if (b === 0) expect([0, 20, 21].every((c) => pile.includes(c))).toBe(made)
        if (b === 1) expect(KINGS.every((c) => pile.includes(c))).toBe(made)
        if (b === 2) expect(r.calledKing !== null && last.cards.includes(r.calledKing) && side.has(last.winner) === owner).toBe(made)
        if (b === 3) expect(last.cards.includes(0) && side.has(last.winner) === owner).toBe(made)
        if (b === 4) expect(r.tricks.length === 12 && r.tricks.every((x) => side.has(x.winner) === owner)).toBe(made)
      })
      w.unmount()
    }
    expect(seen).toBeGreaterThan(10)
  }, 120_000)

  it('criterion 7: a bonus line names its announcer; the lines still add up to the entry', () => {
    for (const r of reviews()) {
      const w = mountResult(r)
      for (let s = 0; s < 4; s++) {
        const box = w.find(`[data-test=lines-${s}]`)
        const values = box.findAll('[data-test=line] .num').map((n) => Number(n.text().replace('−', '-').replace('+', '')))
        expect(values.reduce((a, b) => a + b, 0)).toBe(r.result.entries[s])
        for (const l of box.findAll('[data-test=line]')) {
          if (l.text().includes(', napoved: ')) {
            const by = r.result.announced.find((x) => x !== null && l.text().includes(seat(x)))
            expect(by).not.toBeUndefined()
          }
        }
      }
      w.unmount()
    }
  }, 120_000)

  it('criteria 8 to 10: the bidding, the talon in packets, the discards, the hands', () => {
    let taken = 0
    for (const r of reviews()) {
      const w = mount(DealReviewSections, { props: { review: r } })
      const bids = r.events.filter((e) => e.seat !== null && ['pass', 'bid', 'contract', 'king'].includes(e.kind))
      expect(w.findAll('[data-test=bid-line]')).toHaveLength(bids.length)
      if (r.result.partner !== null) expect(w.find('[data-test=partner-line]').text()).toBe(t('review.partner', { seat: seat(r.result.partner) }))
      const packetsShown = w.findAll('[data-test=talon-packet]')
      expect(packetsShown).toHaveLength(r.packetSize ? 6 / r.packetSize : 1)
      const cards = packetsShown.flatMap((p) => p.findAll('[data-card]').map((c) => Number(c.attributes('data-card'))))
      expect(cards).toEqual(r.talon)
      if (r.takenPacket !== null) {
        taken++
        expect(packetsShown[r.takenPacket].attributes('data-taken')).toBe('true')
      }
      expect(w.find('[data-test=talon-to]').text()).toBe(t(`review.talonTo.${r.talonTo}` as Key))
      if (r.discards.length) {
        expect(w.findAll('[data-test=discards] [data-card]').map((c) => Number(c.attributes('data-card'))).sort()).toEqual([...r.discards].sort())
      }
      const hands = w.findAll('[data-test=hand-row]')
      expect(hands).toHaveLength(4)
      hands.forEach((h, s) => {
        const shown = h.findAll('[data-card]').map((c) => Number(c.attributes('data-card')))
        expect([...shown].sort((a, b) => a - b)).toEqual([...r.hands[s]].sort((a, b) => a - b))
      })
      w.unmount()
    }
    expect(taken).toBeGreaterThan(0)
  }, 120_000)

  it('criterion 11: the score lines are open, the other sections folded', () => {
    const r = reviewOf(randomDeal(5000))
    const w = mountResult(r)
    expect(w.find('[data-test=sec-score]').attributes('open')).toBeDefined()
    for (const s of ['announcements', 'bidding', 'talon', 'tricks', 'hands']) {
      expect(w.find(`[data-test=sec-${s}]`).attributes('open')).toBeUndefined()
    }
  }, 120_000)
})

/** Waits until the bots and the pause are done. */
async function settle(game: ReturnType<typeof useGameStore>) {
  for (let i = 0; i < 2000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
    if (game.pause) game.clearPause()
    await new Promise((r) => setTimeout(r, 0))
  }
}

async function playDeal(game: ReturnType<typeof useGameStore>, pick: Picker) {
  await settle(game)
  while (!game.live!.isOver) {
    const legal = game.live!.legal
    await game.act([legal[pick.index(legal.length)]])
    await settle(game)
  }
}

async function ready() {
  const game = useGameStore()
  const { client } = inProcessClient()
  game.connect(client)
  await game.hello()
  await game.init()
  return game
}

describe('spec 023, criterion 13: earlier deals of the session', () => {
  it('every finished deal opens its review, also after a reload; a deal not finished has none', async () => {
    const game = await ready()
    await game.start('rules')
    const pick = new Picker(13n)
    await playDeal(game, pick)
    const first = game.live!.result!
    await game.nextDeal()
    await playDeal(game, pick)
    const second = game.live!.result!
    const one = await game.reviewDeal(1)
    expect(one.kind).toBe('review')
    if (one.kind === 'review') expect(one.review.result).toEqual(first)
    const two = await game.reviewDeal(2)
    if (two.kind === 'review') expect(two.review.result).toEqual(second)
    else throw new Error('no review of deal 2')
    // The record is in the session's snapshot, which is what storage keeps.
    expect(JSON.parse(game.live!.snapshot).rows[0].record).toBe(first.record)

    // A reload: a new page on the same storage resumes; the review is read
    // from the resumed snapshot, so it came from IndexedDB.
    await game.nextDeal()
    setActivePinia(createPinia())
    const again = await ready()
    expect(await again.resume()).toBe(true)
    const reloaded = await again.reviewDeal(1)
    if (reloaded.kind === 'review') expect(reloaded.review.result).toEqual(first)
    else throw new Error('no review after the reload')
    // Deal 3 is not finished: nothing to review.
    expect((await again.reviewDeal(3)).kind).toBe('none')
  }, 60_000)

  it('a record that no longer replays on this engine is "unavailable"', async () => {
    const game = await ready()
    const rec = JSON.parse(randomDeal(5001))
    rec.engine_version = '0.0.1-made-up'
    rec.decisions[rec.decisions.length - 1].chosen = 159
    expect((await game.review(JSON.stringify(rec))).kind).toBe('unavailable')
  })

  it('the past sheet: a row opens its deal; a record that no longer replays shows the entries and one line', async () => {
    const game = await ready()
    await game.start('rules')
    const pick = new Picker(31n)
    await playDeal(game, pick)
    await game.nextDeal()
    const w = mount(TableView, { attachTo: document.body })
    // Deal 2 is in play: the session sheet is opened by hand.
    useTableStore().sessionSheetOpen = true
    await flushPromises()
    const one = await game.reviewDeal(1)
    if (one.kind !== 'review') throw new Error('no review of deal 1')
    await w.findAll('[data-test=row-review]')[0].trigger('click')
    for (let i = 0; i < 50 && !w.find('[data-test=past-sheet] [data-test=review]').exists(); i++) await flushPromises()
    const winners = w.findAll('[data-test=past-sheet] [data-test=trick-row]').map((r) => Number(r.attributes('data-winner')))
    expect(winners).toEqual(one.review.tricks.map((x) => x.winner))
    await w.find('[data-test=past-close]').trigger('click')
    expect(w.find('[data-test=past-sheet]').exists()).toBe(false)

    // A record from another engine version (D135) that does not replay.
    const snap = JSON.parse(game.live!.snapshot)
    const rec = JSON.parse(snap.rows[0].record)
    rec.engine_version = '0.0.1-made-up'
    rec.decisions[rec.decisions.length - 1].chosen = 159
    snap.rows[0].record = JSON.stringify(rec)
    game.live!.snapshot = JSON.stringify(snap)
    await w.findAll('[data-test=row-review]')[0].trigger('click')
    for (let i = 0; i < 50 && !w.find('[data-test=past-status]').text().includes('pogona'); i++) await flushPromises()
    expect(w.find('[data-test=past-status]').text()).toBe(t('review.unavailable'))
    const entries = game.live!.info.rows[0].entries.map((e, s) => `${seat(s)} ${signed(e)}`).join(' · ')
    expect(w.find('[data-test=past-entries]').text()).toBe(entries)
    w.unmount()
  }, 60_000)

  it('the session table: a row number opens that deal', async () => {
    const info = {
      seed: '1',
      level: 'rules' as const,
      deal: 3,
      dealer: 0,
      totals: [0, 0, 0, 0] as [number, number, number, number],
      radelci: [0, 0, 0, 0] as [number, number, number, number],
      rows: [1, 2].map((deal) => ({ deal, entries: [0, 0, 0, 0] as [number, number, number, number], radelciAfter: [0, 0, 0, 0] as [number, number, number, number], contract: 1, declarer: 0 })),
      ended: null,
    }
    const w = mount(SessionTable, { props: { info } })
    await w.findAll('[data-test=row-review]')[1].trigger('click')
    expect(w.emitted('open')).toEqual([[2]])
  })
})

describe('spec 023, criterion 17: the review on the sheet is the deal just finished', () => {
  it('after "Naslednja igra" the sheet reviews the new deal, not the previous one', async () => {
    const game = await ready()
    await game.start('rules')
    const w = mount(TableView, { attachTo: document.body })
    const pick = new Picker(17n)
    for (let deal = 1; deal <= 2; deal++) {
      if (deal === 2) await game.nextDeal()
      await playDeal(game, pick)
      for (let i = 0; i < 50 && !w.find('[data-test=review]').exists(); i++) {
        await flushPromises()
        await new Promise((r) => setTimeout(r, 0))
      }
      const winners = w.findAll('[data-test=sheet] [data-test=trick-row]').map((r) => Number(r.attributes('data-winner')))
      expect(winners, `deal ${deal}`).toEqual(game.live!.view.tricks.map((x) => x.winner))
      const firstCards = w.findAll('[data-test=sheet] [data-test=trick-row]')[0].findAll('[data-card]').map((c) => Number(c.attributes('data-card')))
      expect(firstCards.slice(0, 4), `deal ${deal}`).toEqual(game.live!.view.tricks[0].cards)
    }
    w.unmount()
  }, 120_000)
})
