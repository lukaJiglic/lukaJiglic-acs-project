// The lines of a deal's review (spec 023, criteria 4 to 10). Every number
// is the engine's: the score parts, the points, the piles and the events
// of the review. Nothing here scores; it only reads and counts.
import type { DealResult, DealReview, EventView } from '../engine/types'
import { KINGS } from './cards'

/** Normal contracts: tri, dve, ena, solo tri, solo dve, solo ena. */
export const isNormal = (contract: number | null): boolean => contract !== null && contract >= 1 && contract <= 6

/** The three cards of the trula: pagat, mond, škis. */
export const TRULA = [0, 20, 21]
const PAGAT = 0

/** The kontra factor of a level: 1, 2, 4, 8, 16. */
const factor = (level: number): number => 2 ** level

/**
 * The difference before and after rounding to 5 (criterion 5), for a
 * normal contract with no valat. `total` is the engine's difference part
 * of the declarer's entry; `rounded` is that part before the kontra on the
 * game and before a radelc doubled it.
 */
export interface Difference {
  points: number
  exact: number
  rounded: number
  kontra: number
  radelc: boolean
  total: number
}

export function difference(r: DealResult): Difference | null {
  if (!isNormal(r.contract) || r.declarer === null) return null
  const p = r.parts[r.declarer]
  // A valat removes the game and the difference (D125).
  if (p[6] !== 0) return null
  const kontra = r.kontra[0]
  // A radelc doubles every part; `doubled` is false when the doubled
  // parts happen to sum to the plain entry, so read the radelc itself.
  const radelc = r.radelciBefore[r.declarer] > 0
  const total = p[1]
  return {
    points: r.declarerPoints,
    exact: r.declarerPoints - 35,
    rounded: total / factor(kontra) / (radelc ? 2 : 1),
    kontra,
    radelc,
    total,
  }
}

/** One level of kontra and the seat that said it. */
export interface KontraSaid {
  level: number
  seat: number
}

/** The kontras said on a target (0 the game, 1 to 5 the bonuses), in order. */
export function kontrasOn(events: EventView[], target: number): KontraSaid[] {
  return events
    .filter((e) => e.kind === 'kontra' && e.value === target && e.seat !== null)
    .map((e, i) => ({ level: i + 1, seat: e.seat! }))
}

export type Outcome = 'made' | 'failed' | 'void'

/** What an announced bonus was decided on (criterion 6). */
export type Fact =
  | { kind: 'held'; n: number; of: number }
  | { kind: 'lastTrick'; winner: number; inIt: boolean }
  | { kind: 'tricks'; n: number; of: number }

export interface Announcement {
  /** 0 trula, 1 kralji, 2 kralj ultimo, 3 pagat ultimo, 4 valat. */
  bonus: number
  seat: number
  kontras: KontraSaid[]
  outcome: Outcome
  fact: Fact
}

/** Seats on the declarer's side: the declarer and the true partner. */
export function declarerSide(r: DealResult): Set<number> {
  const side = new Set<number>()
  if (r.declarer !== null) side.add(r.declarer)
  if (r.partner !== null) side.add(r.partner)
  return side
}

/** Each announced bonus with its announcer, kontras, outcome and fact. */
export function announcements(review: DealReview): Announcement[] {
  const r = review.result
  if (r.declarer === null) return []
  const side = declarerSide(r)
  const last = review.tricks[review.tricks.length - 1]
  const out: Announcement[] = []
  r.announced.forEach((seat, bonus) => {
    if (seat === null) return
    const ownerIsDeclarers = side.has(seat)
    const pile = new Set(ownerIsDeclarers ? review.declarerPile : review.opponentsPile)
    // The announcer writes plus when the bonus was made: as one of the
    // declarer's side, or alone for pagat ultimo (S41 b, spec 041). Where an
    // opponent writes nothing, the declarer writes the opposite.
    const own = r.parts[seat][2 + bonus]
    const part = own !== 0 || ownerIsDeclarers ? own : -r.parts[r.declarer!][2 + bonus]
    const outcome: Outcome = part === 0 ? 'void' : part > 0 ? 'made' : 'failed'
    let fact: Fact
    if (bonus === 0) fact = { kind: 'held', n: TRULA.filter((c) => pile.has(c)).length, of: 3 }
    else if (bonus === 1) fact = { kind: 'held', n: KINGS.filter((c) => pile.has(c)).length, of: 4 }
    else if (bonus === 2)
      fact = { kind: 'lastTrick', winner: last?.winner ?? -1, inIt: review.calledKing !== null && !!last?.cards.includes(review.calledKing) }
    else if (bonus === 3) fact = { kind: 'lastTrick', winner: last?.winner ?? -1, inIt: !!last?.cards.includes(PAGAT) }
    else fact = { kind: 'tricks', n: review.tricks.filter((t) => side.has(t.winner)).length, of: 12 }
    out.push({ bonus, seat, kontras: kontrasOn(review.events, bonus + 1), outcome, fact })
  })
  return out
}

