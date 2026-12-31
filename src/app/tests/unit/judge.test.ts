// Spec 026, criteria 8, 9, 21 and 22: the coach's rule and the grades, on
// both sides of every border, on hand-made judgements.
import { describe, expect, it } from 'vitest'
import type { ExplainedAction, Explanation, JudgedStep, Judgement } from '../../src/engine/types'
import { dealGrades, DEFAULT_STRICTNESS, stops, verdict, type Strictness } from '../../src/explain/judge'
import { SLOT } from '../../src/game/slots'

const act = (slot: number): ExplainedAction => ({ slot, pi: 0.3, q: 0, choosable: true })

function judgement(phase: Explanation['phase'], steps: Partial<JudgedStep>[], over: Partial<Judgement> = {}, decision = 10): Judgement {
  const full = steps.map((s, i) => ({ slot: 100 + i, pi: 0.2, q: 0, choosable: true, choice: 140, choiceQ: 0, against: null, ...s }))
  return {
    explanation: {
      decision,
      phase,
      seat: 0,
      level: 'user',
      declarer: 0,
      contract: 2,
      kontra: [0, 0, 0, 0, 0, 0],
      actions: [...full.map((s) => act(s.slot)), act(140), act(141)],
      choice: full[0].choice,
      play: null,
      discardChain: null,
      value: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
      partner: { raw: [0, 0, 0, 0], p: [0.25, 0.25, 0.25, 0.25], possible: [] },
      role: 'declarer',
      teammate: { kind: 'notFixed' },
      sides: [null, null, null, null],
      facts: { taroksOut: 0, pagat: 'out', mond: 'out', skis: 'out' },
      taken: full[0].slot,
    },
    steps: full,
    ownSet: null,
    sameLater: false,
    ...over,
  }
}
/**
 * One action that loses `gap` points: by the agent's estimate, in card play
 * on the redrawn hands (spec 040), where the estimate says the opposite.
 */
function loses(gap: number, phase: Explanation['phase'] = 'bidding', pi = 0.2, decision = 10, error = 0): Judgement {
  if (phase !== 'play') return judgement(phase, [{ pi, q: -gap }], {}, decision)
  const j = judgement(phase, [{ pi, q: gap }], {}, decision)
  const cards = [
    { slot: 100, loss: gap, error, better: 4, worse: 20 },
    { slot: 140, loss: 0, error: 0, better: 0, worse: 0 },
    { slot: 141, loss: 1, error: 1, better: 8, worse: 9 },
  ]
  j.explanation.play = { decider: 'network', network: 140, draws: 32, pool: 0, guessed: false, better: 0, worse: 0, cards }
  return j
}
const stopped = (j: Judgement, s: Strictness = DEFAULT_STRICTNESS) => stops(verdict(j), s)

describe('spec 047: a discard judged on the dealt hands', () => {
  const lay = (card: number, loss: number, error = 1, pi = 0.2) => {
    const slot = SLOT.discard(card)
    return { slot, pi, q: 50, choice: SLOT.discard(1), against: { slot, loss, error, better: 1, worse: 2 } }
  }
  const set = (...steps: Partial<JudgedStep>[]) => verdict(judgement('discard', steps, { ownSet: [1, 2] }))

  it('sums the sure losses of the cards that the agent keeps, whatever the network estimates', () => {
    expect(set(lay(3, 7), lay(4, 8))).toMatchObject({ kind: 'other', gap: 15, grade: 'mistake', points: 15, rare: false })
    // Not sure from two standard errors on.
    expect(set(lay(3, 7), lay(4, 8, 4))).toMatchObject({ gap: 7, grade: 'inaccuracy' })
    expect(set(lay(3, -2), lay(4, 1))).toMatchObject({ gap: 0, grade: 'best', points: null })
  })

  it('charges nothing for a card that the agent lays away too, and calls no move rare', () => {
    expect(set(lay(2, 30, 1, 0.001), lay(3, 4))).toMatchObject({ gap: 4, rare: false, grade: 'good' })
  })

  it('a talon pick is judged on its hands as a card is', () => {
    const j = loses(7, 'play')
    j.explanation.phase = 'talonPick'
    expect(verdict(j)).toMatchObject({ gap: 7, points: 7, grade: 'inaccuracy' })
  })
})

