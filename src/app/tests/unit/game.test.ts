// The pure game helpers of the table (criteria 34, 37, 40, 41, 43, 48, 51).
import { describe, expect, it } from 'vitest'
import { cardLabel, isTarok, sortHand, suitOf } from '../../src/game/cards'
import { slotGroup, slotLabel, SLOT } from '../../src/game/slots'
import { POSITION, positionOf } from '../../src/game/seats'
import { lastSay } from '../../src/game/bubbles'
import { resultLines } from '../../src/game/result'
import type { DealResult, UserView } from '../../src/engine/types'

describe('cards', () => {
  it('taroks are 0 to 21, suits follow in srce, karo, pik, križ', () => {
    expect(isTarok(0)).toBe(true)
    expect(isTarok(21)).toBe(true)
    expect(isTarok(22)).toBe(false)
    expect([22, 30, 38, 46, 53].map(suitOf)).toEqual([0, 1, 2, 3, 3])
  })

  it('labels each card in Slovenian', () => {
    expect(cardLabel(0)).toBe('tarok I')
    expect(cardLabel(20)).toBe('tarok XXI')
    expect(cardLabel(21)).toBe('škis')
    expect(cardLabel(29)).toBe('srce kralj')
    expect(cardLabel(25)).toBe('srce 1')
    expect(cardLabel(41)).toBe('pik 10')
    expect(cardLabel(50)).toBe('križ fant')
  })

  it('criterion 37: two rows, taroks above and suits below, sorted high to low', () => {
    const { taroks, suits } = sortHand([22, 5, 53, 21, 0, 29, 38, 30])
    expect(taroks).toEqual([21, 5, 0])
    expect(suits).toEqual([29, 22, 30, 38, 53])
  })
})

describe('slots (docs/encoding.md section 5)', () => {
  it('groups the slots by kind', () => {
    expect(slotGroup(0)).toBe('bid')
    expect(slotGroup(12)).toBe('bid')
    expect(slotGroup(13)).toBe('king')
    expect(slotGroup(17)).toBe('packet')
    expect(slotGroup(23)).toBe('discard')
    expect(slotGroup(77)).toBe('announce')
    expect(slotGroup(82)).toBe('kontra')
    expect(slotGroup(88)).toBe('done')
    expect(slotGroup(90)).toBe('play')
    expect(SLOT.play(53)).toBe(143)
    expect(SLOT.discard(0)).toBe(23)
  })

  it('labels bids, kings and announcements', () => {
    expect(slotLabel(0)).toBe('Naprej')
    expect(slotLabel(1)).toBe('Klop')
    expect(slotLabel(2)).toBe('Tri')
    expect(slotLabel(8)).toBe('Berač')
    expect(slotLabel(9)).toBe('Solo brez')
    expect(slotLabel(12)).toBe('Valat')
    expect(slotLabel(15)).toBe('pikov kralj')
    expect(slotLabel(77)).toBe('Trula')
    expect(slotLabel(80)).toBe('Pagat ultimo')
    expect(slotLabel(88)).toBe('Brez napovedi')
  })

  it('labels kontra by its level and target', () => {
    expect(slotLabel(82, 0)).toBe('Kontra · igra')
    expect(slotLabel(82, 1)).toBe('Re · igra')
    expect(slotLabel(83, 2)).toBe('Sub · trula')
    expect(slotLabel(86, 3)).toBe('Mort · pagat ultimo')
  })
})

describe('criterion 34: seats', () => {
  it('user at the bottom, then left, top, right in order of play (D91)', () => {
    expect(POSITION).toEqual(['bottom', 'left', 'top', 'right'])
    expect([0, 1, 2, 3].map(positionOf)).toEqual(['bottom', 'left', 'top', 'right'])
  })
})

function view(events: UserView['events']): UserView {
  return { events } as UserView
}

