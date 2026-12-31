// The rules of the coach and of the grades (spec 026, criterion 8). Every
// threshold of both is in this file; no component holds a number.
//
// The gap is the estimate of the agent's choice minus that of the learner's
// action, in relative points. A move is rare when the agent gives it under
// 1%: its estimate is not reliable, so it never shows a number (reading 3).
//
// Card play is judged by the draws, not by the network's estimates (spec 040,
// criterion 12): the gap is what the card lost against the agent's card on
// the same redrawn hands, if that is sure. Cards that are not surely worse
// count as equal (reading 7). The talon pick and the discards are judged the
// same way where the agent searches there (spec 047).
import type { CardAgainst, JudgedStep, Judgement, PlayView } from '../engine/types'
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

/** On the redrawn hands a loss is sure from this many standard errors on. */
const SURE = 2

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
  /** Null: no grade word (forced, not judged, or a card no draw could be made for). */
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

/** The points of a loss before the first card; none for the best grade. */
const shown = (gap: number): number | null => (gradeOf(gap) > 0 ? Math.round(gap) : null)

/** What a move surely lost on the redrawn hands. */
const sureLoss = (it: CardAgainst): number => (it.loss > SURE * it.error ? Math.max(0, it.loss) : 0)

/** One move, a card or a packet: the verdict from the redrawn hands. */
function playVerdict(play: PlayView, slot: number): Verdict {
  const it = play.cards.find((c) => c.slot === slot)
  const other = { kind: 'other', rare: false, points: null } as const
  // No draw could be made: nothing is known against the card.
  if (!it) return { ...other, gap: 0, grade: null }
  const gap = sureLoss(it)
  return { ...other, gap, grade: GRADES[gradeOf(gap)] }
}

/**
 * A discard set on the dealt hands: the sure losses of the cards that the
 * agent would keep. A card that it lays away too, only in another order,
 * costs nothing.
 */
function setVerdict(steps: readonly JudgedStep[], own: readonly number[]): Verdict {
  const lost = steps.filter((s) => !own.includes(slotCard(s.slot)))
  const gap = lost.reduce((sum, s) => sum + (s.against ? sureLoss(s.against) : 0), 0)
  return { kind: 'other', rare: false, points: shown(gap), gap, grade: GRADES[gradeOf(gap)] }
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
  if (j.ownSet && steps.some((s) => s.against)) return setVerdict(steps, j.ownSet)
  if (explanation.play) {
    const v = playVerdict(explanation.play, steps[0].slot)
    return explanation.phase === 'play' ? v : { ...v, points: shown(v.gap) }
  }
  const gap = steps.reduce((sum, s) => sum + Math.max(0, s.choiceQ - s.q), 0)
  const rare = steps.some((s) => s.slot !== s.choice && s.pi < RARE)
  const grade = GRADES[rare ? Math.max(GRADES.indexOf('mistake'), gradeOf(gap)) : gradeOf(gap)]
  const points = !rare && grade !== 'best' ? Math.round(gap) : null
  return { kind: 'other', rare, gap, grade, points }
}

/** The coach holds the action and asks. A gap equal to the threshold stops. */
export function stops(v: Verdict, strictness: Strictness): boolean {
  if (v.kind !== 'other') return false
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

/** A move that cost something. */
const isLoss = ({ verdict: v }: Graded) => v.grade !== null && v.grade !== 'best'

export function dealGrades(judgements: readonly Judgement[]): DealGrades {
  const list = judgements
    .map((j) => ({ decision: j.explanation.decision, phase: j.explanation.phase, judgement: j, verdict: verdict(j) }))
    .filter((g) => g.verdict.kind !== 'forced')
  const early = list.filter((g) => g.verdict.rare)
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
