// The evenings of the adviser in "Pregledi" (spec 029).
import { expect, it } from 'vitest'
import { eveningDeals } from '../../src/lib/deals'
import type { StoredEvening } from '../../src/lib/storage'

const evening = (id: string, savedAt: number, deals: number[]): StoredEvening => ({
  id,
  status: 'finished',
  engineVersion: '0',
  snapshot: JSON.stringify({ rows: deals.map((deal) => ({ deal, entries: [deal, 0, 0, 0], contract: 1, record: `${id}${deal}` })) }),
  names: ['', '', ''],
  intent: null,
  fix: null,
  savedAt,
})

it('the newest evening first, its last deal first; the oldest evening is number 1', () => {
  const list = eveningDeals([evening('b', 20, [1]), evening('a', 10, [1, 2])])
  expect(list.map((d) => [d.record, d.session, d.savedAt, d.entered])).toEqual([
    ['b1', 2, 20, true],
    ['a2', 1, 10, true],
    ['a1', 1, 10, true],
  ])
})
