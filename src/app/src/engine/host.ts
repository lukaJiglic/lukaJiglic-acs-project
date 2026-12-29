// The engine side of the protocol, apart from the worker so the tests can
// run it in Node. It holds the one live session.
import { DEFAULT_TEMPERATURE, MAX_TEMPERATURE, type DailyDeal, type ErrorCode, type Hello, type ModelInfo, type Request } from './protocol'
import type { ModelSignals } from '../model/signals'
import type { AdviserAnswer, AdviserRefusal, AdviserState, AgentDealState, CalculatorAnswer, DealReview, Explanation, Judgement, LessonAnswer, LessonState, SingleDeal, TableState, Why } from './types'

/** What the host needs from the module (src/engine/pkg). */
export interface EngineModule {
  engineVersion(): string
  /** The review of a finished deal from its JSON record (spec 023). */
  review(record: string): string
  /** One decision of a finished deal (spec 025, criterion 7). */
  explainRecord(model: ModelHandle, record: string, decision: number, level?: string): string
  /** Every decision of a seat in a finished deal (spec 026, criterion 6). */
  judgeRecord(model: ModelHandle, record: string, seat: number): string
  /** Attribution and counterfactual of one decision of a finished deal (spec 027). */
  whyRecord(model: ModelHandle, record: string, decision: number, choice: number, wanted?: number): string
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
    /** A single deal (spec 050), as JSON. */
    single(deal: string): SessionHandle
    singleWithModel(deal: string, model: ModelHandle, name: string, sha256: string): SessionHandle
  }
  AgentDeal: {
    start(deal: string, model: ModelHandle, name: string, sha256: string): AgentDealHandle
  }
  /** What each player writes for a `CalculatorSheet` (spec 052), both as JSON. */
  calculateDeal(sheet: string): string
  /** The deal of a date YYYYMMDD, as JSON. */
  dailyDeal(date: number): string
  /** `belief`: the weights of the belief network beside it (spec 054). */
  NetModel: new (bytes: Uint8Array, belief?: Uint8Array) => ModelHandle
  Adviser: {
    new (dealer: number, radelci: Uint8Array, rules?: string): AdviserHandle
    restore(snapshot: string): AdviserHandle
  }
  LessonDeal: {
    new (record: string): LessonHandle
    /** A hand of the bidding practice (spec 051). */
    bidding(seed: bigint, n: number, model: ModelHandle, name: string, sha256: string): LessonHandle
  }
  RecordJudge: {
    start(model: ModelHandle, record: string): RecordJudgeHandle
  }
}

/** A deal of a lesson, played again from its record (spec 028). */
export interface LessonHandle {
  state(): string
  /** Makes the next stored move. */
  step(): void
  judge(model: ModelHandle, slots: Uint16Array): string
  why(model: ModelHandle, choice: number, wanted?: number): string
  free(): void
}

/** The user's decisions of a finished deal, judged one after another (spec 051). */
export interface RecordJudgeHandle {
  /** The next `Judgement` as JSON; undefined after the last. */
  step(): string | undefined
  free(): void
}

/** The agent in the user's seat of a single deal (spec 050). */
export interface AgentDealHandle {
  /** The next move; true once the deal is over. */
  step(): boolean
  entries(): Int32Array | undefined
  free(): void
}

/** An evening at a real table (spec 029). */
export interface AdviserHandle {
  view(): string
  setHand(cards: Uint8Array): void
  /** Nothing when the entry was taken, else the refusal as JSON. */
  enter(entry: string): string | undefined
  undo(): boolean
  judge(model: ModelHandle, slots: Uint16Array): string
  why(model: ModelHandle, choice: number, wanted?: number): string
  warm(model: ModelHandle): void
  nextDeal(): void
  dropDeal(): void
  record(deal: number): string | undefined
  end(): string
  snapshot(): string
  free(): void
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
  why(model: ModelHandle, choice: number, wanted?: number): string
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

const CARDS = 54

// The module takes 16-bit slots and 8-bit cards: a larger number would be cut to another one.
function slotsOf(slots: number[]): Uint16Array {
  if (slots.some((s) => !Number.isInteger(s) || s < 0 || s >= SLOTS)) throw new HostError(`no such action: ${slots}`, 'other')
  return Uint16Array.from(slots)
}

/** One slot, checked as `slotsOf` checks a list. */
const slotOf = (slot: number): number => slotsOf([slot])[0]
const maybeSlot = (slot: number | undefined): number | undefined => (slot === undefined ? undefined : slotOf(slot))

function bytes(values: number[], max: number, what: string): Uint8Array {
  if (values.some((v) => !Number.isInteger(v) || v < 0 || v > max)) throw new HostError(`no such ${what}: ${values}`, 'other')
  return Uint8Array.from(values)
}

function codeOf(message: string): ErrorCode {
  if (message.includes('needs a loaded model')) return 'noModel'
  if (message.includes('does not resume with model')) return 'otherModel'
  if (message.includes('does not replay on engine') || message.includes('was written by engine')) return 'otherEngine'
  if (message.includes('does not replay')) return 'replay'
  if (message.includes('snapshot') || message.includes('the stored session cannot be read')) return 'snapshot'
  return 'other'
}

export class EngineHost {
  /** The live table: the session, or a single deal over it (spec 050). */
  private session: SessionHandle | null = null
  /** While a single deal is open: the session that waits, if there is one. */
  private waiting: { session: SessionHandle | null } | null = null
  private agentDeal: AgentDealHandle | null = null
  private adviser: AdviserHandle | null = null
  private lesson: LessonHandle | null = null
  private grading: RecordJudgeHandle | null = null
  private model: { handle: ModelHandle; info: ModelInfo } | null = null

