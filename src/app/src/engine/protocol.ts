// Messages between the page thread and the engine worker (criterion 26).
// The page thread never calls the WASM module; it sends these requests.
import type { CalculatorSheet, AdviserEntry, SingleDeal } from './types'
import type { Strictness } from '../explain/judge'
import type { ModelRules } from '../lib/rules'
import type { ModelSignals } from '../model/signals'
import type { Level } from '../stores/table'

export type RequestBody =
  | { kind: 'hello' }
  /**
   * A new session; the seed is a decimal string of 64 bits. `temperature` is
   * the level net's T in card play, in hundredths (spec 032 part 1b);
   * without it the strongest step, T = 0 (D219). Other levels ignore it.
   * `rules`: the text form or a preset name; without it the Default (spec
   * 036, criterion 21). The session keeps them for all its deals.
   * `coach`: a coached session with this strictness (spec 026).
   */
  | { kind: 'start'; seed: string; level: Level; temperature?: number; rules?: string; coach?: Strictness }
  | { kind: 'restore'; snapshot: string }
  | { kind: 'state' }
  | { kind: 'apply'; slots: number[] }
  | { kind: 'botStep' }
  | { kind: 'nextDeal' }
  | { kind: 'end' }
  /** The worker fetches the released weights itself (spec 022, criterion 17). */
  | { kind: 'loadModel' }
  /** The review of a finished deal from its record (spec 023). */
  | { kind: 'review'; record: string }
  /**
   * What the network says about the user's decision, as an `Explanation`
   * (spec 025). Refused when the user is not to act; `noModel` without a
   * model. The level of the session does not matter.
   */
  | { kind: 'explain' }
  /**
   * What the network says about the user's intended action, or a whole
   * discard set, as a `Judgement` (spec 026). Nothing is made and no hint is
   * counted. Refused like `explain`, and for an illegal action or set.
   */
  | { kind: 'judge'; slots: number[] }
  /**
   * What the choice depends on, and the counterfactual for `wanted` (spec
   * 027): a `Why`. `choice` is the agent's slot as `explain` or `judge` gave
   * it. Refused like `explain`. No hint is counted.
   */
  | { kind: 'why'; choice: number; wanted?: number }
  /** The same for decision `decision` of a finished deal. */
  | { kind: 'whyRecord'; record: string; decision: number; choice: number; wanted?: number }
  /** The same at the learner's decision at a real table (spec 029). */
  | { kind: 'adviserWhy'; choice: number; wanted?: number }
  /** The same for every decision of `seat` in a finished deal: a list of `Judgement`. */
  | { kind: 'judgeRecord'; record: string; seat: number }
  /** The coach stopped the user here, or the user took the move back (spec 026, criterion 18). */
  | { kind: 'coachNote'; what: 'stop' | 'takenBack' }
  /** Prepares the next `explain` at the user's decision. Counts no hint; answers null. */
  | { kind: 'warm' }
  /**
   * The same for decision `decision` of a finished deal, for the seat that
   * took it. `level` is the bots' level of the deal's session: the record
   * does not hold it, and without it a bot's `level` is null.
   */
  | { kind: 'explainRecord'; record: string; decision: number; level?: Level }
  /**
   * The adviser (spec 029): an evening at a real table, beside the session.
   * Each answers with an `AdviserState`, if nothing else is said.
   */
  | { kind: 'adviserStart'; dealer: number; radelci: number[]; rules?: string }
  | { kind: 'adviserRestore'; snapshot: string }
  /** The learner's twelve cards. */
  | { kind: 'adviserHand'; cards: number[] }
  /**
   * Entries, one after another: an `AdviserAnswer`. A refusal ends the list.
   * Then nothing of the list counts, unless `keep`: the ones before it stay.
   */
  | { kind: 'adviserEnter'; entries: AdviserEntry[]; keep?: boolean }
  /** Takes back the last `steps` entries; one more than there are goes back to the hand. */
  | { kind: 'adviserUndo'; steps: number }
  /** The learner's intended move, as `judge`: a `Judgement`. Nothing is entered. */
  | { kind: 'adviserJudge'; slots: number[] }
  /** As `warm`; answers null. */
  | { kind: 'adviserWarm' }
  | { kind: 'adviserNext' }
  /** Ends the open deal without a score (D315). */
  | { kind: 'adviserDrop' }
  | { kind: 'adviserEnd' }
  /** The record of a finished deal, or null. */
  | { kind: 'adviserRecord'; deal: number }
  // "Lekcije" (spec 028). The lesson's deal lives beside the session and the
  // adviser and never touches them (reading 7). Each answers a `LessonState`.
  /** Opens a deal of a lesson: before its first move, or at the decision `to`. */
  | { kind: 'lessonOpen'; record: string; to?: number }
  /** Makes the stored moves up to the decision `to`. */
  | { kind: 'lessonStep'; to: number }
  /** The learner's answer, as `judge`: a `LessonAnswer`. The deal does not move. */
  | { kind: 'lessonJudge'; slots: number[] }
  /** As `why`, at the learner's decision of the deal. */
  | { kind: 'lessonWhy'; choice: number; wanted?: number }
  /**
   * Hand `n` of a round of bidding practice (spec 051), in the lesson's
   * place: the agents before the learner have bid. Needs the model.
   */
  | { kind: 'bidHand'; seed: string; n: number }
  /** Forgets the deal; answers null. */
  | { kind: 'lessonClose' }
  // The grades of a stored deal, one decision at a time, so other requests
  // are answered in between (spec 051, criterion 12).
  /** Begins with a record, instead of the one before; answers null. */
  | { kind: 'gradeOpen'; record: string }
  /** The next `Judgement` of the user's decisions, or null after the last. */
  | { kind: 'gradeStep' }
  // Single deals (spec 050). While one is open the requests of the table
  // (`state`, `apply`, `botStep`, …) mean it; the session waits beside it.
  /** Opens a single deal: a `TableState`. If it is refused, nothing changes. */
  | { kind: 'single'; deal: SingleDeal }
  /** Opens a stored single deal. */
  | { kind: 'singleRestore'; snapshot: string }
  /** Leaves the single deal: the `TableState` of the session that waited, or null. */
  | { kind: 'singleClose' }
  /** What each player writes for a deal at a real table (spec 052): a `CalculatorAnswer`. */
  | { kind: 'calculate'; sheet: CalculatorSheet }
  /** The deal of a date YYYYMMDD: a `DailyDeal`. */
  | { kind: 'dailyDeal'; date: number }
  /** The agent in the user's seat of `deal`, before its first move: an `AgentDealState`. */
  | { kind: 'agentDeal'; deal: SingleDeal }
  /** One more move of that deal. */
  | { kind: 'agentDealStep' }

export type Request = RequestBody & { id: number }

/** The level net's default temperature in hundredths: the strongest step (D219). */
export const DEFAULT_TEMPERATURE = 0

/** The largest temperature in hundredths, T = 10, as MAX_TEMPERATURE_HUNDREDTHS in the bots crate. */
export const MAX_TEMPERATURE = 1000

export interface DailyDeal {
  cards: string
  dealer: number
}

export interface Hello {
  engineVersion: string
}

/** The loaded model: its name, the SHA-256 of its file (`model+belief` with a second one, spec 054), its rule lists (spec 036, reading 14) and its measured signals (spec 025). */
export interface ModelInfo {
  name: string
  sha256: string
  rules: ModelRules
  signals: ModelSignals
}

/** Why a request failed, when the page must tell cases apart. */
export type ErrorCode = 'otherEngine' | 'replay' | 'snapshot' | 'noSession' | 'noModel' | 'otherModel' | 'other'

export type Reply =
  | { id: number; ok: true; value: unknown }
  | { id: number; ok: false; error: string; code?: ErrorCode }
