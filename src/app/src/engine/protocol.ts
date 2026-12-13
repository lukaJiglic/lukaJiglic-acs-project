// Messages between the page thread and the engine worker (criterion 26).
// The page thread never calls the WASM module; it sends these requests.
import type { ModelRules } from '../lib/rules'
import type { Level } from '../stores/table'

export type RequestBody =
  | { kind: 'hello' }
  /**
   * A new session; the seed is a decimal string of 64 bits. `temperature` is
   * the level net's T in card play, in hundredths (spec 032 part 1b);
   * without it the strongest step, T = 0 (D219). Other levels ignore it.
   * `rules`: the text form or a preset name; without it the Default (spec
   * 036, criterion 21). The session keeps them for all its deals.
   */
  | { kind: 'start'; seed: string; level: Level; temperature?: number; rules?: string }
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

export type Request = RequestBody & { id: number }

/** The level net's default temperature in hundredths: the strongest step (D219). */
export const DEFAULT_TEMPERATURE = 0

/** The largest temperature in hundredths, T = 10, as MAX_TEMPERATURE_HUNDREDTHS in the bots crate. */
export const MAX_TEMPERATURE = 1000

export interface Hello {
  engineVersion: string
}

/** The loaded model: its name, the SHA-256 of its file and its rule lists (spec 036, reading 14). */
export interface ModelInfo {
  name: string
  sha256: string
  rules: ModelRules
}

/** Why a request failed, when the page must tell cases apart. */
export type ErrorCode = 'otherEngine' | 'replay' | 'snapshot' | 'noSession' | 'noModel' | 'otherModel' | 'other'

export type Reply =
  | { id: number; ok: true; value: unknown }
  | { id: number; ok: false; error: string; code?: ErrorCode }
