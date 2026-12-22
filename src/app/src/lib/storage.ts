// Sessions in IndexedDB through idb-keyval (D58, criteria 52 to 54). The
// unfinished session is written after every action; finished and closed
// sessions are kept. When IndexedDB is not there (a private window, a full
// quota), every call throws and the app plays without saving.
import { createStore, del, get, set, update, type UseStore } from 'idb-keyval'
import type { AdviserEntry } from '../engine/types'
import type { Level } from '../stores/table'

export type Status = 'open' | 'finished' | 'closed'

export interface StoredSession {
  /**
   * The session seed, a decimal string. A seed from the address (spec 030)
   * can be played again, so such a session adds the time it started.
   */
  id: string
  status: Status
  engineVersion: string
  level: Level
  /** The binding's snapshot (JSON). */
  snapshot: string
  /** The current deal's number. */
  deal: number
  /** The user's running total. */
  score: number
  savedAt: number
}

/**
 * An evening of the adviser (spec 029). Kept apart from the sessions of
 * play: the names the learner gave the seats are here and nowhere else.
 */
export interface StoredEvening {
  id: string
  status: Status
  engineVersion: string
  /** The adviser's own snapshot (JSON). */
  snapshot: string
  /** The names of the seats 1 to 3; empty for the seat's own name. */
  names: string[]
  /** The learner's intended move, while the app asks for the real one. */
  intent: number[] | null
  /** A correction under way, so a reload loses no entry (criterion 11). */
  fix: Correction | null
  /** The cards tapped so far in A-2. */
  picked?: number[]
  /** The learner's discards tapped so far. */
  tray?: number[]
  savedAt: number
}

/** A correction (D315): what is entered again, and what follows it. */
export interface Correction {
  /** What stood there before; `hand` for the learner's cards. */
  original: AdviserEntry[] | 'hand'
  /** The entries after it, entered again once the new one is taken. */
  tail: AdviserEntry[]
  /** With `hand`: the twelve cards that stood there. */
  cards?: number[]
}

export interface EveningStore {
  load(): Promise<StoredEvening | undefined>
  save(e: StoredEvening): Promise<void>
  /** Keeps a finished evening and clears the open one. */
  finish(e: StoredEvening): Promise<void>
  kept(): Promise<StoredEvening[]>
}

export interface SessionStore {
  probe(): Promise<void>
  saveCurrent(s: StoredSession): Promise<void>
  loadCurrent(): Promise<StoredSession | undefined>
  clearCurrent(): Promise<void>
  /** Keeps a finished or closed session. */
  keep(s: StoredSession): Promise<void>
  kept(): Promise<StoredSession[]>
}

const CURRENT = 'session.current'
const KEPT = 'sessions.kept'

const EVENING = 'evening.current'
const EVENINGS = 'evenings.kept'
const DB = 'tarok-trener'

function keyValues(db: string): () => UseStore {
  let store: UseStore | null = null
  return () => {
    if (typeof indexedDB === 'undefined') throw new Error('no IndexedDB')
    store ??= createStore(db, 'kv')
    return store
  }
}

export function idbEvenings(db = DB): EveningStore {
  const kv = keyValues(db)
  return {
    load: () => get<StoredEvening>(EVENING, kv()),
    save: (e) => set(EVENING, e, kv()),
    finish: async (e) => {
      await update<StoredEvening[]>(EVENINGS, (old) => [...(old ?? []).filter((x) => x.id !== e.id), e], kv())
      await del(EVENING, kv())
    },
    kept: async () => (await get<StoredEvening[]>(EVENINGS, kv())) ?? [],
  }
}

export function idbStore(db = DB): SessionStore {
  const kv = keyValues(db)
  return {
    async probe() {
      await set('probe', Date.now(), kv())
      await del('probe', kv())
    },
    saveCurrent: (s) => set(CURRENT, s, kv()),
    loadCurrent: () => get<StoredSession>(CURRENT, kv()),
    clearCurrent: () => del(CURRENT, kv()),
    keep: (s) =>
      update<StoredSession[]>(KEPT, (old) => [...(old ?? []).filter((x) => x.id !== s.id), s], kv()),
    kept: async () => (await get<StoredSession[]>(KEPT, kv())) ?? [],
  }
}
