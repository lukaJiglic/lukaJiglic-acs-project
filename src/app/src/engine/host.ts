// The engine side of the protocol, apart from the worker so the tests can
// run it in Node. It holds the one live session.
import { DEFAULT_TEMPERATURE, MAX_TEMPERATURE, type ErrorCode, type Hello, type ModelInfo, type Request } from './protocol'
import type { ModelSignals } from '../model/signals'
import type { DealReview, Explanation, Judgement, TableState } from './types'

/** What the host needs from the module (src/engine/pkg). */
export interface EngineModule {
  engineVersion(): string
  /** The review of a finished deal from its JSON record (spec 023). */
  review(record: string): string
  /** One decision of a finished deal (spec 025, criterion 7). */
  explainRecord(model: ModelHandle, record: string, decision: number, level?: string): string
  /** Every decision of a seat in a finished deal (spec 026, criterion 6). */
  judgeRecord(model: ModelHandle, record: string, seat: number): string
  Session: {
    new (seed: bigint, level: string, rules?: string): SessionHandle
    restore(snapshot: string): SessionHandle
    startWithModel(
      seed: bigint,
      level: string,
      model: ModelHandle,
      name: string,
      sha256: string,
      temperature: number,
      rules?: string,
    ): SessionHandle
    restoreWithModel(snapshot: string, model: ModelHandle, name: string, sha256: string): SessionHandle
  }
  NetModel: new (bytes: Uint8Array) => ModelHandle
}

/** A loaded network in the module. */
export interface ModelHandle {
  kind(): string
  /** The rule lists of the weight file, as JSON (spec 036, reading 14). */
  rules(): string
  free(): void
}

export interface SessionHandle {
  view(): string
  legal(): Uint16Array
  /** The user's decision (spec 025, criterion 4). */
  explain(model: ModelHandle): string
  /** The user's intended action or discard set (spec 026, criterion 4). */
  judge(model: ModelHandle, slots: Uint16Array): string
  /** Reads the deal so far, so the next `explain` is quick (criterion 21). */
  warm(model: ModelHandle): void
  setCoach(strictness: string): void
  noteStop(): void
  noteTakenBack(): void
  toAct(): number
  apply(slot: number): void
  botStep(): string
  isOver(): boolean
  result(): string | undefined
  info(): string
  nextDeal(): void
  end(): string
  snapshot(): string
  free(): void
}

export class HostError extends Error {
  constructor(message: string, public code: ErrorCode) {
    super(message)
  }
}

/** The action slots of the engine (docs/encoding.md section 5). */
const SLOTS = 160

function codeOf(message: string): ErrorCode {
  if (message.includes('needs a loaded model')) return 'noModel'
  if (message.includes('does not resume with model')) return 'otherModel'
  if (message.includes('does not replay on engine') || message.includes('was written by engine')) return 'otherEngine'
  if (message.includes('does not replay')) return 'replay'
  if (message.includes('snapshot')) return 'snapshot'
  return 'other'
}

export class EngineHost {
  private session: SessionHandle | null = null
  private model: { handle: ModelHandle; info: ModelInfo } | null = null

  constructor(private mod: EngineModule) {}

  /** Loads the weights once (spec 022, criterion 17). The bytes stay in the worker. */
  setModel(bytes: Uint8Array, name: string, sha256: string, signals: ModelSignals): ModelInfo {
    if (this.model) return { ...this.model.info }
    let handle: ModelHandle
    try {
      handle = new this.mod.NetModel(bytes)
    } catch (err) {
      throw new HostError(err instanceof Error ? err.message : String(err), 'noModel')
    }
    const rules = JSON.parse(handle.rules()) as ModelInfo['rules']
    const info: ModelInfo = { name, sha256, rules, signals }
    this.model = { handle, info }
    return { ...info }
  }

  /** A copy: the reply is cloned to the page. */
  modelInfo(): ModelInfo | null {
    return this.model ? { ...this.model.info } : null
  }

  /** Frees the session and the model in the module. The worker never needs it; tests share one module. */
  dispose(): void {
    this.session?.free()
    this.session = null
    this.model?.handle.free()
    this.model = null
  }

  private live(): SessionHandle {
    if (!this.session) throw new HostError('no session', 'noSession')
    return this.session
  }

