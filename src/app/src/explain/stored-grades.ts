// The grades of a deal as they are kept (spec 051, reading 5): what
// "Uganke", "Napredek" and the list in "Pregledi" need, and the model they
// are from. Another model grades the deals anew.
import type { DealGrades, Grade } from './judge'

export interface StoredGrade {
  /** The decision's index in the record. */
  decision: number
  phase: string
  /** What the user did: one slot, or a whole discard. */
  slots: number[]
  grade: Grade | null
  rare: boolean
  gap: number
}

/** Goes up when `judge.ts` or the engine's estimates change under the same model. */
export const GRADES_VERSION = 1

export interface StoredGrades {
  version: number
  /** The SHA-256 of the model's file. */
  model: string
  /** In the order of play, forced decisions left out. */
  list: StoredGrade[]
}

export function toStored(model: string, grades: DealGrades): StoredGrades {
  return {
    version: GRADES_VERSION,
    model,
    list: grades.list.map((g) => ({
      decision: g.decision,
      phase: g.phase,
      slots: g.judgement.steps.map((s) => s.slot),
      grade: g.verdict.grade,
      rare: g.verdict.rare,
      gap: g.verdict.gap,
    })),
  }
}

/** Whether the grades are of this app and this model. Without a model the last ones stand. */
export const isCurrent = (g: StoredGrades, model: string | null): boolean => g.version === GRADES_VERSION && (model === null || g.model === model)

export const countOf = (list: readonly StoredGrade[], grade: Grade): number => list.filter((g) => g.grade === grade).length
