// @vitest-environment node
// Criterion 48: on 500 seeded deals in Node, every line of the deal result
// is one of the engine's score parts and the lines of a seat add up to its
// entry. Criterion 51: klop and valat results.
import { describe, expect, it } from 'vitest'
import { lineSum, resultLines } from '../../src/game/result'
import type { DealResult } from '../../src/engine/types'
import { loadModule, Picker } from './engine-helper'

describe('criterion 48: the result lines against the engine', () => {
  it('500 deals, both levels', () => {
    const { Session } = loadModule()
    let klop = 0
    let valat = 0
    for (let i = 0; i < 500; i++) {
      const s = new Session(BigInt(700 + i), i % 2 ? 'random' : 'rules')
      const pick = new Picker(BigInt(i))
      while (!s.isOver()) {
        if (s.toAct() === 0) {
          const legal = s.legal()
          s.apply(legal[pick.index(legal.length)])
        } else s.botStep()
      }
      const r: DealResult = JSON.parse(s.result()!)
      for (let seat = 0; seat < 4; seat++) {
        const lines = resultLines(r, seat)
        expect(lineSum(lines), `deal ${i} seat ${seat}`).toBe(r.entries[seat])
        // The entry is the engine's sum of the parts but the radelc part.
        expect(r.parts[seat].slice(0, 9).reduce((a, b) => a + b, 0)).toBe(r.entries[seat])
        for (const l of lines) expect(r.parts[seat]).toContain(l.value)
      }
      if (r.contract === 0) {
        klop++
        for (let seat = 0; seat < 4; seat++) {
          expect(resultLines(r, seat).every((l) => l.key === 'result.klop')).toBe(true)
        }
      }
      if (r.parts.some((p) => p[6] !== 0)) {
        valat++
        // Criterion 51: a valat scores nothing else but a lost mond (D125).
        for (let seat = 0; seat < 4; seat++) {
          expect(resultLines(r, seat).every((l) => l.key.startsWith('result.valat') || l.key === 'result.mondfang')).toBe(true)
        }
      }
      s.free()
    }
    expect(klop + valat).toBeGreaterThan(0)
  })
})
