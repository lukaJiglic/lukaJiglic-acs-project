// "Izvozi zapise iger" (spec 033, criterion 10; D258): one JSON file with
// the sessions the app keeps, each as stored. A session's snapshot holds
// the game record (D59) of each finished deal. The file is read by
// src/bots/src/bin/user_games.rs, which checks the format name.
import type { Level } from '../stores/table'
import type { Status, StoredSession, StoredSingle } from './storage'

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

const isObject = (x: unknown): x is Record<string, unknown> => typeof x === 'object' && x !== null && !Array.isArray(x)
const isWhole = (x: unknown): x is number => typeof x === 'number' && Number.isSafeInteger(x)

/** A finished deal's row in a snapshot, as far as the app shows it. */
function isRow(x: unknown): boolean {
  if (!isObject(x) || !isWhole(x.deal)) return false
  const contract = x.contract ?? null
  return (
    Array.isArray(x.entries) &&
    x.entries.length === 4 &&
    x.entries.every(isWhole) &&
    (contract === null || (isWhole(contract) && contract >= 0 && contract <= 11)) &&
    (x.record === undefined || typeof x.record === 'string')
  )
}

function isSnapshot(text: unknown): text is string {
  if (typeof text !== 'string') return false
  try {
    const s: unknown = JSON.parse(text)
    return isObject(s) && (s.rows === undefined || (Array.isArray(s.rows) && s.rows.every(isRow)))
  } catch {
    return false
  }
}

const STATUSES: Status[] = ['open', 'finished', 'closed']
const LEVELS: Level[] = ['random', 'rules', 'net']

/** The mark of a single deal (spec 050), if it is one the app writes. */
function singleOf(x: unknown): StoredSingle | undefined {
  if (!isObject(x) || typeof x.key !== 'string' || (x.kind !== 'shared' && x.kind !== 'daily')) return undefined
  const day = typeof x.day === 'string' && /^\d{4}-\d\d-\d\d$/.test(x.day) ? x.day : undefined
  return { kind: x.kind, key: x.key, ...(day ? { day } : {}) }
}

/** One session of a file, only with the fields it may have; null for a broken one. */
function readSession(x: unknown): StoredSession | null {
  if (!isObject(x)) return null
  const { id, status, engineVersion, level, snapshot, deal, score, savedAt } = x
  if (typeof id !== 'string' || !id || typeof engineVersion !== 'string' || !isSnapshot(snapshot)) return null
  if (!STATUSES.includes(status as Status) || !LEVELS.includes(level as Level)) return null
  if (!isWhole(deal) || !isWhole(score) || !isWhole(savedAt)) return null
  const single = singleOf(x.single)
  return { id, status: status as Status, engineVersion, level: level as Level, snapshot, deal, score, savedAt, ...(single ? { single } : {}) }
}

/**
 * "Uvozi zapise" (spec 050, criterion 15): the sessions of a file that
 * "Izvozi zapise iger" wrote. Null if the file or any session in it cannot
 * be read: then nothing is taken over.
 */
export function readRecords(text: string): StoredSession[] | null {
  let file: unknown
  try {
    file = JSON.parse(text)
  } catch {
    return null
  }
  if (!isObject(file) || file.format !== RECORDS_FORMAT || file.formatVersion !== 1 || !Array.isArray(file.sessions)) return null
  const sessions = file.sessions.map(readSession)
  return sessions.every((s) => s !== null) ? sessions : null
}

/**
 * The sessions that are not here yet. An unfinished one comes as closed: the
 * session under way on this device stays the only one to go on with.
 */
export function newSessions(read: readonly StoredSession[], here: readonly string[]): StoredSession[] {
  const seen = new Set(here)
  return read
    .filter((s) => !seen.has(s.id) && seen.add(s.id))
    .map((s) => (s.status === 'open' ? { ...s, status: 'closed' } : s))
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
