// Spec 051, the pure parts: which decisions are puzzles and in which order
// (criteria 1 and 4), and the numbers of "Napredek" (criteria 9 to 11).
import { describe, expect, it } from 'vitest'
import type { Grade } from '../../src/explain/judge'
import { GRADES_VERSION, type StoredGrade, type StoredGrades } from '../../src/explain/stored-grades'
import type { StoredDeal } from '../../src/lib/deals'
import { blockName, FEW_DEALS, progressOf, puzzlesOf, type PuzzleMarks } from '../../src/lib/study'

const record = JSON.stringify({ seed: '1', dealer: 0, radelci: [0, 0, 0, 0], toggles: {}, decisions: [] })
const deal = (id: string, entry = 0, more: Partial<StoredDeal> = {}): StoredDeal => ({
  id, session: 1, level: 'net', temperature: 0, deal: 1, contract: 1, entry, record, coached: null, hints: 0, savedAt: 1, ...more,
})
const g = (decision: number, grade: Grade | null, gap = 0, phase = 'play', rare = false): StoredGrade => ({ decision, phase, slots: [100], grade, rare, gap })
const of = (...list: StoredGrade[]): StoredGrades => ({ version: GRADES_VERSION, model: 'x', list })
const none: PuzzleMarks = { solved: [], later: [] }

describe('puzzles', () => {
  const deals = [deal('b'), deal('a')]
  const grades = {
    a: of(g(3, 'mistake', 12), g(5, 'best'), g(7, 'blunder', 40), g(9, 'inaccuracy', 8)),
    b: of(g(1, 'mistake', 14, 'bidding'), g(4, 'mistake', 2, 'bidding', true), g(6, null)),
  }

  it('reading 1: mistakes, gross mistakes and rare moves; the largest loss first', () => {
    expect(puzzlesOf(deals, grades, none).map((p) => p.key)).toEqual(['a#7', 'b#1', 'a#3', 'b#4'])
  })

  it('criterion 4: a solved one is gone, tried ones stand at the end in the order they were tried', () => {
    expect(puzzlesOf(deals, grades, { solved: ['b#1'], later: ['a#7', 'a#3'] }).map((p) => p.key)).toEqual(['b#4', 'a#7', 'a#3'])
  })

  it('a deal without grades, one of the adviser and one with unknown cards give none', () => {
    const entered = JSON.stringify({ ...(JSON.parse(record) as object), entered: { unseen: [] } })
    const list = [deal('x'), deal('a', 0, { entered: true }), deal('b', 0, { record: entered })]
    expect(puzzlesOf(list, grades, none)).toEqual([])
    expect(puzzlesOf([deal('a')], { a: null }, none)).toEqual([])
  })
})

describe('progress', () => {
  it('no deals: no numbers', () => {
    expect(progressOf([], {})).toMatchObject({ deals: 0, graded: 0, mean: null, mistakes: null, blunders: null, blocks: [], few: true })
  })

  it('counts deals against bots only, newest first in, blocks of ten oldest first', () => {
    // 25 deals, d24 the newest; the entry is the number, the mistakes 1 per even deal.
    const deals = Array.from({ length: 25 }, (_, i) => deal(`d${24 - i}`, 24 - i))
    const grades = Object.fromEntries(
      deals.map((d) => [d.id, d.entry % 2 ? of(g(1, 'best')) : of(g(1, 'mistake', 12, 'bidding'), g(20, 'blunder', 30))]),
    )
    const p = progressOf([deal('v', 500, { entered: true }), ...deals], grades)
    expect(p.deals).toBe(25)
    expect(p.graded).toBe(25)
    expect(p.mean).toBe(12)
    expect(p.mistakes).toBeCloseTo(13 / 25)
    expect(p.blunders).toBeCloseTo(13 / 25)
    expect(p.few).toBe(false)
    expect(p.blocks.map((b) => [b.from, b.to, b.mean])).toEqual([[1, 10, 4.5], [11, 20, 14.5], [21, 25, 22]])
    expect(p.blocks.map((b) => b.mistakes)).toEqual([0.5, 0.5, 0.6])
    expect(p.blocks.map(blockName)).toEqual(['1–10', '11–20', '21–25'])
    expect(blockName({ from: 1, to: 1 })).toBe('1')
  })

  it('the phases add up to the whole; the parts of the talon are one', () => {
    const list = ['bidding', 'contractChoice', 'kingCall', 'talonPick', 'discard', 'announcements', 'play'].map((phase, k) => g(k, 'mistake', 12, phase))
    const p = progressOf([deal('a'), deal('b')], { a: of(...list, g(30, 'blunder', 30)), b: of() })
    expect(p.phases).toEqual([
      { phase: 'bidding', mistakes: 1, blunders: 0 },
      { phase: 'talon', mistakes: 1.5, blunders: 0 },
      { phase: 'announcements', mistakes: 0.5, blunders: 0 },
      { phase: 'play', mistakes: 0.5, blunders: 0.5 },
    ])
    expect(p.phases.reduce((n, x) => n + x.mistakes, 0)).toBe(p.mistakes)
  })

  it('what is not graded yet counts in the entries, not in the mistakes', () => {
    const p = progressOf([deal('a', 10), deal('b', 30)], { b: of(g(1, 'mistake', 12)) })
    expect(p).toMatchObject({ deals: 2, graded: 1, mean: 20, mistakes: 1 })
    expect(p.blocks[0]).toMatchObject({ graded: 1, mistakes: 1, mean: 20 })
  })

  it('criterion 10: under 20 deals the numbers say little', () => {
    const many = (n: number) => Array.from({ length: n }, (_, i) => deal(`d${i}`))
    expect(FEW_DEALS).toBe(20)
    expect(progressOf(many(19), {}).few).toBe(true)
    expect(progressOf(many(20), {}).few).toBe(false)
  })
})
