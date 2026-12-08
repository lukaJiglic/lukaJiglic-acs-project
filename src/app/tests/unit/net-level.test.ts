// @vitest-environment node
// Spec 022 in the WASM build under Node: criterion 14 (the parity of the
// net level with the native test), 15 (the restore time at the last trick)
// and 19 (the strength line agrees with its files). Needs the module:
// npm run wasm. The parity file is written by the native test
// src/app/engine-wasm/tests/net_level.rs.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'
import { engineVersion, initSync, NetModel, Session } from '../../src/engine/pkg/tarok_wasm.js'
import { decimal, strengthLine, thousands } from '../../src/game/strength'
import { MODEL_PATH, Picker } from './engine-helper'

const APP = join(__dirname, '..', '..')
const ROOT = join(APP, '..', '..')
const golden = JSON.parse(readFileSync(join(APP, 'engine-wasm', 'tests', 'golden', 'net-parity.json'), 'utf8'))
const strength = JSON.parse(readFileSync(join(ROOT, 'models', 'tarok-c1', 'strength.json'), 'utf8'))
const MASK = (1n << 64n) - 1n
const USER = 0

/** The crate's `parity::Digest`: FNV-1a over 16-bit values. */
function digest(vs: number[]): string {
  let h = 0xcbf29ce484222325n
  for (const v of vs) {
    for (const byte of [v & 0xff, (v >> 8) & 0xff]) {
      h ^= BigInt(byte)
      h = (h * 0x100000001b3n) & MASK
    }
  }
  return h.toString(16).padStart(16, '0')
}

let bytes: Uint8Array
let sha: string
let model: NetModel

beforeAll(() => {
  initSync({ module: readFileSync(join(APP, 'src', 'engine', 'pkg', 'tarok_wasm_bg.wasm')) })
  bytes = new Uint8Array(readFileSync(MODEL_PATH))
  sha = createHash('sha256').update(bytes).digest('hex')
  model = new NetModel(bytes)
})

const actions = (s: Session): number[] => JSON.parse(s.snapshot()).current.actions

/** One step of the native test's play_out: the user takes the picker's slot. */
function step(s: Session, pick: Picker): void {
  if (s.toAct() === USER) {
    const legal = s.legal()
    s.apply(legal[pick.index(legal.length)])
  } else {
    s.botStep()
  }
}

describe('spec 022, criterion 14: WASM equals native at the level "net"', () => {
  it('the parity file names this model and this engine', () => {
    expect(golden.model_sha256).toBe(sha)
    expect(golden.engine_version).toBe(engineVersion())
    expect(golden.deals).toHaveLength(200)
  })

  it('200 seeded deals with three net bots give the same actions and entries', () => {
    const t0 = performance.now()
    for (const want of golden.deals) {
      const s = Session.startWithModel(BigInt(want.seed), 'net', model, 'tarok-c1', sha)
      const pick = new Picker(BigInt(want.seed))
      while (!s.isOver()) step(s, pick)
      const got = actions(s)
      expect({ seed: want.seed, actions: digest(got), n_actions: got.length, entries: JSON.parse(s.result()!).entries }).toEqual(
        want,
      )
      s.free()
    }
    console.log(`criterion 14: 200 net deals in Node, ${((performance.now() - t0) / 1000).toFixed(1)} s`)
  }, 300_000)
})

describe('spec 022, criterion 15: a restore at the last trick', () => {
  it('replays the deal with the net bots in at most 2 s', () => {
    const times: number[] = []
    for (const seed of [22_015_001n, 22_015_002n, 22_015_003n]) {
      const s = Session.startWithModel(seed, 'net', model, 'tarok-c1', sha)
      const pick = new Picker(seed)
      // The last snapshot before the deal ends is taken in its last trick.
      let last = s.snapshot()
      while (!s.isOver()) {
        last = s.snapshot()
        step(s, pick)
      }
      const t0 = performance.now()
      const back = Session.restoreWithModel(last, model, 'tarok-c1', sha)
      times.push(performance.now() - t0)
      expect(actions(back)).toEqual(JSON.parse(last).current.actions)
      back.free()
      s.free()
    }
    console.log(`criterion 15: restore at the last trick, ${times.map((t) => t.toFixed(0)).join(', ')} ms`)
    for (const t of times) expect(t).toBeLessThanOrEqual(2000)
  }, 60_000)
})

describe('spec 022, criterion 19: the strength line agrees with its files', () => {
  it('points per deal are h × 50 of the strength file, rounded to one decimal', () => {
    for (const k of ['mean', 'low', 'high'] as const) {
      expect(strength.points_per_deal[k]).toBeCloseTo(strength.h[k] * 50, 9)
    }
    const p = strength.points_per_deal
    const line = strengthLine()
    expect(line).toContain(`${decimal(p.mean, true)} točke na igro proti Pravilom`)
    expect(line).toContain(`(${decimal(p.low)} do ${decimal(p.high)})`)
    expect(line).toContain(`${thousands(strength.deals)} iger`)
    expect(line).toBe('+4,7 točke na igro proti Pravilom (4,4 do 5,0), 10.000 iger · tarok-c1, 5. 12. 2026')
  })

  it('h agrees with the release notes of the model (MODEL.md)', () => {
    const notes = readFileSync(join(ROOT, 'models', 'tarok-c1', 'MODEL.md'), 'utf8')
    const m = notes.match(/Against `rule-v0`, ([\d,]+) deals, seed (\d+): h \+([\d.]+) \(\+([\d.]+) to \+([\d.]+)\)/)
    expect(m).not.toBeNull()
    expect(Number(m![1].replace(/,/g, ''))).toBe(strength.deals)
    expect(Number(m![2])).toBe(strength.seed)
    expect(strength.h.mean).toBeCloseTo(Number(m![3]), 3)
    expect(strength.h.low).toBeCloseTo(Number(m![4]), 3)
    expect(strength.h.high).toBeCloseTo(Number(m![5]), 3)
  })

  // The match file is checked where it exists. Since spec 032 it is an
  // arena summary in src/bots/results, which is tracked; older sources
  // lived with a training run in src/train/runs, which is ignored.
  const match = join(ROOT, strength.source)
  it.skipIf(!existsSync(match))('the match file gives the same h and hash', () => {
    const text = readFileSync(match)
    expect(createHash('sha256').update(text).digest('hex')).toBe(strength.source_sha256)
    const h = JSON.parse(text.toString('utf8')).statistics.h
    for (const k of ['mean', 'low', 'high'] as const) expect(strength.h[k]).toBe(h[k])
  })
})
