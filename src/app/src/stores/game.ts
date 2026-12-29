// The game and session store (criterion 27). It talks to the engine worker
// by messages only (criterion 26), paces the bots (criterion 47), saves the
// session after every action (criterion 52) and resumes it (criterion 49).
import { defineStore } from 'pinia'
import { markRaw } from 'vue'
import type { EngineClient } from '../engine/client'
import { EngineError } from '../engine/client'
import { DEFAULT_TEMPERATURE, type ErrorCode, type Hello, type ModelInfo } from '../engine/protocol'
import type { DealReview, Explanation, Judgement, SingleDeal, TableState, TrickView, Why } from '../engine/types'
import { DEFAULT_STRICTNESS, stops, verdict, type Strictness, type Verdict } from '../explain/judge'
import { triggered, type RuleCardId } from '../game/rule-cards'
import type { Key } from '../i18n'
import type { ModelRules } from '../lib/rules'
import { useSettings } from '../lib/settings'
import { SPEEDS } from '../lib/speed'
import { idbSingles, idbStore, type SessionStore, type SingleStore, type StoredSession, type StoredSingle } from '../lib/storage'
import type { ModelSignals } from '../model/signals'
import type { Level } from './table'

export interface ResumeInfo {
  /** Coached: "Vodena igra" (spec 026). */
  mode: 'play' | 'coached'
  /** The deal's number in the session, from 1. */
  deal: number
  /** The user's running total. */
  score: number
  /** The session's rules in the text form; empty for the Default (spec 036, criterion 23). */
  rules: string
}

/** The rules of a stored snapshot: its text form, empty for the Default (versions 1 to 3 hold none). */
function snapshotRules(snapshot: string): string {
  try {
    const rules = (JSON.parse(snapshot) as { rules?: unknown }).rules
    return typeof rules === 'string' ? rules : ''
  } catch {
    return ''
  }
}

/** Is a stored snapshot that of a coached session (spec 026, criterion 18)? */
function coachedSnapshot(snapshot: string): boolean {
  try {
    return !!(JSON.parse(snapshot) as { coach?: unknown }).coach
  } catch {
    return false
  }
}

/** A finished trick held on the table before it goes to its winner. */
export interface Pause {
  /** Tells pauses apart: the state holds a proxy, not the object made here. */
  id: number
  trick: TrickView
  /** Wait for a tap (speed "počasi"). */
  tap: boolean
}

/** "Namig" at the user's decision (spec 025, reading 6): one per decision, gone once the user acts. */
export interface Hint {
  status: 'loading' | 'ready' | 'failed'
  explanation: Explanation | null
  /** The panel is open. Closed, the agent's move stays marked. */
  open: boolean
}

/** An action the coach holds back until the user decides (spec 026, criteria 11 to 14). */
export interface Held {
  slots: number[]
  judgement: Judgement
  verdict: Verdict
  /** "Zakaj?": the panel is open at this decision. */
  why: boolean
}

/**
 * The single deal on the table (spec 050): one from a link, the one of a
 * day, or a what-if deal, which is stored nowhere (reading 4).
 */
export type Single =
  | StoredSingle
  | {
      kind: 'whatIf'
      key: 'whatIf'
      /** "Še enkrat" deals this again (criterion 11). */
      again: SingleDeal
      /** The user's entry when the deal was played. */
      before: number
    }

// Things outside the reactive state: the stores of sessions and of single
// deals, the clock and the driver's generation. Tests replace the first three.
let sessions: SessionStore = idbStore()
let singles: SingleStore = idbSingles()
let sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms))
let generation = 0
let pauseCount = 0
let pauseWaiters: (() => void)[] = []
let modelWaiters: (() => void)[] = []
/** The session's page state while a single deal lies over it. */
let parked: { live: TableState | null; level: Level; sessionId: string; coachOff: boolean; moveTimes: number[] } | null = null
/** The stored id of the single deal on the table. */
let singleId = ''
/** Counts what is put on the table, so a late answer knows that its table is gone. */
let laid = 0
let turn: Promise<unknown> = Promise.resolve()
/**
 * What puts another session or deal on the table runs one after another:
 * two at once would leave the page and the worker with different tables.
 */
function inTurn<T>(run: () => Promise<T>): Promise<T> {
  const next = turn.then(run)
  turn = next.catch(() => {})
  return next
}

/** What the review of a deal gives (spec 023): the review, none kept, not for this engine, or an error. */
export type ReviewOutcome = { kind: 'review'; review: DealReview } | { kind: 'none' } | { kind: 'unavailable' } | { kind: 'failed' }