describe('criterion 36: the last bid or announcement as a bubble', () => {
  it('takes the seat\'s last call', () => {
    const v = view([
      { kind: 'start', seat: null, trick: 0, position: 0, value: null },
      { kind: 'pass', seat: 1, trick: 0, position: 0, value: null },
      { kind: 'bid', seat: 2, trick: 0, position: 0, value: 1 },
      { kind: 'bid', seat: 2, trick: 0, position: 0, value: 2 },
      { kind: 'announce', seat: 3, trick: 0, position: 0, value: 0 },
      { kind: 'kontra', seat: 1, trick: 0, position: 0, value: 0 },
    ])
    expect(lastSay(v, 1)).toBe('Kontra · igra')
    expect(lastSay(v, 2)).toBe('Dve')
    expect(lastSay(v, 3)).toBe('Trula')
    expect(lastSay(v, 0)).toBeNull()
  })

  it('a second kontra on the same target is "Re"', () => {
    const v = view([
      { kind: 'kontra', seat: 1, trick: 0, position: 0, value: 0 },
      { kind: 'kontra', seat: 2, trick: 0, position: 0, value: 0 },
    ])
    expect(lastSay(v, 2)).toBe('Re · igra')
  })
})

function result(partial: Partial<DealResult>): DealResult {
  const zero = () => [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
  return {
    entries: [0, 0, 0, 0],
    parts: [zero(), zero(), zero(), zero()],
    radelciBefore: [0, 0, 0, 0],
    radelciAfter: [0, 0, 0, 0],
    declarerPoints: 0,
    opponentsPoints: 0,
    declarerWon: false,
    wonOnACard: false,
    contract: 1,
    declarer: 0,
    partner: 2,
    announced: [null, null, null, null, null],
    kontra: [0, 0, 0, 0, 0, 0],
    record: '{}',
    doubled: [false, false, false, false],
    ...partial,
  }
}

describe('criterion 48: the lines of a seat add up to its entry', () => {
  it('a normal contract with a silent trula and a mondfang', () => {
    const r = result({
      entries: [35, -20, 35, 0],
      parts: [
        [10, 15, 10, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, -20, 0, 0],
        [10, 15, 10, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
      ],
    })
    const lines = resultLines(r, 0)
    expect(lines.map((l) => l.key)).toEqual(['result.game', 'result.difference', 'result.trula.silent'])
    expect(lines.reduce((a, l) => a + l.value, 0)).toBe(35)
    expect(resultLines(r, 1).map((l) => [l.key, l.value])).toEqual([['result.mondfang', -20]])
  })

  it('an announced bonus says so; the radelc part is not a line', () => {
    const r = result({
      entries: [40, 0, 0, 0],
      parts: [[0, 0, 40, 0, 0, 0, 0, 0, 0, 70], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
      announced: [0, null, null, null, null],
    })
    expect(resultLines(r, 0).map((l) => l.key)).toEqual(['result.trula.announced'])
  })

  it('criterion 51: klop gives each seat its klop line', () => {
    const r = result({
      contract: 0,
      declarer: null,
      entries: [-70, 70, -15, -35],
      parts: [[0, 0, 0, 0, 0, 0, 0, 0, -70, 0], [0, 0, 0, 0, 0, 0, 0, 0, 70, 0], [0, 0, 0, 0, 0, 0, 0, 0, -15, 0], [0, 0, 0, 0, 0, 0, 0, 0, -35, 0]],
    })
    for (let s = 0; s < 4; s++) {
      expect(resultLines(r, s)).toEqual([{ key: 'result.klop', value: r.entries[s] }])
    }
  })
})

describe('criterion 38: the hand fits at 360 x 800', () => {
  it('a row of 12 cards in the 344 px hand keeps a strip of at least 26 px and fits', async () => {
    const { handLayout } = await import('../../src/game/cards')
    for (let n = 1; n <= 12; n++) {
      const { cardW, step } = handLayout(344, n)
      expect(step).toBeGreaterThanOrEqual(26)
      expect(cardW + (n - 1) * step).toBeLessThanOrEqual(344)
    }
    // The index lies in the card's left 35% (criterion 15), inside the strip.
    expect(handLayout(344, 12).cardW * 0.35).toBeLessThanOrEqual(26)
  })
})
