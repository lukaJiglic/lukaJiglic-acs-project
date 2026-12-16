// @vitest-environment node
// The deal that the browser test of spec 029 taps in (tests/e2e/adviser-deal.json)
// is a true deal of this engine. Written anew with WRITE=1. Also criterion 6:
// the time of one entry through the module.
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { EngineHost } from '../../src/engine/host'
import type { AdviserAnswer, AdviserEntry, AdviserState } from '../../src/engine/types'
import type { RequestBody } from '../../src/engine/protocol'
import { loadModule } from './engine-helper'
import { realDeal, type RealDeal } from './real-table'

const FILE = join(__dirname, '..', 'e2e', 'adviser-deal.json')
const ask = <T>(h: EngineHost, body: RequestBody) => h.handle({ ...body, id: 1 }) as T

function enter(deal: RealDeal, times: number[] = []) {
  const host = new EngineHost(loadModule())
  ask(host, { kind: 'adviserStart', dealer: deal.dealer, radelci: deal.radelci })
  let s = ask<AdviserState>(host, { kind: 'adviserHand', cards: deal.hand })
  const steps: AdviserEntry[][] = []
  while (s.turn.kind !== 'over') {
    const entries = deal.next(s.turn)
    const t0 = performance.now()
    const a = ask<AdviserAnswer>(host, { kind: 'adviserEnter', entries })
    times.push((performance.now() - t0) / entries.length)
    expect(a.refusal, JSON.stringify(entries)).toBeNull()
    s = a.state
    steps.push(entries)
  }
  expect(s.result!.entries).toEqual(deal.review.result.entries)
  host.dispose()
  return steps
}

it('the browser test’s deal is a true one', () => {
  for (let seed = 1; seed < 3000; seed++) {
    const deal = realDeal(seed, 2)
    const r = deal.review.result
    // An ordinary deal: the learner's drawn moves made no wild announcement.
    if (r.kontra.some((k) => k) || r.announced.some((a) => a !== null) || Math.abs(r.entries[0]) > 100) continue
    if (r.declarer !== 0 || r.contract! < 1 || r.contract! > 3 || r.partner === null || deal.review.tricks.length !== 12) continue
    const out = { dealer: deal.dealer, hand: deal.hand, entries: r.entries, steps: enter(deal) }
    if (process.env.WRITE) writeFileSync(FILE, `${JSON.stringify(out)}\n`)
    expect(JSON.parse(readFileSync(FILE, 'utf8'))).toEqual(out)
    return
  }
  throw new Error('no such deal')
})

describe('criterion 6: the time of one entry', () => {
  it('is at most 100 ms at p95, times 4, over 100 deals', () => {
    const times: number[] = []
    for (let seed = 1; seed <= 100; seed++) enter(realDeal(seed, seed % 4), times)
    times.sort((a, b) => a - b)
    const p95 = times[Math.floor(0.95 * times.length)]
    console.log(`adviser entry: n ${times.length}, p50 ${times[times.length >> 1].toFixed(2)} ms, p95 ${p95.toFixed(2)} ms, most ${times[times.length - 1].toFixed(1)} ms`)
    expect(p95 * 4).toBeLessThanOrEqual(100)
  }, 120_000)
})
