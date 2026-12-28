// "Računalo" (spec 052): the form a player fills in after a deal at a real
// table, and the sheet the engine crate reckons it from. Nothing here adds
// up a score.
import type { CalculatorSheet, ClaimSide } from '../engine/types'
import { rulesText, type RuleValues } from './rules'

/** The bonuses in the engine's order. */
export const BONUSES = ['trula', 'kralji', 'kraljUltimo', 'pagatUltimo', 'valat'] as const
export type BonusName = (typeof BONUSES)[number]

export interface BonusForm {
  /** The side that made it; null for nobody. */
  side: ClaimSide | null
  /** Who announced it; null for nobody. */
  by: number | null
  kontra: number
}

export interface CalculatorForm {
  contract: number | null
  declarer: number | null
  partner: number | null
  /** The declarer held the called king. */
  alone: boolean
  /** Card points of the declarer's side. */
  points: number | null
  /** 35 points and a card (S24 b). */
  onACard: boolean
  won: boolean | null
  /** The points of each seat in a klop, as typed. */
  klop: (number | null)[]
  bonuses: Record<BonusName, BonusForm>
  /** Who played the pagat to the last trick. */
  pagatPlayer: number | null
  /** The kontra on the game. */
  kontra: number
  /** Who lost the mond. */
  mond: number | null
}

const nobody = (): BonusForm => ({ side: null, by: null, kontra: 0 })
export const freshForm = (): CalculatorForm => ({
  contract: null,
  declarer: null,
  partner: null,
  alone: false,
  points: null,
  onACard: false,
  won: null,
  klop: [null, null, null, null],
  bonuses: { trula: nobody(), kralji: nobody(), kraljUltimo: nobody(), pagatUltimo: nobody(), valat: nobody() },
  pagatPlayer: null,
  kontra: 0,
  mond: null,
})

const KLOP = 0
export const SOLO_BREZ = 8
/** The two contracts of the switch S6. */
const EXTRA = [9, 10]
export const ALL_POINTS = 70

/** The contracts of the rules, from the lowest. */
export const contractsOf = (rules: RuleValues): number[] =>
  Array.from({ length: 12 }, (_, c) => c).filter((c) => rules.S6 === 'a' || !EXTRA.includes(c))

/** The highest kontra of the rules (S18). */
export const mostKontra = (rules: RuleValues): number => (rules.S18 === 'b' ? 2 : 4)

/** What the form asks for (criterion 4). */
export interface Asked {
  declarer: boolean
  partner: boolean
  points: boolean
  /** The mark "35 points and a card". */
  card: boolean
  won: boolean
  klop: boolean
  /** The bonuses that can be scored. */
  bonuses: BonusName[]
  /** Who played the pagat: only its player writes it, and nobody announced it. */
  pagatPlayer: boolean
  kontra: boolean
  mond: boolean
}

export function asked(form: CalculatorForm, rules: RuleValues): Asked {
  const c = form.contract !== null && contractsOf(rules).includes(form.contract) ? form.contract : null
  const normal = c !== null && c >= 1 && c <= 6
  const calls = c !== null && c >= 1 && c <= 3
  const { valat, pagatUltimo } = form.bonuses
  // Beside a valat only a lost mond counts (D125).
  const onlyValat = normal && (valat.side !== null || valat.by !== null)
  const bonuses = BONUSES.filter((b) => normal && (b === 'valat' || !onlyValat) && (b !== 'kraljUltimo' || calls))
  const points = (normal && !onlyValat) || c === SOLO_BREZ
  return {
    declarer: c !== null && c !== KLOP,
    partner: calls,
    points,
    card: points && form.points === 35,
    won: c !== null && c >= 7 && c !== SOLO_BREZ,
    klop: c === KLOP,
    bonuses,
    pagatPlayer: rules.S41 === 'b' && bonuses.includes('pagatUltimo') && pagatUltimo.side !== null && pagatUltimo.by === null,
    kontra: c !== null && c !== KLOP && !onlyValat,
    mond: normal || c === SOLO_BREZ,
  }
}

/** Whether a seat plays with the declarer. */
const ours = (form: CalculatorForm, seat: number | null): boolean => seat !== null && (seat === form.declarer || seat === form.partner)

