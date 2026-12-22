// A counted noun follows the Slovenian number: 1 karta, 2 karti, 3 and 4
// karte, then kart; the last two digits decide (101 karta).
import { describe, expect, it } from 'vitest'
import { tn } from '../../src/i18n'

describe('counted nouns', () => {
  const rows: [number, string, string, string][] = [
    [0, '0 kart', '0 štihov', 'Založi 0 kart.'],
    [1, '1 karta', '1 štih', 'Založi 1 karto.'],
    [2, '2 karti', '2 štiha', 'Založi 2 karti.'],
    [3, '3 karte', '3 štihi', 'Založi 3 karte.'],
    [4, '4 karte', '4 štihi', 'Založi 4 karte.'],
    [5, '5 kart', '5 štihov', 'Založi 5 kart.'],
    [12, '12 kart', '12 štihov', 'Založi 12 kart.'],
    [101, '101 karta', '101 štih', 'Založi 101 karto.'],
    [102, '102 karti', '102 štiha', 'Založi 102 karti.'],
  ]

  it.each(rows)('%i: cards left, tricks taken and the discard', (n, cards, tricks, discard) => {
    expect(tn('table.cardsLeft', n)).toBe(cards)
    expect(tn('table.tricksTaken', n)).toBe(tricks)
    expect(tn('table.discard', n)).toBe(discard)
  })
})

describe('the number of moves beside the move time', () => {
  const rows: [number, string][] = [[1, '1 poteza'], [2, '2 potezi'], [3, '3 poteze'], [4, '4 poteze'], [5, '5 potez'], [101, '101 poteza']]

  it.each(rows)('%i', (n, moves) => {
    expect(tn('about.moveTimeValue', n, { last: 40, median: 50, p95: 95 })).toBe(`zadnja 40 ms · mediana 50 ms · p95 95 ms (${moves})`)
  })
})
