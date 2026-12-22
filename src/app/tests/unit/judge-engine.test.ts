// Spec 026, criteria 4 and 6 through the real WASM module under Node: the
// requests `judge` and `judgeRecord`, their refusals, and the rules of
// `src/explain/judge.ts` on real deals. The native half, with the bits and
// the information rule, is engine-wasm/tests/judge.rs.
import { afterAll, describe, expect, it } from 'vitest'
import { EngineHost, HostError } from '../../src/engine/host'
import type { RequestBody } from '../../src/engine/protocol'
import type { Explanation, Judgement, TableState } from '../../src/engine/types'
import { dealGrades, stops, verdict } from '../../src/explain/judge'
import { SLOT } from '../../src/game/slots'
import { SHIPPED_SIGNALS } from '../../src/model/shipped'
import { loadModule, modelFile } from './engine-helper'

const SLOW = 120_000
const hosts: EngineHost[] = []
afterAll(() => hosts.forEach((h) => h.dispose()))

function host(model = true): EngineHost {
  const h = new EngineHost(loadModule())
  hosts.push(h)
  if (model) h.setModel(modelFile().bytes, 'tarok-c6', modelFile().sha256, SHIPPED_SIGNALS)
  return h
}
const ask = <T>(h: EngineHost, body: RequestBody) => structuredClone(h.handle({ ...body, id: 1 })) as T

/** Plays the deal; the user takes what `pick` says. Returns the last state and what `judge` said before each act. */
function play(h: EngineHost, seed: string, pick: (e: Explanation) => number[]) {
  let s = ask<TableState>(h, { kind: 'start', seed, level: 'rules' })
  const live: Judgement[] = []
  while (!s.isOver) {
    if (s.toAct !== 0) {
      s = ask<TableState>(h, { kind: 'botStep' })
      continue
    }
    const e = ask<Explanation>(h, { kind: 'explain' })
    const slots = pick(e)
    const before = ask<TableState>(h, { kind: 'state' })
    const j = ask<Judgement>(h, { kind: 'judge', slots })
    expect(ask<TableState>(h, { kind: 'state' })).toEqual(before)
    expect(j.explanation).toEqual({ ...e, taken: j.steps[0].slot })
    live.push(j)
    s = ask<TableState>(h, { kind: 'apply', slots })
  }
  return { s, live }
}
const own = (e: Explanation) => e.discardChain?.map((l) => SLOT.discard(l.card)) ?? [e.choice]

describe('criterion 4: judge', () => {
  it('needs a session, a model, and a legal action', () => {
    const bare = host(false)
    ask(bare, { kind: 'start', seed: '3', level: 'rules' })
    const code = (h: EngineHost, body: RequestBody) => {
      try {
        h.handle({ ...body, id: 1 })
      } catch (err) {
        return (err as HostError).code
      }
      return 'none'
    }
    expect(code(bare, { kind: 'judge', slots: [0] })).toBe('noModel')
    const h = host()
    expect(code(h, { kind: 'judge', slots: [0] })).toBe('noSession')
    let s = ask<TableState>(h, { kind: 'start', seed: '3', level: 'rules' })
    while (s.toAct !== 0) s = ask<TableState>(h, { kind: 'botStep' })
    expect(code(h, { kind: 'judge', slots: [] })).toBe('other')
    expect(code(h, { kind: 'judge', slots: [159] })).toBe('other')
    // Not cut to a legal 16-bit slot.
    expect(code(h, { kind: 'judge', slots: [65536 + s.legal[0]] })).toBe('other')
    expect(code(h, { kind: 'judge', slots: [s.legal[0]] })).toBe('none')
    expect(ask<TableState>(h, { kind: 'state' }).info.hints).toBe(0)
  })
})

