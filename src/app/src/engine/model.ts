// The released weights (spec 022, criteria 16 and 17). Vite copies the file
// into the build under a name with its hash, and the service worker
// precaches it (D53, D64). Only the engine worker imports this file: the
// page never holds the bytes. src/model/shipped.ts says which model it is.
import { SHIPPED_BELIEF, SHIPPED_NAME, SHIPPED_SIGNALS, SHIPPED_WEIGHTS } from '../model/shipped'

export const MODEL_NAME = SHIPPED_NAME
export const MODEL_URL = SHIPPED_WEIGHTS
export const MODEL_BELIEF = SHIPPED_BELIEF
export const MODEL_SIGNALS = SHIPPED_SIGNALS

/** The SHA-256 of the bytes, as 64 lower-case hex digits. */
export async function sha256(bytes: Uint8Array<ArrayBuffer>): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', bytes)
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, '0')).join('')
}
