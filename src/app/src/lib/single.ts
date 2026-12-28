// Single deals (spec 050): the address of a deal, the days of "Igra dneva"
// and the start of "Igraj od tu". No engine and no storage here.
import type { SingleDeal } from '../engine/types'
import { slotGroup } from '../game/slots'
import { cleanValues, rulesText, type RuleValues } from './rules'
import { readRulesCode, rulesCode } from './rules-code'

/** What an address holds: the deal before its first move, no name. */
export interface SharedDeal {
  /** The seed of the cards, a decimal string of 64 bits. */
  cards: string
  dealer: number
  radelci: number[]
  rules: RuleValues
}

/** The parts of a game record read here (src/engine/src/record.rs). */
interface RecordParts {
  seed: string
  dealer: number
  radelci: number[]
  toggles: Record<string, string>
  decisions: { seat: number; chosen: number }[]
}

const MAX_SEED = 1n << 64n
const isSeed = (s: unknown): s is string => typeof s === 'string' && /^(0|[1-9]\d{0,19})$/.test(s) && BigInt(s) < MAX_SEED
const isDealer = (n: unknown): n is number => typeof n === 'number' && Number.isInteger(n) && n >= 0 && n <= 3
const isRadelci = (r: unknown): r is number[] => Array.isArray(r) && r.length === 4 && r.every((n) => Number.isInteger(n) && n >= 0 && n <= 255)

export function shareQuery(d: SharedDeal): string {
  return new URLSearchParams({ karte: d.cards, deli: String(d.dealer), radelci: d.radelci.join('-'), pravila: rulesCode(d.rules) }).toString()
}

/** The deal of an address, or null for one that is not whole. */
export function readShare(query: string): SharedDeal | null {
  const q = new URLSearchParams(query)
  const cards = q.get('karte')
  const dealer = q.get('deli') ?? ''
  const radelci = q.get('radelci') ?? ''
  const rules = readRulesCode(q.get('pravila') ?? '')
  if (!isSeed(cards) || !/^[0-3]$/.test(dealer) || !/^\d{1,3}(-\d{1,3}){3}$/.test(radelci) || 'error' in rules) return null
  const counts = radelci.split('-').map(Number)
  return isRadelci(counts) ? { cards, dealer: Number(dealer), radelci: counts, rules: rules.values } : null
}

/** A dealt record; null for one entered at a real table, whose cards are not all known. */
function readRecord(record: string): RecordParts | null {
  try {
    const r = JSON.parse(record) as RecordParts & { entered?: unknown }
    return !r.entered && isSeed(r.seed) && isDealer(r.dealer) && isRadelci(r.radelci ?? [0, 0, 0, 0]) && Array.isArray(r.decisions) ? r : null
  } catch {
    return null
  }
}

const shared = (r: RecordParts): SharedDeal => ({
  cards: r.seed,
  dealer: r.dealer,
  radelci: r.radelci ?? [0, 0, 0, 0],
  // Before S41 the side wrote pagat ultimo (spec 041, criterion 5).
  rules: cleanValues({ S41: 'a', ...r.toggles }),
})

/** "Deli igro" (criteria 4 and 6). */
export function sharedOfRecord(record: string): SharedDeal | null {
  const r = readRecord(record)
  return r && shared(r)
}

/** The single deal of an address, for a level. */
export function dealOf(d: SharedDeal, level: SingleDeal['level'], temperature: number): SingleDeal {
  return { cards: d.cards, dealer: d.dealer, radelci: [...d.radelci], rules: rulesText(d.rules), level, temperature }
}

/**
 * "Igraj od tu" at decision `decision` (criterion 10): every earlier move as
 * it was. The discard is one decision over several steps, so any of its cards
 * goes back to the first. Null at another seat's decision (reading 3).
 */
export function whatIfDeal(record: string, decision: number, level: SingleDeal['level'], temperature: number): SingleDeal | null {
  const r = readRecord(record)
  if (!r || r.decisions[decision]?.seat !== 0) return null
  const ownDiscard = (k: number) => r.decisions[k]?.seat === 0 && slotGroup(r.decisions[k].chosen) === 'discard'
  let at = decision
  while (ownDiscard(at) && ownDiscard(at - 1)) at--
  return { ...dealOf(shared(r), level, temperature), moves: r.decisions.slice(0, at).map((d) => d.chosen) }
}

/** The local day as YYYY-MM-DD (criterion 7). */
export function dayKey(at: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`
}

/** The day as the engine's number YYYYMMDD. */
export const dayNumber = (day: string): number => Number(day.replaceAll('-', ''))

/** "11. 1. 2027". */
export const dayText = (day: string): string => day.split('-').reverse().map(Number).join('. ')

/** `n` days up to `now`, the latest first. By the calendar, not by 24 hours. */
export function lastDays(now: Date, n: number): string[] {
  return Array.from({ length: n }, (_, k) => dayKey(new Date(now.getFullYear(), now.getMonth(), now.getDate() - k)))
}

/** How many days "Igra dneva" lists, today with them (criterion 9). */
export const DAYS = 7

/** The day of `#/igra-dneva?dan=…`; today for any that is not listed. */
export function dayIn(query: string, now: Date): string {
  const day = new URLSearchParams(query).get('dan')
  const days = lastDays(now, DAYS)
  return day && days.includes(day) ? day : days[0]
}
