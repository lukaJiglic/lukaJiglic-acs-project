// Messages between the page thread and the engine worker (criterion 26).
// The page thread never calls the WASM module; it sends these requests.
import type { Level } from '../stores/table'

export type RequestBody =
  | { kind: 'hello' }
  /** A new session; the seed is a decimal string of 64 bits. */
  | { kind: 'start'; seed: string; level: Level }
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

export interface Hello {
  engineVersion: string
}

/** The loaded model: its name and the SHA-256 of its file. */
export interface ModelInfo {
  name: string
  sha256: string
}

/** Why a request failed, when the page must tell cases apart. */
export type ErrorCode = 'otherEngine' | 'replay' | 'snapshot' | 'noSession' | 'noModel' | 'otherModel' | 'other'

export type Reply =
  | { id: number; ok: true; value: unknown }
  | { id: number; ok: false; error: string; code?: ErrorCode }