/** The seats that may have announced a bonus: kralj ultimo only the side that holds the king. */
export const announcers = (form: CalculatorForm, bonus: BonusName): number[] => [0, 1, 2, 3].filter((s) => bonus !== 'kraljUltimo' || ours(form, s))

/** The form after a choice. What the choice makes impossible is taken back. */
export function withChoice(form: CalculatorForm, choice: Partial<CalculatorForm>): CalculatorForm {
  const next = { ...form, ...choice }
  if (next.partner !== null && (next.partner === next.declarer || next.alone)) next.partner = null
  const bonuses = { ...next.bonuses }
  for (const b of BONUSES) {
    const known = announcers(next, b).includes(bonuses[b].by ?? -1)
    if (!known && (bonuses[b].by !== null || bonuses[b].kontra)) bonuses[b] = { ...bonuses[b], by: null, kontra: 0 }
  }
  return { ...next, bonuses }
}

/**
 * The four fields of a klop: the last empty one holds what is left of 70. Three
 * piles of 69 leave it open: each may have lost a third, so 0 is as good as 1.
 */
export function klopPoints(typed: readonly (number | null)[]): (number | null)[] {
  const empty = typed.filter((p) => p === null).length
  if (empty !== 1) return [...typed]
  const left = ALL_POINTS - typed.reduce<number>((sum, p) => sum + (p ?? 0), 0)
  if (left === 1) return [...typed]
  return typed.map((p) => p ?? Math.max(0, left))
}

/** A field of points: digits up to 70, or nothing. */
export function pointsIn(text: string): number | null {
  const digits = text.replace(/\D/g, '').slice(0, 2)
  return digits === '' ? null : Math.min(ALL_POINTS, Number(digits))
}

export type Missing = 'contract' | 'declarer' | 'partner' | 'points' | 'won' | 'klop' | 'klopLast' | 'pagatPlayer'

/** The sheet of a whole form, or the first thing that is not filled in. */
export function sheetOf(form: CalculatorForm, rules: RuleValues, radelci: readonly number[]): { sheet: CalculatorSheet } | { missing: Missing } {
  const ask = asked(form, rules)
  const { contract } = form
  if (contract === null || !(ask.declarer || ask.klop)) return { missing: 'contract' }
  const klop = klopPoints(form.klop)
  if (ask.klop && klop.includes(null)) return { missing: klop.filter((p) => p === null).length === 1 ? 'klopLast' : 'klop' }
  if (ask.declarer && form.declarer === null) return { missing: 'declarer' }
  if (ask.partner && form.partner === null && !form.alone) return { missing: 'partner' }
  if (ask.points && form.points === null) return { missing: 'points' }
  if (ask.won && form.won === null) return { missing: 'won' }
  if (ask.pagatPlayer && form.pagatPlayer === null) return { missing: 'pagatPlayer' }
  const claim = (b: BonusName) => (ask.bonuses.includes(b) ? { by: form.bonuses[b].by, side: form.bonuses[b].side } : { by: null, side: null })
  const sheet: CalculatorSheet = {
    rules: rulesText(rules),
    radelci: [...radelci],
    contract,
    declarer: ask.declarer ? form.declarer : null,
    partner: ask.partner ? form.partner : null,
    points: ask.points ? form.points : null,
    onACard: ask.card && form.onACard,
    won: ask.won ? form.won : null,
    klop: ask.klop ? klop.map((p) => p ?? 0) : null,
    trula: claim('trula'),
    kralji: claim('kralji'),
    kraljUltimo: claim('kraljUltimo'),
    pagatUltimo: claim('pagatUltimo'),
    pagatPlayer: ask.pagatPlayer ? form.pagatPlayer : null,
    valat: claim('valat'),
    kontra: [ask.kontra ? form.kontra : 0, ...BONUSES.map((b) => (ask.bonuses.includes(b) ? form.bonuses[b].kontra : 0))],
    mond: ask.mond ? form.mond : null,
  }
  return { sheet }
}

/** One deal of the evening's record. */
export interface CalculatorRow {
  contract: number
  declarer: number | null
  entries: number[]
  /** The radelci before the deal, for "Izbriši zadnjo igro". */
  before: number[]
}

export const totalsOf = (rows: readonly CalculatorRow[]): number[] => [0, 1, 2, 3].map((s) => rows.reduce((sum, r) => sum + r.entries[s], 0))
