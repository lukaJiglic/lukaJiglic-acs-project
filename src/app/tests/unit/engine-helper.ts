// The real engine in-process for the tests: the WASM module under Node,
// the host of the worker, and a worker stand-in that calls the host.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as mod from '../../src/engine/pkg/tarok_wasm.js'
import { EngineClient, type WorkerLike } from '../../src/engine/client'
import { EngineHost, HostError } from '../../src/engine/host'
import type { Reply, Request } from '../../src/engine/protocol'

let loaded = false

export function loadModule(): typeof mod {
  if (!loaded) {
    mod.initSync({ module: readFileSync(join(__dirname, '..', '..', 'src', 'engine', 'pkg', 'tarok_wasm_bg.wasm')) })
    loaded = true
  }
  return mod
}

/** A worker stand-in: the host answers on the next microtask, as by message. */
export class InProcessWorker implements WorkerLike {
  onmessage: ((e: MessageEvent<Reply>) => void) | null = null
  onerror: ((e: ErrorEvent) => void) | null = null
  sent: Request[] = []
  readonly host = new EngineHost(loadModule())
  postMessage(req: Request): void {
    this.sent.push(req)
    let reply: Reply
    try {
      reply = { id: req.id, ok: true, value: structuredClone(this.host.handle(req)) }
    } catch (err) {
      reply = { id: req.id, ok: false, error: (err as Error).message, code: err instanceof HostError ? err.code : 'other' }
    }
    queueMicrotask(() => this.onmessage?.({ data: reply } as MessageEvent<Reply>))
  }
}

export function inProcessClient(): { client: EngineClient; worker: InProcessWorker } {
  const worker = new InProcessWorker()
  return { client: new EngineClient(worker), worker }
}

const MASK = (1n << 64n) - 1n
const GAMMA = 0x9e3779b97f4a7c15n

function mix(z: bigint): bigint {
  z = (z + GAMMA) & MASK
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK
  return z ^ (z >> 31n)
}

/** The crate's `parity::Picker` (SplitMix64). */
export class Picker {
  constructor(private state: bigint) {}
  index(n: number): number {
    const out = mix(this.state)
    this.state = (this.state + GAMMA) & MASK
    return Number(out % BigInt(n))
  }
}
