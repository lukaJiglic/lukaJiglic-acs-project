// Spec 052: the form of "Računalo" without the engine: what it asks for
// (criterion 4), the points that fill themselves (5) and the sheet it gives.
import { describe, expect, it } from 'vitest'
import {
  announcers,
  asked,
  BONUSES,
  contractsOf,
  freshForm,
  klopPoints,
  mostKontra,
  pointsIn,
  sheetOf,
  totalsOf,
  withChoice,
  type CalculatorForm,
} from '../../src/lib/calculator'
import { DEFAULT_RULES, PRESETS } from '../../src/lib/rules'

const with_ = (over: Partial<CalculatorForm>): CalculatorForm => ({ ...freshForm(), ...over })
const ask = (contract: number, over: Partial<CalculatorForm> = {}, rules = DEFAULT_RULES) => asked(with_({ contract, ...over }), rules)

describe('criterion 4: only what the contract needs', () => {
  it('klop: the four fields and nothing else', () => {
    expect(ask(0)).toEqual({ declarer: false, partner: false, points: false, card: false, won: false, klop: true, bonuses: [], pagatPlayer: false, kontra: false, mond: false })
  })
  it('a partner only where a king is called', () => {
    for (let c = 0; c < 12; c++) expect(ask(c, {}, PRESETS.pagat).partner, String(c)).toBe(c >= 1 && c <= 3)
  })
  it('bonuses in the six contracts for points; kralj ultimo with a called king', () => {
    expect(ask(2).bonuses).toEqual([...BONUSES])
    expect(ask(5).bonuses).toEqual(['trula', 'kralji', 'pagatUltimo', 'valat'])
    for (const c of [7, 8, 9, 10, 11]) expect(ask(c, {}, PRESETS.pagat).bonuses, String(c)).toEqual([])
  })
  it('berač and valat: won or lost; solo brez: the points and the mond', () => {
    for (const c of [7, 9, 10, 11]) expect(ask(c, {}, PRESETS.pagat)).toMatchObject({ won: true, points: false, mond: false, kontra: true })
    expect(ask(8)).toMatchObject({ won: false, points: true, mond: true, kontra: true })
  })
  it('beside a valat nothing but the mond', () => {
    const bonuses = { ...freshForm().bonuses, valat: { side: 'declarers' as const, by: null, kontra: 0 } }
    expect(ask(2, { bonuses })).toMatchObject({ points: false, bonuses: ['valat'], kontra: false, mond: true })
  })
  it('the two contracts of S6 only when it is on, the kontra as far as S18', () => {
    expect(contractsOf(DEFAULT_RULES)).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 11])
    expect(contractsOf(PRESETS.pagat)).toHaveLength(12)
    expect([mostKontra(DEFAULT_RULES), mostKontra(PRESETS.taroknet)]).toEqual([4, 2])
    // One chosen before the rules changed is asked for again.
    expect(sheetOf(with_({ contract: 9, declarer: 0, won: true }), DEFAULT_RULES, [0, 0, 0, 0])).toEqual({ missing: 'contract' })
  })
  it("the pagat's player, when only the player writes it and nobody announced it", () => {
    const pagat = (by: number | null) => ({ bonuses: { ...freshForm().bonuses, pagatUltimo: { side: 'opponents' as const, by, kontra: 0 } } })
    expect(ask(4, pagat(null)).pagatPlayer).toBe(true)
    expect(ask(4, pagat(1)).pagatPlayer).toBe(false)
    expect(ask(4, pagat(null), PRESETS.pagat).pagatPlayer).toBe(false)
  })
})

