// Messages between the page thread and the engine worker (criterion 26).
// The page thread never calls the WASM module; it sends these requests.

export type RequestBody = { kind: 'hello' }

export type Request = RequestBody & { id: number }

export interface Hello {
  engineVersion: string
}

export type Reply =
  | { id: number; ok: true; value: unknown }
  | { id: number; ok: false; error: string }