describe('criterion 18: the session counts the coach', () => {
  it('once per decision, through a restore and into the row of the deal', () => {
    const h = host()
    let s = ask<TableState>(h, { kind: 'start', seed: '3', level: 'rules', coach: 'strict' })
    expect(s.info).toMatchObject({ coach: 'strict', stops: 0, takenBack: 0 })
    const note = (what: 'stop' | 'takenBack') => (s = ask<TableState>(h, { kind: 'coachNote', what }))
    let k = 0
    while (!s.isOver) {
      if (s.toAct !== 0) {
        expect(() => note('stop')).toThrow()
        s = ask<TableState>(h, { kind: 'botStep' })
        continue
      }
      k++
      if (k <= 3) {
        expect(() => note('takenBack')).toThrow() // nothing was stopped here
        note('stop')
        note('stop')
        if (k === 2) note('takenBack')
        s = ask<TableState>(h, { kind: 'restore', snapshot: s.snapshot })
        note('stop')
        expect(s.info).toMatchObject({ coach: 'strict', stops: k, takenBack: k >= 2 ? 1 : 0 })
      }
      s = ask<TableState>(h, { kind: 'apply', slots: s.legal.slice(0, 1) })
    }
    expect(s.info.rows[0]).toMatchObject({ stops: 3, takenBack: 1 })
    s = ask<TableState>(h, { kind: 'nextDeal' })
    expect(s.info).toMatchObject({ coach: 'strict', stops: 0, takenBack: 0 })
    s = ask<TableState>(h, { kind: 'restore', snapshot: s.snapshot })
    expect(s.info).toMatchObject({ coach: 'strict' })
    expect(s.info.rows[0]).toMatchObject({ stops: 3, takenBack: 1 })
  })

  it('leaves another session as it was', () => {
    const h = host()
    const s = ask<TableState>(h, { kind: 'start', seed: '3', level: 'rules' })
    expect(s.info.coach).toBeNull()
    expect(s.snapshot).not.toMatch(/coach|stops|taken_back/)
    expect(() => ask(h, { kind: 'coachNote', what: 'stop' })).toThrow()
  })
})

describe('criterion 17: the coach answers in time', () => {
  it(
    'judge over a seeded deal, after the warm-up of the turn: p95 at most 500 ms, times 4',
    () => {
      const h = host()
      let s = ask<TableState>(h, { kind: 'start', seed: '12', level: 'rules', coach: 'medium' })
      const times: number[] = []
      while (!s.isOver) {
        if (s.toAct !== 0) {
          s = ask<TableState>(h, { kind: 'botStep' })
          continue
        }
        ask(h, { kind: 'warm' })
        // Judged first, so that no answer of `explain` is there to reuse.
        const n = s.view.phase === 'discard' ? (s.view.packetSize ?? 1) : 1
        const t0 = performance.now()
        ask<Judgement>(h, { kind: 'judge', slots: s.legal.slice(0, n) })
        times.push(performance.now() - t0)
        const slots = own(ask<Explanation>(h, { kind: 'explain' }))
        s = ask<TableState>(h, { kind: 'apply', slots })
      }
      const p95 = times.sort((a, b) => a - b)[Math.ceil(0.95 * times.length) - 1]
      console.info(`judge: ${times.length} decisions, p95 ${p95.toFixed(1)} ms, the longest ${times[times.length - 1].toFixed(1)} ms`)
      expect(4 * p95).toBeLessThanOrEqual(500)
    },
    SLOW,
  )
})

describe('criterion 6: judgeRecord', () => {
  it(
    'equals judge live, and the agent’s own play has no mistake',
    () => {
      const h = host()
      for (const seed of ['11', '12', '14']) {
        const { s, live } = play(h, seed, own)
        const after = ask<Judgement[]>(h, { kind: 'judgeRecord', record: s.result!.record, seat: 0 })
        expect(after).toEqual(live)
        const grades = dealGrades(after)
        expect(grades).toMatchObject({ mistakes: 0, blunders: 0, points: 0, rare: 0, key: [] })
        expect(after.every((j) => !stops(verdict(j), 'strict'))).toBe(true)
      }
    },
    SLOW,
  )

  it(
    'finds the bad moves of a poor player, in under 2 s a deal',
    () => {
      const h = host()
      // The agent's least likely action every time (a discard set: its own);
      // in card play the card that loses most on the redrawn hands.
      const worst = (e: Explanation) => {
        if (e.discardChain) return own(e)
        if (e.play?.cards.length) return [e.play.cards.reduce((a, b) => (b.loss > a.loss ? b : a)).slot]
        return [e.actions.reduce((a, b) => (b.pi < a.pi ? b : a)).slot]
      }
      // Three deals: in card play only a loss that is sure on the redrawn
      // hands counts (spec 040), and one deal can hold one such card.
      let bad = 0
      let rare = 0
      for (const seed of ['12', '17', '18']) {
        const { s, live } = play(h, seed, worst)
        const t0 = performance.now()
        const after = ask<Judgement[]>(h, { kind: 'judgeRecord', record: s.result!.record, seat: 0 })
        const ms = performance.now() - t0
        console.info(`judgeRecord of one deal: ${Math.round(ms)} ms`)
        expect(after).toEqual(live)
        const grades = dealGrades(after)
        bad += grades.mistakes + grades.blunders
        rare += grades.rare
        expect(grades.key.length).toBeGreaterThanOrEqual(1)
        expect(ms).toBeLessThan(2000)
      }
      expect(bad).toBeGreaterThanOrEqual(5)
      expect(rare).toBeLessThanOrEqual(bad)
    },
    SLOW,
  )
})
