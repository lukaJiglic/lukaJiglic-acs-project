// The game and session store (criterion 27). It talks to the engine worker
// by messages only (criterion 26), paces the bots (criterion 47), saves the
// session after every action (criterion 52) and resumes it (criterion 49).
import { defineStore } from 'pinia'
import type { EngineClient } from '../engine/client'
import { EngineError } from '../engine/client'
import type { Hello } from '../engine/protocol'
import type { TableState, TrickView } from '../engine/types'
import type { Key } from '../i18n'
import { useSettings } from '../lib/settings'
import { SPEEDS } from '../lib/speed'
import { idbStore, type SessionStore, type StoredSession } from '../lib/storage'
import type { Level } from './table'

export interface ResumeInfo {
  mode: 'play'
  /** The deal's number in the session, from 1. */
  deal: number
  /** The user's running total. */
  score: number
}

/** A finished trick held on the table before it goes to its winner. */
export interface Pause {
  /** Tells pauses apart: the state holds a proxy, not the object made here. */
  id: number
  trick: TrickView
  /** Wait for a tap (speed "počasi"). */
  tap: boolean
}

// Things outside the reactive state: the store of sessions, the clock and
// the driver's generation. Tests replace the first two.
let sessions: SessionStore = idbStore()
let sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms))
let generation = 0
let pauseCount = 0
let pauseWaiters: (() => void)[] = []

export function setSessionStore(s: SessionStore): void {
  sessions = s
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
    level: 'rules' as Level,
    storage: 'unknown' as 'unknown' | 'ok' | 'off',
    /** A one-line notice for the user. */
    notice: null as Key | null,
    busy: false,
    pause: null as Pause | null,
    /** init() has looked at the storage. */
    initialised: false,
    /** "Nadaljuj" was tapped on Home. */
    resumeRequested: false,
  }),
  getters: {
    /** The user may act now: the user's turn, nothing pending. */
    canAct: (s) => !!s.live && !s.live.isOver && s.live.toAct === 0 && !s.busy && !s.pause,
    ended: (s) => !!s.live?.info.ended,
  },
  actions: {
    connect(client: EngineClient) {
      this.client = client
    },

    request<T>(body: Parameters<EngineClient['request']>[0]): Promise<T> {
      if (!this.client) return Promise.reject(new Error('no engine'))
      return this.client.request<T>(body)
    },

    async hello() {
      const h = await this.request<Hello>({ kind: 'hello' })
      this.engineVersion = h.engineVersion
    },

    /** At start: is storage there, and is a session unfinished? */
    async init() {
      try {
        await sessions.probe()
        this.storage = 'ok'
        const cur = await sessions.loadCurrent()
        this.resumable = cur && cur.status === 'open' ? { mode: 'play', deal: cur.deal, score: cur.score } : null
      } catch {
        this.storage = 'off'
        this.resumable = null
      }
      this.initialised = true
    },

    async start(level: Level) {
      this.stop()
      this.level = level
      this.notice = null
      // An unfinished session that is not resumed is kept as closed, not overwritten.
      if (this.storage !== 'off') {
        try {
          const old = await sessions.loadCurrent()
          if (old && old.status === 'open') await sessions.keep({ ...old, status: 'closed', savedAt: Date.now() })
        } catch {
          this.storage = 'off'
        }
      }
      const st = await this.request<TableState>({ kind: 'start', seed: randomSeed(), level })
      this.setLive(st, false)
      useSettings().everStarted.value = true
      await this.save()
      void this.drive()
    },

    /** "Nadaljuj": restore the stored session; an unreadable one is closed and kept (D135). */
    async resume(): Promise<boolean> {
      if (this.live && !this.live.info.ended) {
        // The worker may be a step ahead of the page: read its state first.
        this.setLive(await this.request<TableState>({ kind: 'state' }), false)
        void this.drive()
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
      try {
        const st = await this.request<TableState>({ kind: 'restore', snapshot: cur.snapshot })
        this.level = st.info.level
        this.setLive(st, false)
        void this.drive()
        return true
      } catch (err) {
        if (!(err instanceof EngineError)) throw err
        // Closed with a one-line notice and kept (criterion 53).
        this.notice = err.code === 'otherEngine' ? 'strip.otherEngine' : 'strip.unreadable'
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

    /** The user's action: one slot, or the discards one after another. */
    async act(slots: number[]) {
      if (!this.canAct) return
      this.busy = true
      try {
        const st = await this.request<TableState>({ kind: 'apply', slots })
        this.setLive(st)
        await this.save()
      } finally {
        this.busy = false
      }
      void this.drive()
    },

    /** The bots act one at a time, each after the delay of the speed setting. */
    async drive() {
      const g = ++generation
      try {
        while (this.live && !this.live.isOver && this.live.toAct !== 0 && g === generation) {
          await this.waitPause()
          await sleep(SPEEDS[useSettings().speed.value].botDelayMs)
          await this.waitPause()
          if (g !== generation || !this.live || this.live.isOver || this.live.toAct === 0) return
          this.busy = true
          try {
            // A reply is always taken in, even when the driver was stopped
            // meanwhile: the worker has applied the step.
            const st = await this.request<TableState>({ kind: 'botStep' })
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
          this.setLive(await this.request<TableState>({ kind: 'state' }), false)
        } catch {
          // The worker is gone; nothing more to do here.
        }
      }
    },

    /** Stops the bots (leaving the table); the session stays. */
    stop() {
      generation++
      this.clearPause()
    },

    setLive(st: TableState, detectTrick = true) {
      const before = this.live?.view.tricks.length ?? 0
      this.live = st
      if (detectTrick && st.view.tricks.length > before) {
        const speed = SPEEDS[useSettings().speed.value]
        const pause: Pause = { id: ++pauseCount, trick: st.view.tricks[st.view.tricks.length - 1], tap: speed.tapToContinue }
        this.pause = pause
        if (!pause.tap && speed.trickPauseMs !== null) {
          void sleep(speed.trickPauseMs).then(() => {
            if (this.pause?.id === pause.id) this.clearPause()
          })
        }
      }
    },

    waitPause(): Promise<void> {
      if (!this.pause) return Promise.resolve()
      return new Promise((r) => pauseWaiters.push(r))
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
      const st = await this.request<TableState>({ kind: 'nextDeal' })
      this.setLive(st, false)
      await this.save()
      void this.drive()
    },

    /** "Končaj sejo": settles leftover radelci at −70 (in the binding) and keeps the session. */
    async endSession() {
      this.stop()
      const st = await this.request<TableState>({ kind: 'end' })
      this.setLive(st, false)
      await this.save()
    },

    /** Leaves the finished session's final table for Home. */
    close() {
      this.stop()
      this.live = null
    },

    /** Writes the session after every action (criterion 52). */
    async save() {
      const st = this.live
      if (!st) return
      const record: StoredSession = {
        id: st.info.seed,
        status: st.info.ended ? 'finished' : 'open',
        engineVersion: this.engineVersion || JSON.parse(st.snapshot).engine_version,
        level: st.info.level,
        snapshot: st.snapshot,
        deal: st.info.deal,
        score: st.info.ended ? st.info.ended.totals[0] : st.info.totals[0],
        savedAt: Date.now(),
      }
      this.resumable = st.info.ended ? null : { mode: 'play', deal: record.deal, score: record.score }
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
  },
})
