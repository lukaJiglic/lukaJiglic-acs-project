// The rules of the coach and of the grades (spec 026, criterion 8). Every
// threshold of both is in this file; no component holds a number.
//
// The gap is the estimate of the agent's choice minus that of the learner's
// action, in relative points. A move is rare when the agent gives it under
// 1%: its estimate is not reliable, so it never shows a number (reading 3).
import type { Judgement } from '../engine/types'
import { slotCard } from '../game/slots'

export type Strictness = 'mild' | 'medium' | 'strict'
export const STRICTNESS: readonly Strictness[] = ['mild', 'medium', 'strict']
export const DEFAULT_STRICTNESS: Strictness = 'medium'

/** The gap from which the coach stops: blago, srednje, strogo (D308). */
export const STOP_POINTS: Record<Strictness, number> = { mild: 13, medium: 9, strict: 6 }

/** Under this policy an action is rare (D201). */
export const RARE = 0.01

export type Grade = 'best' | 'good' | 'inaccuracy' | 'mistake' | 'blunder'
export const GRADES: readonly Grade[] = ['best', 'good', 'inaccuracy', 'mistake', 'blunder']

/** The gap from which each grade after `best` starts (D308). */
const GRADE_POINTS: readonly number[] = [3, 6, 11, 22]

/**
 * Card play, by the rule of criterion 2: the coach stops a group's moves,
 * and they count as key moments, only if the group's loss was measured.
 * All four were on the shipped model (2026-12-15, `coach.json` in its
 * folder under models/): 400 decisions each, mean loss in points with the
 * 95% interval.
 */
const PLAY_SPLIT = 9
const PLAY_FROM = 6
const PLAY_GROUPS = {
  rareNear: true, // under 1%, gap under 9: 4.1 (2.3 to 5.8)
  rareFar: true, // under 1%, gap 9 or more: 32.5 (26.2 to 39.4)
  near: true, // gap 6 to 9: 3.1 (1.1 to 5.6)
  far: true, // gap 9 or more: 4.3 (1.5 to 7.4)
}

/** What the rules say about one judged decision. */
export interface Verdict {
  /**
   * `forced`: no other action. `same`: the agent does this too. `unjudged`:
   * the agent was never trained on the action (reading 7). These never stop.
   */
  kind: 'forced' | 'same' | 'unjudged' | 'other'
  rare: boolean
  /** The estimated loss; a negative gap counts as 0 (reading 2). */
  gap: number
  /** Null: no grade word (forced, not judged, or a rare card that was not measured as a loss). */
  grade: Grade | null
  /**
   * The whole points to show, or null where no number belongs. Card play
   * never has one: the estimates there are too large (D318).
   */
  points: number | null
}

function sameSet(a: readonly number[], b: readonly number[]): boolean {
  return a.length === b.length && a.every((x) => b.includes(x))
}

function gradeOf(gap: number): number {
  return GRADE_POINTS.filter((from) => gap >= from).length
}

/** In card play: is the move of a measured group? Elsewhere always. */
function measured(phase: string, rare: boolean, gap: number): boolean {
  if (phase !== 'play') return true
  if (rare) return gap < PLAY_SPLIT ? PLAY_GROUPS.rareNear : PLAY_GROUPS.rareFar
  if (gap < PLAY_FROM) return false
  return gap < PLAY_SPLIT ? PLAY_GROUPS.near : PLAY_GROUPS.far
}

export function verdict(j: Judgement): Verdict {
  const { explanation, steps } = j
  const none = { rare: false, gap: 0, points: null }
  // A discard takes several steps; it is forced when no card is left over.
  // Fewer cards than steps is not forced: when taroks may go only if they
  // must (S14 b), the choice among them opens after the last suit card.
  if (explanation.actions.length === steps.length) return { kind: 'forced', grade: null, ...none }
  const same = j.ownSet
    ? sameSet(
        j.ownSet,
        steps.map((s) => slotCard(s.slot)),
      )
    : steps[0].slot === steps[0].choice || j.sameLater
  if (same) return { kind: 'same', grade: 'best', ...none }
  if (steps.some((s) => !s.choosable)) return { kind: 'unjudged', grade: null, ...none }
  const gap = steps.reduce((sum, s) => sum + Math.max(0, s.choiceQ - s.q), 0)
  const rare = steps.some((s) => s.slot !== s.choice && s.pi < RARE)
  const known = measured(explanation.phase, rare, gap)
  let grade: Grade | null = GRADES[gradeOf(gap)]
  if (rare) grade = known ? GRADES[Math.max(GRADES.indexOf('mistake'), gradeOf(gap))] : null
  const points = explanation.phase !== 'play' && !rare && grade !== 'best' ? Math.round(gap) : null
  return { kind: 'other', rare, gap, grade, points }
}

/** The coach holds the action and asks. A gap equal to the threshold stops. */
export function stops(v: Verdict, phase: string, strictness: Strictness): boolean {
  if (v.kind !== 'other' || !measured(phase, v.rare, v.gap)) return false
  return v.rare || v.gap >= STOP_POINTS[strictness]
}

/** One judged decision of a deal. */
export interface Graded {
  /** The decision's index in the record. */
  decision: number
  phase: string
  judgement: Judgement
  verdict: Verdict
}

export interface DealGrades {
  /** In the order of play, forced decisions left out. */
  list: Graded[]
  mistakes: number
  blunders: number
  /** The sum of the points that are shown: those before the first card. */
  points: number
  /** Moves without a number. */
  rare: number
  /** "Ključni trenutki" (criterion 22): at most three. */
  key: Graded[]
}

const KEY_MOMENTS = 3

/** A move that cost something, by an estimate that was measured. */
const isLoss = ({ phase, verdict: v }: Graded) => v.grade !== null && v.grade !== 'best' && measured(phase, v.rare, v.gap)

export function dealGrades(judgements: readonly Judgement[]): DealGrades {
  const list = judgements
    .map((j) => ({ decision: j.explanation.decision, phase: j.explanation.phase, judgement: j, verdict: verdict(j) }))
    .filter((g) => g.verdict.kind !== 'forced')
  const early = list.filter((g) => g.verdict.rare && g.phase !== 'play')
  // Then the largest losses; the order of play in a tie (the sort is stable).
  const losses = list
    .filter((g) => !early.includes(g) && isLoss(g))
    .sort((a, b) => b.verdict.gap - a.verdict.gap)
  return {
    list,
    mistakes: list.filter((g) => g.verdict.grade === 'mistake').length,
    blunders: list.filter((g) => g.verdict.grade === 'blunder').length,
    points: list.reduce((sum, g) => sum + (g.verdict.points ?? 0), 0),
    rare: list.filter((g) => g.verdict.rare).length,
    key: [...early, ...losses].slice(0, KEY_MOMENTS),
  }
}
