// The real engine in-process for the tests: the WASM module under Node,
// the host of the worker, and a worker stand-in that calls the host.
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as mod from '../../src/engine/pkg/tarok_wasm.js'
import { EngineClient, type WorkerLike } from '../../src/engine/client'
import { EngineHost, HostError } from '../../src/engine/host'
import type { Reply, Request } from '../../src/engine/protocol'
import { SHIPPED_SIGNALS } from '../../src/model/shipped'

let loaded = false

/** The release's weights (spec 022), read once from models/tarok-c6. */
export const MODEL_PATH = join(__dirname, '..', '..', '..', '..', 'models', 'tarok-c6', 'model.safetensors')
let modelBytes: Uint8Array | null = null
export function modelFile(): { bytes: Uint8Array; sha256: string } {
  modelBytes ??= new Uint8Array(readFileSync(MODEL_PATH))
  return { bytes: modelBytes, sha256: createHash('sha256').update(modelBytes).digest('hex') }
}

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
  /** "loadModel" fails, as a failed fetch in the real worker. */
  modelFails = false
  /** The name and hash given to the model (another hash plays another model). */
  modelName = 'tarok-c6'
  modelSha: string | null = null
  /** Answers as a real message comes: after whatever the page still has to do. */
  later = false
  postMessage(message: Request): void {
    // As the browser does: a reactive object or a function throws here.
    const req = structuredClone(message)
    this.sent.push(req)
    let reply: Reply
    try {
      reply = { id: req.id, ok: true, value: structuredClone(this.handle(req)) }
    } catch (err) {
      reply = { id: req.id, ok: false, error: (err as Error).message, code: err instanceof HostError ? err.code : 'other' }
    }
    const answer = () => this.onmessage?.({ data: reply } as MessageEvent<Reply>)
    if (this.later) setTimeout(answer, 0)
    else queueMicrotask(answer)
  }
  private handle(req: Request): unknown {
    if (req.kind !== 'loadModel') return this.host.handle(req)
    // The worker's loadModel, with the file from disk.
    if (this.modelFails) throw new HostError('the model did not load: HTTP 404', 'noModel')
    const info = this.host.modelInfo()
    if (info) return info
    const { bytes, sha256 } = modelFile()
    return this.host.setModel(bytes, this.modelName, this.modelSha ?? sha256, SHIPPED_SIGNALS)
  }
}

const workers: InProcessWorker[] = []

export function inProcessClient(): { client: EngineClient; worker: InProcessWorker } {
  const worker = new InProcessWorker()
  workers.push(worker)
  return { client: new EngineClient(worker), worker }
}

/**
 * Frees what the test workers hold in the shared module. Every test page
 * loads its own network (15 MB in f32); without this, a file of many such
 * tests runs the module out of memory. The real worker loads one per page.
 */
export function disposeWorkers(): void {
  for (const w of workers.splice(0)) w.host.dispose()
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

/** The crate's `parity::Digest`: FNV-1a over 16-bit values. */
export function digest(vs: number[]): string {
  let h = 0xcbf29ce484222325n
  for (const v of vs) {
    for (const byte of [v & 0xff, (v >> 8) & 0xff]) {
      h ^= BigInt(byte)
      h = (h * 0x100000001b3n) & MASK
    }
  }
  return h.toString(16).padStart(16, '0')
}