/** The agent's move times kept for Settings (criterion 32): the last 500. */
const MOVE_TIMES = 500

/** The record of a booked deal in a snapshot's rows, if it is there. */
function recordIn(snapshot: string, deal: number): string | undefined {
  try {
    const rows = (JSON.parse(snapshot) as { rows?: { deal: number; record?: string }[] }).rows ?? []
    return rows.find((r) => r.deal === deal)?.record || undefined
  } catch {
    return undefined
  }
}

/** The level of a stored snapshot, or null if it cannot be read. */
function levelOf(snapshot: string): string | null {
  try {
    return (JSON.parse(snapshot) as { level?: string }).level ?? null
  } catch {
    return null
  }
}

export function setSessionStore(s: SessionStore): void {
  sessions = s
}

export function setSingleStore(s: SingleStore): void {
  singles = s
}

/** The single deals that can be gone on with, by key. Without IndexedDB there are none. */
export async function storedSingles(): Promise<StoredSession[]> {
  return Promise.resolve()
    .then(() => singles.all())
    .catch(() => [])
}

/** Keeps the sessions of "Uvozi zapise" (spec 050, criterion 15). */
export async function keepSessions(list: readonly StoredSession[]): Promise<void> {
  for (const s of list) await sessions.keep(s)
}

/**
 * The sessions kept and the unfinished one, for "Izvozi zapise iger" (spec
 * 033, criterion 10). Without IndexedDB there are none.
 */
export async function keptRecords(): Promise<{ kept: StoredSession[]; current: StoredSession | undefined }> {
  // Through a promise, so a store that throws at once is caught too.
  const kept = await Promise.resolve()
    .then(() => sessions.kept())
    .catch(() => [] as StoredSession[])
  const current = await Promise.resolve()
    .then(() => sessions.loadCurrent())
    .catch(() => undefined)
  return { kept, current }
}

export function setSleep(f: (ms: number) => Promise<void>): void {
  sleep = f
}

/** The browser-test builds (VITE_TEST_SEEDS=1) read one known seed from this key, once. */
export const TEST_SEED_KEY = 'tarok.testSeed'

function testSeed(): string | null {
  if (import.meta.env.VITE_TEST_SEEDS !== '1') return null
  try {
    const seed = localStorage.getItem(TEST_SEED_KEY)
    localStorage.removeItem(TEST_SEED_KEY)
    return seed !== null && /^\d{1,19}$/.test(seed) ? seed : null
  } catch {
    return null
  }
}

/** A fresh 64-bit session seed from crypto.getRandomValues (criterion 33). */
export function randomSeed(): string {
  return testSeed() ?? crypto.getRandomValues(new BigUint64Array(1))[0].toString()
}

