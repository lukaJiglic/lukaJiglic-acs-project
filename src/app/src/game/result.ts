// The lines of a deal result (criterion 48; SC-05). Every number is one
// of the engine's score parts; the lines of a seat add up to its entry.
// The radelc part is for training only and is not a line (D117 B).
import type { Key } from '../i18n'
import type { DealResult } from '../engine/types'

export interface Line {
  key: Key
  value: number
}

const BONUS_KEYS = ['trula', 'kralji', 'kraljUltimo', 'pagatUltimo', 'valat'] as const

export function resultLines(r: DealResult, seat: number): Line[] {
  const p = r.parts[seat]
  const lines: Line[] = []
  const add = (key: Key, value: number) => {
    if (value !== 0) lines.push({ key, value })
  }
  add('result.game', p[0])
  add('result.difference', p[1])
  BONUS_KEYS.forEach((name, b) => {
    const how = r.announced[b] !== null ? 'announced' : 'silent'
    add(`result.${name}.${how}` as Key, p[2 + b])
  })
  add('result.mondfang', p[7])
  add('result.klop', p[8])
  return lines
}

/** The sum of the lines, which equals the engine's entry. */
export const lineSum = (lines: Line[]): number => lines.reduce((a, l) => a + l.value, 0)

/** The multiplier of a kontra level: kontra ×2, re ×4, sub ×8, mort ×16. */
export const kontraFactor = (level: number): number => 2 ** level
