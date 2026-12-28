// What the graded deals teach (spec 051): the open puzzles and the numbers of
// "Napredek". Pure functions of the stored deals and their grades.
import { countOf, type StoredGrade, type StoredGrades } from '../explain/stored-grades'
import type { StoredDeal } from './deals'
import { sharedOfRecord } from './single'

export type GradesById = Readonly<Record<string, StoredGrades | null | undefined>>

export interface Puzzle {
  /** The deal and the decision: the mark on this device. */
  key: string
  deal: StoredDeal
  grade: StoredGrade
}

export interface PuzzleMarks {
  solved: string[]
  /** Tried and not solved, in the order they were tried. */
  later: string[]
}

const isPuzzle = (g: StoredGrade) => g.rare || g.grade === 'mistake' || g.grade === 'blunder'

/** The open puzzles (criteria 1 and 4): the largest loss first, then those already tried. */
export function puzzlesOf(deals: readonly StoredDeal[], grades: GradesById, marks: PuzzleMarks): Puzzle[] {
  const all = deals
    // A deal of the adviser cannot be laid again: its cards are not all known.
    .filter((d) => !d.entered && grades[d.id] && sharedOfRecord(d.record))
    .flatMap((deal) => grades[deal.id]!.list.filter(isPuzzle).map((grade) => ({ key: `${deal.id}#${grade.decision}`, deal, grade })))
    .filter((p) => !marks.solved.includes(p.key))
  const tried = (p: Puzzle) => marks.later.indexOf(p.key)
  return all.sort((a, b) => tried(a) - tried(b) || b.grade.gap - a.grade.gap)
}

/** Under this many deals the numbers say little (criterion 10). */
export const FEW_DEALS = 20
const BLOCK = 10

export interface Numbers {
  deals: number
  /** The deals whose grades are there; the mistakes are per deal of these. */
  graded: number
  mean: number | null
  mistakes: number | null
  blunders: number | null
}

export interface Block extends Numbers {
  /** The first and last deal, counted from the oldest, 1. */
  from: number
  to: number
}

/** "11–20", or the number of the only deal. */
export const blockName = (b: { from: number; to: number }): string => (b.from === b.to ? `${b.from}` : `${b.from}\u2013${b.to}`)

export const PHASE_GROUPS = ['bidding', 'talon', 'announcements', 'play'] as const
export type PhaseGroup = (typeof PHASE_GROUPS)[number]

const GROUP: Record<string, PhaseGroup> = {
  bidding: 'bidding',
  contractChoice: 'bidding',
  kingCall: 'talon',
  talonPick: 'talon',
  discard: 'talon',
  announcements: 'announcements',
  play: 'play',
}

export interface Progress extends Numbers {
  few: boolean
  blocks: Block[]
  /** Mistakes and gross mistakes per graded deal. */
  phases: { phase: PhaseGroup; mistakes: number; blunders: number }[]
}

function numbers(deals: readonly StoredDeal[], grades: GradesById): Numbers {
  const lists = deals.flatMap((d) => (grades[d.id] ? [grades[d.id]!.list] : []))
  const per = (sum: number, n: number) => (n ? sum / n : null)
  const total = (grade: 'mistake' | 'blunder') => lists.reduce((n, list) => n + countOf(list, grade), 0)
  return {
    deals: deals.length,
    graded: lists.length,
    mean: per(deals.reduce((n, d) => n + d.entry, 0), deals.length),
    mistakes: per(total('mistake'), lists.length),
    blunders: per(total('blunder'), lists.length),
  }
}

/** "Napredek" (criterion 9). `deals` newest first, as `storedDeals` gives them. */
export function progressOf(deals: readonly StoredDeal[], grades: GradesById): Progress {
  const played = deals.filter((d) => !d.entered).reverse()
  const blocks: Block[] = []
  for (let k = 0; k < played.length; k += BLOCK) {
    const part = played.slice(k, k + BLOCK)
    blocks.push({ from: k + 1, to: k + part.length, ...numbers(part, grades) })
  }
  const list = played.flatMap((d) => grades[d.id]?.list ?? [])
  const whole = numbers(played, grades)
  return {
    ...whole,
    few: played.length < FEW_DEALS,
    blocks,
    phases: PHASE_GROUPS.map((phase) => {
      const mine = list.filter((g) => GROUP[g.phase] === phase)
      return { phase, mistakes: countOf(mine, 'mistake') / (whole.graded || 1), blunders: countOf(mine, 'blunder') / (whole.graded || 1) }
    }),
  }
}