export const useGameStore = defineStore('game', {
  state: () => ({
    engineVersion: '',
    client: null as EngineClient | null,
    /** The stored unfinished session, for the "Nadaljuj" card. */
    resumable: null as ResumeInfo | null,
    /** The live session at the table. */
    live: null as TableState | null,
    /** The live table is this single deal; the session waits beside it (spec 050). */
    single: null as Single | null,
    level: 'rules' as Level,
    /** The stored id of the live session, where its seed is not enough (spec 030). */
    sessionId: '',
    storage: 'unknown' as 'unknown' | 'ok' | 'off',
    /** A one-line notice for the user. */
    notice: null as Key | null,
    busy: false,
    /** A single deal comes or goes: the worker's table is not the one on the page (spec 050). */
    switching: false,
    /** Numbers of the panel under way in the worker (spec 027). A move waits behind them. */
    computing: 0,
    /** The table's page is open (`sit`, `leaveTable`); the bots start only then. */
    seated: true,
    pause: null as Pause | null,
    /** init() has looked at the storage. */
    initialised: false,
    /** "Nadaljuj" was tapped on Home. */
    resumeRequested: false,
    /** The released network (spec 022): loading, ready or failed (D64: nothing waits for it). */
    model: {
      state: 'loading' as 'loading' | 'ready' | 'failed',
      name: null as string | null,
      /** The loaded model's rule lists (spec 036, reading 14), for the D98 note. */
      rules: null as ModelRules | null,
    },
    /** The SHA-256 of the loaded model's file, `model+belief` with two files (spec 054): stored grades belong to it (spec 051). */
    modelSha: null as string | null,
    /** The loaded model's measured signals (spec 025), for the explanation panel. */
    signals: null as ModelSignals | null,
    hint: null as Hint | null,
    /** Coached play: the action held by the banner. Nothing was made yet. */
    held: null as Held | null,
    /** Coached play: the user's last action was the agent's own (criterion 11). */
    agreed: false,
    /** Coached play: the model failed, and the deal goes on without the coach (reading 8). */
    coachOff: false,
    /** The rule cards to show, the first first (spec 028, criterion 11). */
    cards: [] as RuleCardId[],
    /** The agent's move times in this page, in ms: request to reply in the worker. */
    moveTimes: [] as number[],
    /** "Nadaljuj" on a session of the level "net" waits for the model (criterion 13). */
    waitingModel: false,
  }),
  getters: {
    /** The user may act now: the user's turn, nothing pending. */
    canAct: (s) => !!s.live && !s.live.isOver && s.live.toAct === 0 && !s.busy && !s.switching && !s.pause && !s.held,
    ended: (s) => !!s.live?.info.ended,
    /** The open rule card. The coach's banner comes first: the card waits. */
    card: (s): RuleCardId | null => (s.held ? null : (s.cards[0] ?? null)),
  },
  actions: {
    connect(client: EngineClient) {
      // Not reactive: through a proxy the module's objects could not cancel
      // their finalizer, and the collector would free them a second time.
      this.client = markRaw(client)
    },

    request<T>(body: Parameters<EngineClient['request']>[0]): Promise<T> {
      if (!this.client) return Promise.reject(new Error('no engine'))
      return this.client.request<T>(body)
    },

    async hello() {
      const h = await this.request<Hello>({ kind: 'hello' })
      this.engineVersion = h.engineVersion
    },

    /** Loads the released network in the worker (spec 022, criterion 17). */
    async loadModel() {
      this.model = { state: 'loading', name: this.model.name, rules: this.model.rules }
      try {
        const info = await this.request<ModelInfo>({ kind: 'loadModel' })
        this.model = { state: 'ready', name: info.name, rules: info.rules ?? null }
        this.signals = info.signals ?? null
        this.modelSha = info.sha256
      } catch (err) {
        console.error(err)
        this.model = { state: 'failed', name: null, rules: null }
      }
      const waiters = modelWaiters
      modelWaiters = []
      waiters.forEach((r) => r())
      this.warmHint()
    },

    /** Resolves once the model has loaded or failed. */
    modelSettled(): Promise<void> {
      if (this.model.state !== 'loading') return Promise.resolve()
      return new Promise((r) => modelWaiters.push(r))
    },

    /** At start: is storage there, and is a session unfinished? */
    async init() {
      try {
        await sessions.probe()
        this.storage = 'ok'
        const cur = await sessions.loadCurrent()
        this.resumable =
          cur && cur.status === 'open' ? { mode: coachedSnapshot(cur.snapshot) ? 'coached' : 'play', deal: cur.deal, score: cur.score, rules: snapshotRules(cur.snapshot) } : null
      } catch {
        this.storage = 'off'
        this.resumable = null
      }
      this.initialised = true
    },

    /**
     * A new session. `temperature` is the level net's step, T in hundredths
     * (spec 032 part 1b); without it the strongest step, T = 0 (D219). The
     * session keeps it; "Nadaljuj" takes it from the snapshot (reading 6).
     * `rules`: the text form of the rules chosen on SC-07; without it the
     * Default (spec 036, criterion 23). The session keeps them.
     * `coach`: the strictness of a coached session (spec 026), which needs
     * the model at every level of the bots.
     * `seed`: the one of the address, so the demo repeats (spec 030); without
     * it a fresh one.
     */
    async start(level: Level, temperature: number = DEFAULT_TEMPERATURE, rules?: string, coach?: Strictness, seed?: string) {
      this.stop()
      return inTurn(() => this.startNow(level, temperature, rules, coach, seed))
    },

    async startNow(level: Level, temperature: number, rules?: string, coach?: Strictness, seed?: string) {
      await this.liftSingle()
      this.cards = []
      this.sessionId = seed === undefined ? '' : `${seed}-${Date.now()}`
      this.level = level
      this.notice = null
      this.agreed = false
      this.coachOff = false
      // An unfinished session that is not resumed is kept as closed, not overwritten.
      if (this.storage !== 'off') {
        try {
          const old = await sessions.loadCurrent()
          if (old && old.status === 'open') await sessions.keep({ ...old, status: 'closed', savedAt: Date.now() })
        } catch {
          this.storage = 'off'
        }
      }
      const st = await this.request<TableState>({ kind: 'start', seed: seed ?? randomSeed(), level, temperature, rules, coach })
      // Settings' move times are those of this session (criterion 32).
      this.moveTimes = []
      laid++
      this.setLive(st, false)
      useSettings().everStarted.value = true
      await this.save()
      this.driveIfSeated()
    },

    /** "Nadaljuj": restore the stored session; an unreadable one is closed and kept (D135). */
    async resume(): Promise<boolean> {
      const first = await inTurn(() => this.resumeNow())
      if (first !== 'model') return first
      // The wait ends with the page that asked: leaving it (stop()) or a
      // second "Nadaljuj" cancels this one (review of spec 022).
      const wanted = await this.waitForModel()
      if (!wanted()) return false
      return inTurn(async () => {
        if (!wanted()) return false
        // Read again: the stored session may have changed during the wait.
        const cur = await sessions.loadCurrent().catch(() => undefined)
        if (!cur || cur.status !== 'open') {
          this.resumable = null
          return false
        }
        if (levelOf(cur.snapshot) === 'net' && this.model.state !== 'ready') {
          this.notice = 'model.unavailable'
          return false
        }
        return this.restore(cur)
      })
    },

    /**
     * Waits for the model, and tries a failed load once more (spec 022,
     * criterion 13). The answer says whether the page still wants it.
     */
    async waitForModel(): Promise<() => boolean> {
      const g = ++generation
      this.waitingModel = true
      try {
        if (this.model.state === 'failed') await this.loadModel()
        await this.modelSettled()
      } finally {
        if (g === generation) this.waitingModel = false
      }
      return () => g === generation
    },

    /** "Nadaljuj" as far as it goes without the model; 'model' when the stored session needs it. */
    async resumeNow(): Promise<boolean | 'model'> {
      await this.liftSingle()
      if (this.live && !this.live.info.ended) {
        // The worker may be a step ahead of the page: read its state first.
        this.setLive(await this.request<TableState>({ kind: 'state' }), false)
        this.driveIfSeated()
        return true
      }
      let cur: StoredSession | undefined
      try {
        cur = await sessions.loadCurrent()
      } catch {
        this.storage = 'off'
      }
      if (!cur || cur.status !== 'open') {
        this.resumable = null
        return false
      }
      // A session of the level "net" needs the model (criterion 13). It
      // waits for the load; if the load fails, the session stays open. A
      // coached session waits too (spec 026, criterion 19); with other bots
      // it then goes on without the coach (reading 8).
      if (levelOf(cur.snapshot) === 'net' || coachedSnapshot(cur.snapshot)) return 'model'
      return this.restore(cur)
    },

    /** The session's agent is the loaded one with a belief network beside it. */
    lacksBelief(snapshot: string): boolean {
      const sha = (JSON.parse(snapshot) as { model?: { sha256?: string } }).model?.sha256
      return !!sha && !!this.modelSha && sha.startsWith(`${this.modelSha}+`)
    },

    /** Puts a stored session on the table; an unreadable one is closed and kept (D135). */
    async restore(cur: StoredSession): Promise<boolean> {
      try {
        const st = await this.request<TableState>({ kind: 'restore', snapshot: cur.snapshot })
        this.moveTimes = []
        this.cards = []
        this.level = st.info.level
        this.sessionId = cur.id
        this.agreed = false
        // Said before the first move, not after it (spec 026, reading 8).
        this.coachOff = !!st.info.coach && this.model.state !== 'ready'
        laid++
        this.setLive(st, false)
        this.driveIfSeated()
        return true
      } catch (err) {
        if (!(err instanceof EngineError)) throw err
        if (err.code === 'noModel' || (err.code === 'otherModel' && this.lacksBelief(cur.snapshot))) {
          // Not closed: it resumes once the model is there (criterion 13), or
          // its belief network, which did not load this time (spec 054).
          this.notice = 'model.unavailable'
          return false
        }
        // Closed with a one-line notice and kept (criterion 53; spec 022, criterion 12).
        this.notice =
          err.code === 'otherEngine' ? 'strip.otherEngine' : err.code === 'otherModel' ? 'strip.otherModel' : 'strip.unreadable'
        this.resumable = null
        try {
          await sessions.keep({ ...cur, status: 'closed', savedAt: Date.now() })
          await sessions.clearCurrent()
        } catch {
          this.storage = 'off'
        }
        return false
      }
    },

    /**
     * Puts a single deal on the table (spec 050). The session waits beside
     * it as it is, in the worker, on the page and in the storage. False when
     * the deal was refused; then nothing changed.
     */
    async openSingle(single: Single, deal: SingleDeal): Promise<boolean> {
      this.notice = null
      // A copy: "Še enkrat" hands over reactive state, which a message cannot carry.
      const plain: SingleDeal = { ...deal, radelci: [...deal.radelci], ...(deal.moves ? { moves: [...deal.moves] } : {}) }
      return inTurn(async () => {
        const refused = await this.lay(single, `${single.key}-${Date.now()}`, { kind: 'single', deal: plain })
        if (refused) {
          this.notice = refused === 'noModel' ? 'single.noModel' : 'single.refused'
          return false
        }
        await this.save()
        this.driveIfSeated()
        return true
      })
    },

    /** Goes on with a stored single deal (criterion 3); false when there is none that can. */
    async resumeSingle(key: string): Promise<boolean> {
      this.notice = null
      const read = () =>
        Promise.resolve()
          .then(() => singles.load(key))
          .catch(() => undefined)
      const g = generation
      const stored = await read()
      // Leaving the page ends the wait, for the storage and for the model.
      if (!stored?.single || g !== generation) return false
      const wanted = stored.level === 'net' ? await this.waitForModel() : () => g === generation
      return inTurn(async () => {
        if (!wanted()) return false
        const refused = await this.lay(stored.single!, stored.id, { kind: 'singleRestore', snapshot: stored.snapshot })
        if (refused === 'noModel') {
          this.notice = 'single.noModel'
          return false
        }
        if (refused) {
          // It cannot be gone on with on this version: it would stand in the way of dealing it again.
          this.notice = 'single.unreadable'
          await singles.drop(key).catch(() => {})
          return false
        }
        this.driveIfSeated()
        return true
      })
    },

    /** The worker's answer first: a refused deal changes nothing here. Null when the deal lies on the table. */
    async lay(single: Single, id: string, body: { kind: 'single'; deal: SingleDeal } | { kind: 'singleRestore'; snapshot: string }): Promise<ErrorCode | null> {
      let st: TableState | null = null
      let refused: ErrorCode = 'other'
      this.switching = true
      try {
        st = await this.request<TableState>(body)
      } catch (err) {
        if (!(err instanceof EngineError)) throw err
        refused = err.code
      } finally {
        this.switching = false
      }
      if (!st) {
        // The bots stopped before their next step.
        this.driveIfSeated()
        return refused
      }
      this.stop()
      this.dropCards()
      // The page's session as the worker left it: a step under way was taken in before this answer.
      if (!this.single) parked = { live: this.live, level: this.level, sessionId: this.sessionId, coachOff: this.coachOff, moveTimes: this.moveTimes }
      laid++
      this.live = null
      this.single = single
      singleId = id
      this.level = st.info.level
      this.coachOff = false
      this.moveTimes = []
      this.setLive(st, false)
      useSettings().everStarted.value = true
      return null
    },

    /** The single deal leaves the table; the session that waited is there again. */
    closeSingle(): Promise<void> {
      return inTurn(() => this.liftSingle())
    },

    async liftSingle() {
      if (!this.single) return
      this.stop()
      this.dropCards()
      this.switching = true
      const st = await this.request<TableState | null>({ kind: 'singleClose' }).finally(() => (this.switching = false))
      const page = parked
      parked = null
      laid++
      this.single = null
      this.live = null
      if (!page) return
      this.level = page.level
      this.sessionId = page.sessionId
      this.coachOff = page.coachOff
      this.moveTimes = page.moveTimes
      // An ended session that the page had left stays left.
      if (st && page.live) this.setLive(st, false)
    },

    /** "Izbriši vse podatke" (criterion 16): nothing on the table is written again. */
    forget(): Promise<void> {
      this.leaveTable()
      return inTurn(async () => {
        laid++
        parked = null
        this.live = null
        this.single = null
      })
    },

    /** Another try at the same deal, or an address dealt anew. */
    async dropSingle(key: string) {
      if (this.storage !== 'off') await singles.drop(key).catch(() => {})
    },

    /** The user's action: one slot, or the discards one after another. */
    async act(slots: number[]): Promise<boolean> {
      if (!this.canAct) return false
      this.agreed = false
      if (this.live?.info.coach) {
        const go = await this.judge(slots)
        if (!go) return false
      }
      await this.make(slots)
      return true
    },

    /** Makes the action; the coach has nothing more to say here. */
    async make(slots: number[]) {
      this.hint = null
      this.dropShownCards()
      this.busy = true
      try {
        // A copy: a held action is reactive state, which a message cannot carry.
        const st = await this.request<TableState>({ kind: 'apply', slots: [...slots] })
        this.setLive(st)
        await this.save()
      } finally {
        this.busy = false
      }
      this.driveIfSeated()
    },

    /**
     * The coach (spec 026, criterion 11): true when the action may be made.
     * At or above the threshold it is held, the stop is counted and stored,
     * and the banner asks. The answer of a table that was left is dropped:
     * the decision stays open.
     */
    async judge(slots: number[]): Promise<boolean> {
      const strictness = this.live?.info.coach ?? DEFAULT_STRICTNESS
      const g = generation
      this.busy = true
      try {
        let judgement: Judgement
        try {
          judgement = await this.request<Judgement>({ kind: 'judge', slots: [...slots] })
        } catch (err) {
          // Reading 8: without the model the deal goes on without the coach.
          console.error(err)
          this.coachOff = true
          return g === generation
        }
        this.coachOff = false
        if (g !== generation) return false
        const v = verdict(judgement)
        if (!stops(v, strictness)) {
          this.agreed = v.kind === 'same'
          return true
        }
        // Counted and stored first, so a reload at the banner keeps the stop (criterion 16).
        await this.note('stop')
        if (g !== generation) return false
        // An asked hint stays marked: it counts, so "Vzemi nazaj" keeps it.
        if (this.hint) this.hint.open = false
        this.held = { slots: [...slots], judgement, verdict: v, why: false }
        return false
      } finally {
        this.busy = false
      }
    },

    /** Counts a stop or a move taken back, and stores it (criteria 16 and 18). */
    async note(what: 'stop' | 'takenBack') {
      try {
        this.setLive(await this.request<TableState>({ kind: 'coachNote', what }), false)
        await this.save()
      } catch (err) {
        console.error(err)
      }
    },

    /** "Vzemi nazaj": the decision is open again (criterion 13). */
    async takeBack() {
      if (!this.held) return
      this.held = null
      await this.note('takenBack')
    },

    /** "Vseeno igraj": the held action, without a second question (criterion 13). */
    async playHeld() {
      const held = this.held
      if (!held || this.busy) return
      this.held = null
      await this.make(held.slots)
    },

    /** "Zakaj?" at the banner: the panel of spec 025. No hint is counted (criterion 14). */
    showHeldWhy(open: boolean) {
      if (this.held) this.held.why = open
    },

    /**
     * What the choice at the user's decision depends on, and the
     * counterfactual for `wanted` (spec 027). No hint is counted.
     */
    why(choice: number, wanted?: number): Promise<Why> {
      return this.counted(this.request<Why>({ kind: 'why', choice, wanted }))
    },

    async counted<T>(answer: Promise<T>): Promise<T> {
      this.computing++
      try {
        return await answer
      } finally {
        this.computing--
      }
    },

    /** The same for a decision of a finished deal. */
    async whyRecord(record: string, decision: number, choice: number, wanted?: number): Promise<Why> {
      await this.modelSettled()
      return this.counted(this.request<Why>({ kind: 'whyRecord', record, decision, choice, wanted }))
    },

    /** Every decision of the user in a finished deal, for the grades (criteria 20 to 24). */
    async judgeRecord(record: string): Promise<Judgement[]> {
      await this.modelSettled()
      return this.request<Judgement[]>({ kind: 'judgeRecord', record, seat: 0 })
    },

    /**
     * "Namig": what the agent would do at the user's decision (spec 025,
     * criteria 18 to 20). Asked again at the same decision it only opens.
     * The session counts it, so the state is read and stored again.
     */
    async askHint() {
      if (!this.canAct || this.model.state !== 'ready') return
      if (this.hint && this.hint.status !== 'failed') {
        this.hint.open = true
        return
      }
      this.hint = { status: 'loading', explanation: null, open: true }
      const mine = this.hint
      const table = laid
      try {
        const explanation = await this.request<Explanation>({ kind: 'explain' })
        // The user may have acted meanwhile: the answer is then for a past decision.
        if (this.hint === mine) this.hint = { status: 'ready', explanation, open: mine.open }
        // Another table meanwhile: the count went with the one that was asked.
        if (table !== laid) return
        const st = await this.request<TableState>({ kind: 'state' })
        if (table !== laid) return
        this.setLive(st, false)
        await this.save()
      } catch (err) {
        console.error(err)
        if (this.hint === mine) this.hint = { status: 'failed', explanation: null, open: mine.open }
      }
    },

    closeHint() {
      if (this.hint) this.hint.open = false
    },

    /**
     * "Zakaj?": decision `decision` of a finished deal, for the seat that
     * took it (criterion 22). Waits for a model that is still loading.
     */
    async explainRecord(record: string, decision: number): Promise<Explanation> {
      await this.modelSettled()
      // At a real table (spec 029) the other seats are people: no bot's level.
      const entered = !!(JSON.parse(record) as { entered?: unknown }).entered
      return this.request<Explanation>({ kind: 'explainRecord', record, decision, level: entered ? undefined : this.live?.info.level })
    },

    /** The table's page is open. */
    sit() {
      this.seated = true
    },

    /** The table's page is left: the bots stop, and a step under way does not start them. */
    leaveTable() {
      this.seated = false
      this.stop()
    },

    /**
     * Starts the bots after a wait for the engine or the storage, unless the
     * page was left or the session ended meanwhile. After a leave they go on
     * when the user is back.
     */
    driveIfSeated() {
      if (this.seated && !this.ended) void this.drive()
    },

    /** The bots act one at a time, each after the delay of the speed setting. */
    async drive() {
      const g = ++generation
      const table = laid
      try {
        while (this.live && !this.live.isOver && this.live.toAct !== 0 && g === generation) {
          await this.waitPause()
          await sleep(SPEEDS[useSettings().speed.value].botDelayMs)
          await this.waitPause()
          if (g !== generation || this.switching || !this.live || this.live.isOver || this.live.toAct === 0) return
          this.busy = true
          try {
            // A reply is always taken in, even when the driver was stopped
            // meanwhile: the worker has applied the step.
            const t0 = performance.now()
            const st = await this.request<TableState>({ kind: 'botStep' })
            if (st.info.level === 'net') {
              this.moveTimes.push(performance.now() - t0)
              if (this.moveTimes.length > MOVE_TIMES) this.moveTimes.shift()
            }
            this.setLive(st)
            await this.save()
          } finally {
            this.busy = false
          }
        }
      } catch (err) {
        // The page and the worker disagree: take the worker's state.
        console.error(err)
        try {
          const st = await this.request<TableState>({ kind: 'state' })
          if (table === laid) this.setLive(st, false)
        } catch {
          // The worker is gone; nothing more to do here.
        }
      }
      if (g === generation) this.warmHint()
    },

    /**
     * At the user's turn the worker's model reads the deal so far, so the
     * first hint late in a deal does not wait for the whole deal (criterion
     * 21). Nothing is shown and nothing counted.
     */
    warmHint() {
      if (!this.live || this.ended || this.live.isOver || this.live.toAct !== 0 || this.model.state !== 'ready') return
      this.request<null>({ kind: 'warm' }).catch((err: unknown) => console.warn(err))
    },

    /** Stops the bots (leaving the table); the session stays. */
    stop() {
      generation++
      this.hint = null
      // Nothing was made: the decision is open when the user is back.
      this.held = null
      this.agreed = false
      this.waitingModel = false
      this.dropShownCards()
      this.clearPause()
    },

    setLive(st: TableState, detectTrick = true) {
      const before = this.live?.view.tricks.length ?? 0
      const fired = triggered(this.live, st)
      this.live = st
      this.cueCards(fired)
      if (detectTrick && st.view.tricks.length > before) {
        const speed = SPEEDS[useSettings().speed.value]
        const pause: Pause = { id: ++pauseCount, trick: st.view.tricks[st.view.tricks.length - 1], tap: speed.tapToContinue }
        this.pause = pause
        if (!pause.tap && speed.trickPauseMs !== null) {
          void sleep(speed.trickPauseMs).then(() => {
            // Under an open rule card the trick stays: closing the card ends the pause.
            if (this.pause?.id === pause.id && !this.card) this.clearPause()
          })
        }
      }
    },

    /** The bots wait for the trick's pause, and while a rule card is open. */
    async waitPause(): Promise<void> {
      while (this.pause || this.card) await new Promise<void>((r) => pauseWaiters.push(r))
    },

    /** Queues the rule cards that a step fired: once per rule and device, none when they are off. */
    cueCards(fired: RuleCardId[]) {
      const { ruleCards, seenCards } = useSettings()
      if (!ruleCards.value) this.cards = []
      else this.cards.push(...fired.filter((id) => !seenCards.value.includes(id) && !this.cards.includes(id)))
    },

    /** The table shows a card: it does not come again on this device. */
    cardShown(id: RuleCardId) {
      const { seenCards } = useSettings()
      if (!seenCards.value.includes(id)) seenCards.value = [...seenCards.value, id]
    },

    /** The user acts or leaves with a card open: it counts as closed. Those that wait stay. */
    dropShownCards() {
      const { seenCards } = useSettings()
      this.cards = this.cards.filter((id) => !seenCards.value.includes(id))
    },

    /** The deal is left behind: its cards and its last trick go with it. Those not seen come another time. */
    dropCards() {
      this.cards = []
      this.clearPause()
    },

    /** Closes the open card. After the last one the table goes on. */
    closeCard() {
      if (!this.card) return
      this.cards = this.cards.slice(1)
      if (!this.card) this.clearPause()
    },

    /** "Ne kaži več": no rule cards until the settings turn them on. */
    cardsOff() {
      useSettings().ruleCards.value = false
      this.cards = []
      this.clearPause()
    },

    /** A tap on the table at "počasi", or the end of the pause. */
    clearPause() {
      this.pause = null
      const waiters = pauseWaiters
      pauseWaiters = []
      waiters.forEach((r) => r())
    },

    async nextDeal() {
      if (!this.live?.isOver || this.ended) return
      this.dropCards()
      const st = await this.request<TableState>({ kind: 'nextDeal' })
      this.agreed = false
      this.setLive(st, false)
      await this.save()
      this.driveIfSeated()
    },

    /** "Končaj sejo": settles leftover radelci at −70 (in the binding) and keeps the session. */
    async endSession() {
      this.stop()
      this.dropCards()
      const st = await this.request<TableState>({ kind: 'end' })
      this.setLive(st, false)
      await this.save()
    },

    /** Leaves the finished session's final table for Home. */
    close() {
      this.stop()
      this.cards = []
      this.live = null
    },

    /** The review of a finished deal from its record (spec 023). */
    async review(record: string): Promise<ReviewOutcome> {
      try {
        return { kind: 'review', review: await this.request<DealReview>({ kind: 'review', record }) }
      } catch (err) {
        if (err instanceof EngineError) return { kind: 'unavailable' }
        throw err
      }
    },

    /**
     * The review of deal `deal` of the live session (criterion 13). The
     * session's snapshot keeps every booked deal's record (spec 019), and
     * the snapshot is what IndexedDB stores, so it survives a reload.
     */
    async reviewDeal(deal: number): Promise<ReviewOutcome> {
      const st = this.live
      if (!st) return { kind: 'none' }
      let record: string | undefined
      if (st.isOver && st.info.deal === deal) record = st.result?.record
      else record = recordIn(st.snapshot, deal)
      return record === undefined ? { kind: 'none' } : this.review(record)
    },

    /** Writes the session after every action (criterion 52). */
    async save() {
      const st = this.live
      if (!st) return
      if (this.single) return this.saveSingle(this.single, st)
      // Never a single deal in the session's place.
      if (st.info.single) return
      const record: StoredSession = {
        id: this.sessionId || st.info.seed,
        status: st.info.ended ? 'finished' : 'open',
        engineVersion: this.engineVersion || JSON.parse(st.snapshot).engine_version,
        level: st.info.level,
        snapshot: st.snapshot,
        deal: st.info.deal,
        score: st.info.ended ? st.info.ended.totals[0] : st.info.totals[0],
        savedAt: Date.now(),
      }
      this.resumable = st.info.ended
        ? null
        : { mode: st.info.coach ? 'coached' : 'play', deal: record.deal, score: record.score, rules: snapshotRules(record.snapshot) }
      if (this.storage === 'off') return
      try {
        if (st.info.ended) {
          await sessions.keep(record)
          await sessions.clearCurrent()
        } else {
          await sessions.saveCurrent(record)
        }
        this.storage = 'ok'
      } catch {
        this.storage = 'off'
      }
    },

    /**
     * A single deal is stored under its own key, never as the session
     * (criteria 2 and 3). Finished it is kept too, like a session of one deal.
     */
    async saveSingle(single: Single, st: TableState) {
      if (single.kind === 'whatIf' || this.storage === 'off') return
      const record: StoredSession = {
        id: singleId,
        status: st.isOver ? 'finished' : 'open',
        engineVersion: this.engineVersion || JSON.parse(st.snapshot).engine_version,
        level: st.info.level,
        snapshot: st.snapshot,
        deal: st.info.deal,
        score: st.info.totals[0],
        savedAt: Date.now(),
        // Plain objects: a reactive one cannot be stored.
        single: { ...single },
      }
      try {
        await singles.save(record)
        if (st.isOver) await sessions.keep(record)
      } catch {
        // The session's own saving stops only when the storage is gone.
        await sessions.probe().catch(() => (this.storage = 'off'))
      }
    },
  },
})