describe('criterion 9: the coach', () => {
  it('stops from the threshold on, the threshold included', () => {
    expect(DEFAULT_STRICTNESS).toBe('medium')
    for (const [s, at] of [['mild', 13], ['medium', 9], ['strict', 6]] as const)
      for (const phase of ['bidding', 'kingCall', 'talonPick', 'announcements', 'play'] as const) {
        expect(stopped(loses(at, phase), s), `${s} ${phase}`).toBe(true)
        expect(stopped(loses(at - 0.01, phase), s), `${s} ${phase}`).toBe(false)
      }
  })

  it('never stops the agent’s own move, whatever its policy', () => {
    const same = judgement('play', [{ slot: 140, choice: 140, pi: 0.004, q: -50 }])
    expect(verdict(same)).toMatchObject({ kind: 'same', grade: 'best', points: null, rare: false })
    expect(stopped(same, 'strict')).toBe(false)
  })

  it('counts a negative gap as 0', () => {
    expect(verdict(loses(-12))).toMatchObject({ gap: 0, grade: 'best', points: null })
    expect(stopped(loses(-12), 'strict')).toBe(false)
  })

  it('stops a rare move before the first card, at 1% no more', () => {
    for (const phase of ['bidding', 'discard'] as const) {
      expect(stopped(loses(0, phase, 0.00999), 'mild')).toBe(true)
      expect(stopped(loses(0, phase, 0.01), 'strict')).toBe(false)
      expect(verdict(loses(30, phase, 0.00999)).points).toBeNull()
      expect(verdict(loses(30, phase, 0.01)).points).toBe(30)
    }
  })

  it('in card play asks the redrawn hands, not the policy (spec 040)', () => {
    expect(verdict(loses(0, 'play', 0.001))).toMatchObject({ rare: false, gap: 0, grade: 'best' })
    expect(stopped(loses(0, 'play', 0.001), 'strict')).toBe(false)
    expect(stopped(loses(30, 'play', 0.9), 'mild')).toBe(true)
  })

  it('in card play counts a loss that is not sure as none: two standard errors', () => {
    expect(verdict(loses(30, 'play', 0.2, 10, 14.9)).gap).toBe(30)
    expect(verdict(loses(30, 'play', 0.2, 10, 15))).toMatchObject({ gap: 0, grade: 'best' })
    expect(stopped(loses(30, 'play', 0.2, 10, 15), 'strict')).toBe(false)
  })

  it('without a draw says nothing against a card', () => {
    const j = loses(30, 'play')
    Object.assign(j.explanation.play!, { draws: 0, cards: [] })
    expect(verdict(j)).toMatchObject({ kind: 'other', gap: 0, grade: null, points: null })
    expect(stopped(j, 'strict')).toBe(false)
  })

  it('never stops a forced move', () => {
    const j = loses(40)
    j.explanation.actions = j.explanation.actions.slice(0, 1)
    expect(verdict(j)).toMatchObject({ kind: 'forced', grade: null })
    expect(stopped(j, 'strict')).toBe(false)
  })

  it('does not judge an action the agent was not trained on', () => {
    const j = judgement('announcements', [{ slot: 89, pi: 0, q: -60, choosable: false }])
    expect(verdict(j)).toMatchObject({ kind: 'unjudged', grade: null, points: null })
    expect(stopped(j, 'strict')).toBe(false)
  })

  it('takes an announcement the agent makes later for the same move', () => {
    const j = judgement('announcements', [{ slot: 78, pi: 0.002, q: -20 }], { sameLater: true })
    expect(verdict(j)).toMatchObject({ kind: 'same', grade: 'best' })
    expect(stopped(j, 'strict')).toBe(false)
    expect(stopped({ ...j, sameLater: false }, 'mild')).toBe(true)
  })
})

