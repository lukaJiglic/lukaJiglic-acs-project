// The released weights (spec 022, criteria 16 and 17). Vite copies the file
// into the build under a name with its hash, and the service worker
// precaches it (D53, D64). Only the engine worker imports this file: the
// page never holds the bytes.
import strength from '../../../../models/tarok-c1/strength.json'

export const MODEL_NAME: string = strength.model
export const MODEL_URL: URL = new URL('../../../../models/tarok-c1/model.safetensors', import.meta.url)

/** The SHA-256 of the bytes, as 64 lower-case hex digits. */
export async function sha256(bytes: Uint8Array<ArrayBuffer>): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', bytes)
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, '0')).join('')
}
