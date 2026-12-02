// Sessions in IndexedDB through idb-keyval (D58, criteria 52 to 54). The
// unfinished session is written after every action; finished and closed
// sessions are kept. When IndexedDB is not there (a private window, a full
// quota), every call throws and the app plays without saving.
import { createStore, del, get, set, update, type UseStore } from 'idb-keyval'
import type { Level } from '../stores/table'

export type Status = 'open' | 'finished' | 'closed'

export interface StoredSession {
  /** The session seed, a decimal string. */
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

export function idbStore(db = 'tarok-trener'): SessionStore {
  let store: UseStore | null = null
  const kv = () => {
    if (typeof indexedDB === 'undefined') throw new Error('no IndexedDB')
    store ??= createStore(db, 'kv')
    return store
  }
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