  private net(): ModelHandle {
    if (!this.model) throw new HostError('an explanation needs a loaded model', 'noModel')
    return this.model.handle
  }

  private state(s: SessionHandle): TableState {
    const result = s.result()
    return {
      view: JSON.parse(s.view()),
      legal: Array.from(s.legal()),
      toAct: s.toAct(),
      isOver: s.isOver(),
      result: result ? JSON.parse(result) : null,
      info: JSON.parse(s.info()),
      snapshot: s.snapshot(),
    }
  }

  private replace(s: SessionHandle): void {
    this.session?.free()
    this.session = s
  }

  handle(req: Request): unknown {
    try {
      switch (req.kind) {
        case 'hello':
          return { engineVersion: this.mod.engineVersion() } satisfies Hello
        case 'start': {
          const m = this.model
          if (req.level === 'net' && !m) throw new HostError('the level net needs a loaded model', 'noModel')
          // WASM takes T as a u16: a JS number would be cut, 1.5 to 1 and 65536 to 0 (review of spec 032 part 1b).
          const temperature = req.temperature ?? DEFAULT_TEMPERATURE
          if (req.level === 'net' && !(Number.isInteger(temperature) && temperature >= 0 && temperature <= MAX_TEMPERATURE)) {
            throw new HostError(`temperature ${temperature} is not a whole number of hundredths from 0 to ${MAX_TEMPERATURE}`, 'other')
          }
          this.replace(
            m && req.level === 'net'
              ? this.mod.Session.startWithModel(
                  BigInt(req.seed),
                  req.level,
                  m.handle,
                  m.info.name,
                  m.info.sha256,
                  temperature,
                  req.rules,
                )
              : new this.mod.Session(BigInt(req.seed), req.level, req.rules),
          )
          if (req.coach) this.live().setCoach(req.coach)
          return this.state(this.live())
        }
        case 'restore': {
          const m = this.model
          this.replace(
            m
              ? this.mod.Session.restoreWithModel(req.snapshot, m.handle, m.info.name, m.info.sha256)
              : this.mod.Session.restore(req.snapshot),
          )
          return this.state(this.live())
        }
        case 'loadModel':
          // The worker fetches the bytes and calls setModel; here only the answer.
          if (!this.model) throw new HostError('the model is not loaded', 'noModel')
          return { ...this.model.info }
        case 'state':
          return this.state(this.live())
        case 'apply': {
          const s = this.live()
          for (const slot of req.slots) s.apply(slot)
          return this.state(s)
        }
        case 'botStep': {
          const s = this.live()
          const move = JSON.parse(s.botStep())
          return { ...this.state(s), botMove: move }
        }
        case 'nextDeal': {
          const s = this.live()
          s.nextDeal()
          return this.state(s)
        }
        case 'review':
          // Needs no session: earlier deals are reviewed from their records.
          return JSON.parse(this.mod.review(req.record)) as DealReview
        case 'explain': {
          const net = this.net()
          return JSON.parse(this.live().explain(net)) as Explanation
        }
        case 'judge': {
          // The module takes 16-bit slots: a larger number would be cut to another slot.
          if (req.slots.some((s) => !Number.isInteger(s) || s < 0 || s >= SLOTS)) throw new HostError(`no such action: ${req.slots}`, 'other')
          const net = this.net()
          return JSON.parse(this.live().judge(net, Uint16Array.from(req.slots))) as Judgement
        }
        case 'coachNote': {
          const s = this.live()
          if (req.what === 'stop') s.noteStop()
          else s.noteTakenBack()
          return this.state(s)
        }
        case 'judgeRecord':
          return JSON.parse(this.mod.judgeRecord(this.net(), req.record, req.seat)) as Judgement[]
        case 'warm':
          this.live().warm(this.net())
          return null
        case 'explainRecord':
          // Needs no session, as the review.
          return JSON.parse(this.mod.explainRecord(this.net(), req.record, req.decision, req.level)) as Explanation
        case 'end': {
          const s = this.live()
          s.end()
          return this.state(s)
        }
        default:
          throw new HostError(`unknown request ${(req as { kind: string }).kind}`, 'other')
      }
    } catch (err) {
      if (err instanceof HostError) throw err
      const message = err instanceof Error ? err.message : String(err)
      throw new HostError(message, codeOf(message))
    }
  }
}
