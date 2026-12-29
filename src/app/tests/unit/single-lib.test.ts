// Spec 050: the address of a deal (criteria 4 to 6), the days of "Igra
// dneva" (7 and 9), the start of a what-if deal (10 and 12), and the file of
// "Uvozi zapise" (15).
import { describe, expect, it } from 'vitest'
import { DEFAULT_RULES, PRESETS, rulesText } from '../../src/lib/rules'
import { dayIn, dayKey, dayNumber, lastDays, readShare, sharedOfRecord, shareQuery, whatIfDeal, type SharedDeal } from '../../src/lib/single'
import { newSessions, readRecords } from '../../src/lib/records'
import type { StoredSession } from '../../src/lib/storage'

const DEAL: SharedDeal = { cards: '18446744073709551615', dealer: 3, radelci: [0, 1, 12, 2], rules: PRESETS.majority }

describe('criterion 4: the address of a deal', () => {
  it('holds the cards, the dealer, the radelci and the rules, and comes back', () => {
    const query = shareQuery(DEAL)
    expect([...new URLSearchParams(query).keys()].sort()).toEqual(['deli', 'karte', 'pravila', 'radelci'])
    expect(readShare(query)).toEqual(DEAL)
    expect(readShare(shareQuery({ ...DEAL, rules: DEFAULT_RULES }))).toEqual({ ...DEAL, rules: DEFAULT_RULES })
  })

  const record = {
    record_version: 1,
    seed: '4711',
    dealer: 2,
    radelci: [1, 0, 0, 0],
    toggles: PRESETS.pagat,
    decisions: [
      { seat: 3, chosen: 0 },
      { seat: 0, chosen: 1 },
      { seat: 0, chosen: 23 },
      { seat: 0, chosen: 24 },
      { seat: 1, chosen: 88 },
    ],
    entries: [-40, 0, 0, 0],
  }

  it('is made from the record of a deal, without a move', () => {
    const shared = sharedOfRecord(JSON.stringify(record))
    expect(shared).toEqual({ cards: '4711', dealer: 2, radelci: [1, 0, 0, 0], rules: PRESETS.pagat })
  })

  it('criterion 6: a deal entered at a real table and an unreadable record have none', () => {
    expect(sharedOfRecord(JSON.stringify({ ...record, entered: { seat: 0 } }))).toBeNull()
    expect(sharedOfRecord('{')).toBeNull()
    expect(sharedOfRecord('{}')).toBeNull()
  })

  it('a record from before S41 has the side write pagat ultimo', () => {
    const old = Object.fromEntries(Object.entries(DEFAULT_RULES).filter(([id]) => id !== 'S41'))
    expect(sharedOfRecord(JSON.stringify({ ...record, toggles: old }))!.rules).toEqual({ ...DEFAULT_RULES, S41: 'a' })
  })

  it('criterion 10: the deal of "Igraj od tu" has every earlier move and the bots of that deal', () => {
    const at = (k: number) => whatIfDeal(JSON.stringify(record), k, 'net', 50)
    expect(at(1)).toEqual({ cards: '4711', dealer: 2, radelci: [1, 0, 0, 0], rules: rulesText(PRESETS.pagat), level: 'net', temperature: 50, moves: [0] })
    // A discard is one decision over several steps: it starts with the first card.
    expect(at(2)!.moves).toEqual([0, 1])
    expect(at(3)!.moves).toEqual([0, 1])
  })

  it('criterion 12: not at another seat, not past the end, not for a deal of a real table', () => {
    for (const k of [0, 4, 5, -1]) expect(whatIfDeal(JSON.stringify(record), k, 'net', 0), String(k)).toBeNull()
    expect(whatIfDeal(JSON.stringify({ ...record, entered: { seat: 0 } }), 1, 'net', 0)).toBeNull()
  })
})