  constructor(private mod: EngineModule) {}

  /** Loads the weights once (spec 022, criterion 17). The bytes stay in the worker. */
  setModel(bytes: Uint8Array, name: string, sha256: string, signals: ModelSignals, belief?: Uint8Array): ModelInfo {
    if (this.model) return { ...this.model.info }
    let handle: ModelHandle
    try {
      handle = new this.mod.NetModel(bytes, belief)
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
    this.waiting?.session?.free()
    this.waiting = null
    this.agentDeal?.free()
    this.agentDeal = null
    this.adviser?.free()
    this.adviser = null
    this.lesson?.free()
    this.lesson = null
    this.endGrading()
    this.model?.handle.free()
    this.model = null
  }

  private live(): SessionHandle {
    if (!this.session) throw new HostError('no session', 'noSession')
    return this.session
  }

  private evening(): AdviserHandle {
    if (!this.adviser) throw new HostError('no adviser session', 'noSession')
    return this.adviser
  }

  private seatUp(a: AdviserHandle): AdviserState {
    this.adviser?.free()
    this.adviser = a
    return this.adviserState(a)
  }

  private adviserState(a: AdviserHandle): AdviserState {
    return { ...JSON.parse(a.view()), snapshot: a.snapshot() }
  }

  private endGrading(): void {
    this.grading?.free()
    this.grading = null
  }

  /** Another deal in the lesson's place. */
  private layLesson(l: LessonHandle): LessonState {
    this.lesson?.free()
    this.lesson = l
    return this.lessonState(l)
  }

  private openLesson(): LessonHandle {
    if (!this.lesson) throw new HostError('no lesson is open', 'noSession')
    return this.lesson
  }

  /** Makes the stored moves of the open deal up to the decision `to`. */
  private stepLesson(to: number): LessonState {
    const l = this.openLesson()
    let st = this.lessonState(l)
    while (st.decision < to) {
      l.step()
      st = this.lessonState(l)
    }
    return st
  }

  private lessonState(l: LessonHandle): LessonState {
    return JSON.parse(l.state()) as LessonState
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

  /** A new session. It ends a single deal and the session that waits. */
  private replace(s: SessionHandle): void {
    this.session?.free()
    this.waiting?.session?.free()
    this.waiting = null
    this.session = s
  }

  /** A stored table must be of the kind it was asked for as (spec 050). */
  private kind(s: SessionHandle, single: boolean): SessionHandle {
    if (!!(JSON.parse(s.info()) as { single?: boolean }).single === single) return s
    s.free()
    throw new HostError(single ? 'not a single deal' : 'not a session', 'other')
  }

  /** Puts a single deal on the table; the session waits beside it. */
  private lay(s: SessionHandle): TableState {
    if (this.waiting) this.session?.free()
    else this.waiting = { session: this.session }
    this.session = s
    return this.state(s)
  }

  private agentState(a: AgentDealHandle): AgentDealState {
    const entries = a.entries()
    return { over: !!entries, entries: entries ? (Array.from(entries) as AgentDealState['entries']) : null }
  }

  private singleJson(deal: SingleDeal): string {
    const t = deal.temperature ?? DEFAULT_TEMPERATURE
    if (t > MAX_TEMPERATURE) throw new HostError(`temperature ${t} is above ${MAX_TEMPERATURE}`, 'other')
    return JSON.stringify(deal)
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
          const restored = m
            ? this.mod.Session.restoreWithModel(req.snapshot, m.handle, m.info.name, m.info.sha256)
            : this.mod.Session.restore(req.snapshot)
          this.replace(this.kind(restored, false))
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
          const slots = slotsOf(req.slots)
          const net = this.net()
          return JSON.parse(this.live().judge(net, slots)) as Judgement
        }
        case 'coachNote': {
          const s = this.live()
          if (req.what === 'stop') s.noteStop()
          else s.noteTakenBack()
          return this.state(s)
        }
        case 'why': {
          const [choice, wanted] = [slotOf(req.choice), maybeSlot(req.wanted)]
          const net = this.net()
          return JSON.parse(this.live().why(net, choice, wanted)) as Why
        }
        case 'whyRecord':
          // Needs no session, as the review.
          return JSON.parse(this.mod.whyRecord(this.net(), req.record, req.decision, slotOf(req.choice), maybeSlot(req.wanted))) as Why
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
        case 'single': {
          const m = this.model
          const deal = this.singleJson(req.deal)
          return this.lay(m ? this.mod.Session.singleWithModel(deal, m.handle, m.info.name, m.info.sha256) : this.mod.Session.single(deal))
        }
        case 'singleRestore': {
          const m = this.model
          const s = m
            ? this.mod.Session.restoreWithModel(req.snapshot, m.handle, m.info.name, m.info.sha256)
            : this.mod.Session.restore(req.snapshot)
          return this.lay(this.kind(s, true))
        }
        case 'singleClose': {
          if (this.waiting) {
            this.session?.free()
            this.session = this.waiting.session
            this.waiting = null
          }
          return this.session ? this.state(this.session) : null
        }
        case 'calculate':
          // Needs neither a session nor the model.
          return JSON.parse(this.mod.calculateDeal(JSON.stringify(req.sheet))) as CalculatorAnswer
        case 'dailyDeal':
          return JSON.parse(this.mod.dailyDeal(req.date)) as DailyDeal
        case 'agentDeal': {
          const net = this.net()
          const { name, sha256 } = this.model!.info
          const next = this.mod.AgentDeal.start(this.singleJson(req.deal), net, name, sha256)
          this.agentDeal?.free()
          this.agentDeal = next
          return this.agentState(next)
        }
        case 'agentDealStep': {
          const a = this.agentDeal
          if (!a) throw new HostError('no deal of the agent', 'noSession')
          a.step()
          const st = this.agentState(a)
          if (st.over) {
            a.free()
            this.agentDeal = null
          }
          return st
        }
        case 'adviserStart':
          return this.seatUp(new this.mod.Adviser(req.dealer, bytes(req.radelci, 255, 'radelci'), req.rules))
        case 'adviserRestore':
          return this.seatUp(this.mod.Adviser.restore(req.snapshot))
        case 'adviserHand': {
          const a = this.evening()
          a.setHand(bytes(req.cards, CARDS - 1, 'card'))
          return this.adviserState(a)
        }
        case 'adviserEnter': {
          const a = this.evening()
          let taken = 0
          let refusal: AdviserRefusal | null = null
          const back = () => {
            for (; taken > 0; taken--) a.undo()
          }
          try {
            for (const entry of req.entries) {
              const why = a.enter(JSON.stringify(entry))
              if (why !== undefined) {
                refusal = JSON.parse(why) as AdviserRefusal
                break
              }
              taken++
            }
          } catch (err) {
            back()
            throw err
          }
          if (refusal && !req.keep) back()
          return { state: this.adviserState(a), taken, refusal } satisfies AdviserAnswer
        }
        case 'adviserUndo': {
          const a = this.evening()
          for (let i = 0; i < req.steps; i++) if (!a.undo()) break
          return this.adviserState(a)
        }
        case 'adviserJudge': {
          const slots = slotsOf(req.slots)
          const net = this.net()
          return JSON.parse(this.evening().judge(net, slots)) as Judgement
        }
        case 'adviserWhy': {
          const [choice, wanted] = [slotOf(req.choice), maybeSlot(req.wanted)]
          const net = this.net()
          return JSON.parse(this.evening().why(net, choice, wanted)) as Why
        }
        case 'adviserWarm':
          this.evening().warm(this.net())
          return null
        case 'adviserNext': {
          const a = this.evening()
          a.nextDeal()
          return this.adviserState(a)
        }
        case 'adviserDrop': {
          const a = this.evening()
          a.dropDeal()
          return this.adviserState(a)
        }
        case 'adviserEnd': {
          const a = this.evening()
          a.end()
          return this.adviserState(a)
        }
        case 'adviserRecord':
          return this.evening().record(req.deal) ?? null
        case 'lessonOpen':
          this.layLesson(new this.mod.LessonDeal(req.record))
          return this.stepLesson(req.to ?? 0)
        case 'bidHand': {
          const net = this.net()
          const { name, sha256 } = this.model!.info
          return this.layLesson(this.mod.LessonDeal.bidding(BigInt(req.seed), req.n, net, name, sha256))
        }
        case 'lessonWhy': {
          const [choice, wanted] = [slotOf(req.choice), maybeSlot(req.wanted)]
          const net = this.net()
          return JSON.parse(this.openLesson().why(net, choice, wanted)) as Why
        }
        case 'lessonStep':
          return this.stepLesson(req.to)
        case 'lessonJudge': {
          const slots = slotsOf(req.slots)
          const net = this.net()
          return JSON.parse(this.openLesson().judge(net, slots)) as LessonAnswer
        }
        case 'lessonClose':
          this.lesson?.free()
          this.lesson = null
          return null
        case 'gradeOpen': {
          const next = this.mod.RecordJudge.start(this.net(), req.record)
          this.endGrading()
          this.grading = next
          return null
        }
        case 'gradeStep': {
          if (!this.grading) throw new HostError('no deal is being graded', 'noSession')
          let judged: string | undefined
          try {
            judged = this.grading.step()
          } finally {
            // After the last one, and after an error, nothing more can be asked.
            if (judged === undefined) this.endGrading()
          }
          return judged === undefined ? null : (JSON.parse(judged) as Judgement)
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
