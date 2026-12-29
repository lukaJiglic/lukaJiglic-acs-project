// The finished deals of the stored sessions, for "Pregledi" (spec 026,
// criterion 23). Newest first: the unfinished session, then the kept ones
// by the time they were stored; inside a session the last deal first.
import type { Level } from '../stores/table'
import type { StoredEvening, StoredSession, StoredSingle } from './storage'

export interface StoredDeal {
  /** The session's seed and the deal's number: unique. */
  id: string
  /** 0 for the unfinished session, else the kept session's number, the oldest 1. */
  session: number
  /** A deal of a real table (spec 029): `session` counts the evenings. */
  entered?: true
  /** A single deal (spec 050); it has no number among the sessions. */
  single?: StoredSingle
  /** The bots: their level, and the agent's temperature in hundredths. */
  level: Level
  temperature: number
  deal: number
  contract: number | null
  /** The user's entry. */
  entry: number
  record: string
  /** A coached session's counts, or null. */
  coached: { stops: number; takenBack: number } | null
  hints: number
  /** When the session was stored last. */
  savedAt: number
}

interface SnapshotRow {
  deal: number
  entries: number[]
  contract: number | null
  record?: string
  hints?: unknown[]
  stops?: unknown[]
  taken_back?: unknown[]
}

/** A session's finished deals, the last first. A snapshot that cannot be read has none. */
function dealsOf(s: Pick<StoredSession, 'id' | 'snapshot' | 'savedAt'> & Partial<Pick<StoredSession, 'level' | 'single'>>, session: number): StoredDeal[] {
  let snapshot: { rows?: SnapshotRow[]; coach?: unknown; temperature?: number | null }
  try {
    snapshot = JSON.parse(s.snapshot) as typeof snapshot
  } catch {
    return []
  }
  return (snapshot.rows ?? [])
    .filter((r) => !!r.record)
    .map((r) => ({
      id: `${s.id}-${r.deal}`,
      session,
      ...(s.single ? { single: s.single } : {}),
      level: s.level ?? 'rules',
      temperature: snapshot.temperature ?? 0,
      deal: r.deal,
      contract: r.contract,
      entry: r.entries[0],
      record: r.record!,
      coached: snapshot.coach ? { stops: r.stops?.length ?? 0, takenBack: r.taken_back?.length ?? 0 } : null,
      hints: r.hints?.length ?? 0,
      savedAt: s.savedAt,
    }))
    .reverse()
}

/** The deals of the finished evenings of the adviser, as `storedDeals`. */
export function eveningDeals(kept: readonly StoredEvening[]): StoredDeal[] {
  const oldestFirst = [...kept].sort((a, b) => a.savedAt - b.savedAt)
  return oldestFirst
    .map((e, i) => dealsOf(e, i + 1).map((d) => ({ ...d, entered: true as const })))
    .reverse()
    .flat()
}

export function storedDeals(kept: readonly StoredSession[], current: StoredSession | undefined): StoredDeal[] {
  const oldestFirst = [...kept].sort((a, b) => a.savedAt - b.savedAt)
  // Single deals stand among the sessions and take no number of theirs.
  let number = 0
  const groups = oldestFirst.map((s) => dealsOf(s, s.single ? 0 : ++number)).reverse()
  if (current && !kept.some((s) => s.id === current.id)) groups.unshift(dealsOf(current, 0))
  return groups.flat()
}