describe('criterion 5: a bad address', () => {
  it('starts nothing', () => {
    const good = new URLSearchParams(shareQuery(DEAL))
    const bad: [string, string | null][] = [
      ['karte', null],
      ['karte', '18446744073709551616'],
      ['karte', '-1'],
      ['karte', '1e3'],
      ['karte', '007'],
      ['deli', '4'],
      ['deli', ''],
      ['deli', null],
      ['radelci', '0-1-2'],
      ['radelci', '0-1-2-x'],
      ['radelci', '0-1-2-256'],
      ['radelci', null],
      ['pravila', 'x'],
      ['pravila', null],
    ]
    for (const [name, value] of bad) {
      const q = new URLSearchParams(good)
      if (value === null) q.delete(name)
      else q.set(name, value)
      expect(readShare(q.toString()), `${name}=${value}`).toBeNull()
    }
    expect(readShare('')).toBeNull()
  })
})

describe('criteria 7 and 9: days', () => {
  it('the day is the local one', () => {
    expect(dayKey(new Date(2027, 0, 1, 0, 0, 1))).toBe('2027-01-01')
    expect(dayKey(new Date(2026, 11, 31, 23, 59))).toBe('2026-12-31')
    expect(dayNumber('2027-01-11')).toBe(20270111)
  })

  it('the last seven days, today first, over the turn of the year and the clock change', () => {
    expect(lastDays(new Date(2027, 0, 3, 12), 7)).toEqual(['2027-01-03', '2027-01-02', '2027-01-01', '2026-12-31', '2026-12-30', '2026-12-29', '2026-12-28'])
    expect(lastDays(new Date(2027, 2, 29, 0, 30), 3)).toEqual(['2027-03-29', '2027-03-28', '2027-03-27'])
  })

  it('an address may name one of these days; any other is today', () => {
    const now = new Date(2027, 0, 3, 12)
    expect(dayIn('dan=2026-12-30', now)).toBe('2026-12-30')
    for (const q of ['', 'dan=2027-01-04', 'dan=2026-12-01', 'dan=x']) expect(dayIn(q, now), q).toBe('2027-01-03')
  })
})

describe('criterion 15: the file of "Izvozi zapise iger" read back', () => {
  const row = { deal: 1, entries: [10, 0, 0, 0], contract: 2, record: '{"seed":"1"}' }
  const session = (id: string, status: StoredSession['status'] = 'finished'): StoredSession => ({
    id,
    status,
    engineVersion: '0.5.1',
    level: 'rules',
    snapshot: JSON.stringify({ seed: id, level: 'rules', rows: [row] }),
    deal: 1,
    score: 10,
    savedAt: 5,
  })
  const file = (sessions: unknown) => JSON.stringify({ format: 'tarok-trener-zapisi-iger', formatVersion: 1, appVersion: '1', engineVersion: '1', exportedAt: 'x', sessions })

  it('gives its sessions; only those not here are new, and an unfinished one comes as closed', () => {
    const read = readRecords(file([session('1'), session('2', 'open'), session('3')]))!
    expect(read.map((s) => s.id)).toEqual(['1', '2', '3'])
    expect(newSessions(read, ['1'])).toEqual([session('2', 'closed'), session('3')])
    expect(newSessions(read, ['1', '2', '3'])).toEqual([])
  })

  it('the same session twice in one file counts once', () => {
    expect(newSessions(readRecords(file([session('1'), session('1')]))!, [])).toHaveLength(1)
  })

  it('a broken or foreign file gives nothing', () => {
    const bad = (change: object) => file([session('1'), { ...session('2'), ...change }])
    for (const text of [
      '',
      '{',
      'null',
      '[]',
      '{"sessions":[]}',
      JSON.stringify({ format: 'drugo', formatVersion: 1, sessions: [] }),
      JSON.stringify({ format: 'tarok-trener-zapisi-iger', formatVersion: 2, sessions: [] }),
      file(null),
      file([null]),
      bad({ id: 4 }),
      bad({ status: 'x' }),
      bad({ level: 'x' }),
      bad({ snapshot: '{' }),
      bad({ snapshot: 'null' }),
      bad({ snapshot: '{"rows":[{"deal":1,"entries":[1,2,3],"contract":2}]}' }),
      bad({ snapshot: '{"rows":[{"deal":1,"entries":[1,2,3,4],"contract":77}]}' }),
      bad({ savedAt: 'x' }),
      bad({ deal: null }),
    ])
      expect(readRecords(text), text.slice(0, 120)).toBeNull()
  })

  it('takes over no field that a session does not have', () => {
    const read = readRecords(file([{ ...session('1'), extra: 1 }]))!
    expect(read).toEqual([session('1')])
  })
})