describe('criterion 5: the points', () => {
  it('the last field of a klop fills itself, also when one is put right', () => {
    expect(klopPoints([20, null, null, 10])).toEqual([20, null, null, 10])
    expect(klopPoints([20, 25, null, 10])).toEqual([20, 25, 15, 10])
    expect(klopPoints([22, 25, null, 10])).toEqual([22, 25, 13, 10])
    expect(klopPoints([30, 40, null, 1])).toEqual([30, 40, 0, 1])
    // 23 1/3 each is written as 23: the fourth has 0 there, and 1 where a trick was that small.
    expect(klopPoints([23, 23, 23, null])).toEqual([23, 23, 23, null])
    expect(klopPoints([24, 23, 23, null])).toEqual([24, 23, 23, 0])
    // Four typed ones stay: each pile is rounded on its own.
    expect(klopPoints([20, 25, 14, 10])).toEqual([20, 25, 14, 10])
  })
  it('a field takes digits up to 70', () => {
    expect(['', 'x', '7', '35', '71', '4 5', '-3', '0'].map(pointsIn)).toEqual([null, null, 7, 35, 70, 45, 3, 0])
  })
  it('the mark of 35 points and a card counts only beside 35', () => {
    const sheet = (points: number) => sheetOf(with_({ contract: 4, declarer: 0, points, onACard: true }), DEFAULT_RULES, [0, 0, 0, 0])
    expect(sheet(35)).toMatchObject({ sheet: { onACard: true } })
    expect(sheet(36)).toMatchObject({ sheet: { onACard: false } })
  })
})

describe('a choice takes back what it makes impossible', () => {
  it('a seat is not its own partner, and alone means none', () => {
    const form = with_({ contract: 1, declarer: 0, partner: 2 })
    expect(withChoice(form, { declarer: 2 }).partner).toBeNull()
    expect(withChoice(form, { alone: true }).partner).toBeNull()
    expect(withChoice(form, { declarer: 1 }).partner).toBe(2)
  })
  it('kralj ultimo is announced by the side with the king', () => {
    const form = with_({ contract: 1, declarer: 0, partner: 2 })
    expect(announcers(form, 'kraljUltimo')).toEqual([0, 2])
    expect(announcers(form, 'trula')).toEqual([0, 1, 2, 3])
    const said = { ...form, bonuses: { ...form.bonuses, kraljUltimo: { side: 'declarers' as const, by: 2, kontra: 1 } } }
    expect(withChoice(said, { partner: 3 }).bonuses.kraljUltimo).toEqual({ side: 'declarers', by: null, kontra: 0 })
    expect(withChoice(said, { points: 40 }).bonuses.kraljUltimo).toEqual({ side: 'declarers', by: 2, kontra: 1 })
  })
})

describe('the sheet', () => {
  it('names the first thing that is missing', () => {
    const missing = (over: Partial<CalculatorForm>) => (sheetOf(with_(over), DEFAULT_RULES, [0, 0, 0, 0]) as { missing?: string }).missing
    expect(missing({})).toBe('contract')
    expect(missing({ contract: 0, klop: [10, 20, null, null] })).toBe('klop')
    expect(missing({ contract: 0, klop: [23, 23, 23, null] })).toBe('klopLast')
    expect(missing({ contract: 1 })).toBe('declarer')
    expect(missing({ contract: 1, declarer: 0 })).toBe('partner')
    expect(missing({ contract: 1, declarer: 0, alone: true })).toBe('points')
    expect(missing({ contract: 7, declarer: 0 })).toBe('won')
    expect(missing({ contract: 1, declarer: 0, alone: true, points: 40 })).toBeUndefined()
  })
  it('leaves out what the form no longer shows', () => {
    const bonuses = { ...freshForm().bonuses, trula: { side: 'declarers' as const, by: 1, kontra: 2 } }
    const got = sheetOf(with_({ contract: 7, declarer: 3, partner: 1, points: 50, won: false, bonuses, kontra: 1, mond: 2 }), DEFAULT_RULES, [1, 0, 0, 0])
    expect(got).toMatchObject({ sheet: { partner: null, points: null, won: false, trula: { by: null, side: null }, kontra: [1, 0, 0, 0, 0, 0], mond: null, radelci: [1, 0, 0, 0] } })
  })
})

it('the totals of the record', () => {
  const row = (entries: number[]) => ({ contract: 1, declarer: 0, entries, before: [0, 0, 0, 0] })
  expect(totalsOf([])).toEqual([0, 0, 0, 0])
  expect(totalsOf([row([35, 0, 35, 0]), row([0, -20, 0, 50])])).toEqual([35, -20, 35, 50])
})