describe('criterion 9: a discard is one set', () => {
  const set = (cards: number[], gaps: number[], pis = cards.map(() => 0.2)) =>
    judgement(
      'discard',
      cards.map((c, i) => ({ slot: SLOT.discard(c), q: -gaps[i], pi: pis[i] })),
      { ownSet: [23, 31, 40] },
    )

  it('is the agent’s move in any order', () => {
    const j = set([40, 23, 31], [5, 5, 5], [0.001, 0.2, 0.2])
    expect(verdict(j)).toMatchObject({ kind: 'same', grade: 'best' })
    expect(stopped(j, 'strict')).toBe(false)
  })

  it('with one other card adds up the gaps of its cards', () => {
    const j = set([23, 31, 41], [2, 3, 4.5])
    expect(verdict(j)).toMatchObject({ kind: 'other', rare: false, gap: 9.5, grade: 'inaccuracy', points: 10 })
    expect(stopped(j)).toBe(true)
    expect(verdict(set([23, 31, 41], [-8, 3, 4])).gap).toBe(7)
  })

  it('is rare if one of its cards is', () => {
    const j = set([23, 31, 41], [0, 0, 1], [0.3, 0.3, 0.004])
    expect(verdict(j)).toMatchObject({ rare: true, grade: 'mistake', points: null })
    expect(stopped(j, 'mild')).toBe(true)
  })

  it('is not forced when fewer cards than steps are legal now (S14 b: the taroks open later)', () => {
    const j = set([23, 31, 41], [2, 3, 4.5])
    j.explanation.actions = j.explanation.actions.slice(0, 1)
    expect(verdict(j).kind).not.toBe('forced')
  })

  it('is forced when no card is left over', () => {
    const j = set([23, 31, 41], [9, 9, 9])
    j.explanation.actions = j.explanation.actions.slice(0, 3)
    expect(verdict(j).kind).toBe('forced')
  })
})

describe('criterion 9: the grades', () => {
  it('change at 3, 6, 11 and 22 points', () => {
    const grade = (gap: number) => verdict(loses(gap)).grade
    expect([0, 2.99, 3, 5.99, 6, 10.99, 11, 21.99, 22, 90].map(grade)).toEqual([
      'best', 'best', 'good', 'good', 'inaccuracy', 'inaccuracy', 'mistake', 'mistake', 'blunder', 'blunder',
    ])
  })

  it('make a rare move at least a mistake', () => {
    expect(verdict(loses(0, 'bidding', 0.001)).grade).toBe('mistake')
    expect(verdict(loses(22, 'bidding', 0.001)).grade).toBe('blunder')
  })

  it('show no points in card play, only the word (D318)', () => {
    expect(verdict(loses(5.9, 'play'))).toMatchObject({ grade: 'good', points: null })
    expect(verdict(loses(6, 'play'))).toMatchObject({ grade: 'inaccuracy', points: null })
    expect(verdict(loses(30, 'play'))).toMatchObject({ grade: 'blunder', points: null })
    expect(verdict(loses(5.9, 'talonPick'))).toMatchObject({ grade: 'good', points: 6 })
  })
})

describe('criteria 21 and 22: the whole deal', () => {
  const deal = dealGrades([
    loses(4, 'bidding', 0.2, 1),
    loses(0, 'kingCall', 0.001, 5),
    loses(12, 'talonPick', 0.2, 8),
    loses(30, 'play', 0.2, 20),
    loses(40, 'play', 0.002, 24),
    loses(1, 'play', 0.2, 28),
    loses(13.4, 'play', 0.2, 32),
  ])

  it('counts mistakes, blunders, points and rare moves', () => {
    expect(deal).toMatchObject({ mistakes: 3, blunders: 2, points: 4 + 12, rare: 1 })
    expect(deal.list).toHaveLength(7)
  })

  it('puts rare moves before the first card first, then the largest losses', () => {
    expect(deal.key.map((g) => g.decision)).toEqual([5, 24, 20])
    const early = dealGrades([loses(60, 'bidding', 0.2, 1), ...[2, 3, 4, 5].map((d) => loses(0, 'discard', 0.001, d))])
    expect(early.key.map((g) => g.decision)).toEqual([2, 3, 4])
  })

  it('has no key moment without a loss, and leaves forced moves out', () => {
    const forced = loses(50, 'play', 0.2, 3)
    forced.explanation.actions = forced.explanation.actions.slice(0, 1)
    expect(dealGrades([loses(2), forced])).toMatchObject({ key: [], points: 0, mistakes: 0 })
    expect(dealGrades([loses(2), forced]).list).toHaveLength(1)
  })
})
