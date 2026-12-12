// "Izvozi zapise iger" (spec 033, criterion 10; D258): one JSON file with
// the sessions the app keeps, each as stored. A session's snapshot holds
// the game record (D59) of each finished deal. The file is read by
// src/bots/src/bin/user_games.rs, which checks the format name.
import type { StoredSession } from './storage'

export const RECORDS_FORMAT = 'tarok-trener-zapisi-iger'

export interface RecordsFile {
  format: typeof RECORDS_FORMAT
  formatVersion: 1
  appVersion: string
  engineVersion: string
  /** ISO 8601, UTC. */
  exportedAt: string
  /** The kept sessions, then the unfinished one. */
  sessions: StoredSession[]
}

export interface RecordsMeta {
  appVersion: string
  engineVersion: string
  at: Date
}

/** The file: the kept sessions, then the unfinished one if it is not kept already. */
export function recordsFile(kept: StoredSession[], current: StoredSession | undefined, meta: RecordsMeta): RecordsFile {
  const sessions = [...kept]
  if (current && !kept.some((s) => s.id === current.id)) sessions.push(current)
  return {
    format: RECORDS_FORMAT,
    formatVersion: 1,
    appVersion: meta.appVersion,
    engineVersion: meta.engineVersion,
    exportedAt: meta.at.toISOString(),
    sessions,
  }
}

/** tarok-zapisi-iger-YYYY-MM-DD.json, by the local date. */
export function recordsFileName(at: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0')
  return `tarok-zapisi-iger-${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}.json`
}

/** How long the file's object URL stays valid after the click. */
export const REVOKE_AFTER_MS = 40_000

/** Saves the file through a download link. */
export function downloadRecords(file: RecordsFile, at: Date): void {
  const blob = new Blob([JSON.stringify(file)], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = recordsFileName(at)
  a.click()
  // Later, not at once: Safari on iOS reads the file after the click.
  setTimeout(() => URL.revokeObjectURL(url), REVOKE_AFTER_MS)
}
