// The finished deals of the stored sessions, for "Pregledi" (spec 026,
// criterion 23). Newest first: the unfinished session, then the kept ones
// by the time they were stored; inside a session the last deal first.
import type { StoredSession } from './storage'

export interface StoredDeal {
  /** The session's seed and the deal's number: unique. */
  id: string
  /** 0 for the unfinished session, else the kept session's number, the oldest 1. */
  session: number
  deal: number
  contract: number | null
  /** The user's entry. */
  entry: number
  record: string
  /** A coached session's counts, or null. */
  coached: { stops: number; takenBack: number } | null
  hints: number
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
function dealsOf(s: StoredSession, session: number): StoredDeal[] {
  let snapshot: { rows?: SnapshotRow[]; coach?: unknown }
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
      deal: r.deal,
      contract: r.contract,
      entry: r.entries[0],
      record: r.record!,
      coached: snapshot.coach ? { stops: r.stops?.length ?? 0, takenBack: r.taken_back?.length ?? 0 } : null,
      hints: r.hints?.length ?? 0,
    }))
    .reverse()
}

export function storedDeals(kept: readonly StoredSession[], current: StoredSession | undefined): StoredDeal[] {
  const oldestFirst = [...kept].sort((a, b) => a.savedAt - b.savedAt)
  const groups = oldestFirst.map((s, i) => dealsOf(s, i + 1)).reverse()
  if (current && !kept.some((s) => s.id === current.id)) groups.unshift(dealsOf(current, 0))
  return groups.flat()
}