/** One line of the bidding (criterion 8). */
export type BidLine =
  | { kind: 'pass'; seat: number }
  | { kind: 'bid'; seat: number; contract: number }
  | { kind: 'contract'; seat: number; contract: number }
  | { kind: 'king'; seat: number; king: number }
  /** The raise to barvni valat (spec 037). */
  | { kind: 'raise'; seat: number }

export function bidLines(events: EventView[]): BidLine[] {
  const lines: BidLine[] = []
  for (const e of events) {
    if (e.seat === null) continue
    if (e.kind === 'pass') lines.push({ kind: 'pass', seat: e.seat })
    else if (e.kind === 'bid') lines.push({ kind: 'bid', seat: e.seat, contract: e.value! })
    else if (e.kind === 'contract') lines.push({ kind: 'contract', seat: e.seat, contract: e.value! })
    else if (e.kind === 'king') lines.push({ kind: 'king', seat: e.seat, king: e.value! })
    else if (e.kind === 'barvniValat') lines.push({ kind: 'raise', seat: e.seat })
  }
  return lines
}

/** The bidding lines with the decision behind each (spec 025, criterion 22). */
export function bidRows(review: DealReview): { line: BidLine; decision: number | null }[] {
  return review.events.flatMap((e, i) => bidLines([e]).map((line) => ({ line, decision: review.decisions.events[i] })))
}

/** The decision that announced `bonus`; null when nobody did. */
export function announceDecision(review: DealReview, bonus: number): number | null {
  const i = review.events.findIndex((e) => e.kind === 'announce' && e.value === bonus)
  return i < 0 ? null : review.decisions.events[i]
}

/** The decisions of the kontras on a target, beside `kontrasOn`. */
export function kontraDecisions(review: DealReview, target: number): (number | null)[] {
  return review.events.flatMap((e, i) =>
    e.kind === 'kontra' && e.value === target && e.seat !== null ? [review.decisions.events[i]] : [],
  )
}

/** The decision that took the packet; null without a pick. */
export function packetDecision(review: DealReview): number | null {
  const i = review.events.findIndex((e) => e.kind === 'talonTaken')
  return i < 0 ? null : review.decisions.events[i]
}

/** The talon in its packets; one packet of six when there was no pick. */
export function packets(review: DealReview): number[][] {
  const size = review.packetSize ?? 6
  if (size <= 0) return [review.talon]
  const out: number[][] = []
  for (let i = 0; i < review.talon.length; i += size) out.push(review.talon.slice(i, i + size))
  return out
}

/** One trick of the review (criterion 4): its cards with their seats, and the winner. */
export interface TrickRow {
  n: number
  plays: { seat: number; card: number; wins: boolean }[]
  winner: number
  gift: number | null
}

export function trickRows(review: DealReview): TrickRow[] {
  return review.tricks.map((t, i) => ({
    n: i + 1,
    plays: t.cards.map((card, k) => {
      const seat = (t.leader + k) % 4
      return { seat, card, wins: seat === t.winner }
    }),
    winner: t.winner,
    gift: t.gift,
  }))
}

/** The klop rule that decided a seat's entry (criterion 5). */
export type KlopRule = { kind: 'full'; seat: number; points: number } | { kind: 'empty'; seat: number } | { kind: 'rest' } | { kind: 'points' }

/** Klop points from which a seat is full (S28 b). */
const KLOP_FULL_POINTS = 35

/**
 * The rule lines of a klop: each seat with 35 points or more writes −70,
 * each seat with no trick +70, and then the others write 0. If no seat is
 * full or empty, each writes minus its points rounded to 5.
 */
export function klopRules(review: DealReview): KlopRule[] {
  const points = review.seatPoints
  if (review.result.contract !== 0 || !points) return []
  const won = [0, 1, 2, 3].map((s) => review.tricks.filter((t) => t.winner === s).length)
  const lines: KlopRule[] = []
  for (let s = 0; s < 4; s++) {
    if (points[s] >= KLOP_FULL_POINTS) lines.push({ kind: 'full', seat: s, points: points[s] })
    else if (won[s] === 0) lines.push({ kind: 'empty', seat: s })
  }
  if (!lines.length) return [{ kind: 'points' }]
  if (lines.length < 4) lines.push({ kind: 'rest' })
  return lines
}
