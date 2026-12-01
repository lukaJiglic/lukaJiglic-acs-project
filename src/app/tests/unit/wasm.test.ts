// @vitest-environment node
// The WASM build under Node (spec 019, criteria 3, 7, 8, 9, 11). Needs the
// module: npm run wasm. The golden file is written by the native test
// src/app/engine-wasm/tests/golden.rs; both sides make the same choices.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'
import { engineVersion, initSync, RawGame, Session, Table } from '../../src/engine/pkg/tarok_wasm.js'

const APP = join(__dirname, '..', '..')
const golden = JSON.parse(readFileSync(join(APP, 'engine-wasm', 'tests', 'golden', 'parity.json'), 'utf8'))
const MASK = (1n << 64n) - 1n
const GAMMA = 0x9e3779b97f4a7c15n

/** SplitMix64's output function, as `seeds::mix` in the crate. */
function mix(z: bigint): bigint {
  z = (z + GAMMA) & MASK
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK
  return z ^ (z >> 31n)
}

/** The crate's `seeds::deal_seed`. */
function dealSeed(sessionSeed: bigint, deal: bigint): bigint {
  return mix(mix(sessionSeed ^ 0xdea15eed00190001n) ^ ((deal + 0x0019000000000002n) & MASK))
}

/** The crate's `parity::Picker`. */
class Picker {
  constructor(private state: bigint) {}
  index(n: number): number {
    const out = mix(this.state)
    this.state = (this.state + GAMMA) & MASK
    return Number(out % BigInt(n))
  }
}

/** The crate's `parity::Digest`: FNV-1a over 16-bit values. */
class Digest {
  private h = 0xcbf29ce484222325n
  push(v: number): void {
    for (const byte of [v & 0xff, (v >> 8) & 0xff]) {
      this.h ^= BigInt(byte)
      this.h = (this.h * 0x100000001b3n) & MASK
    }
  }
  extend(vs: ArrayLike<number>): void {
    for (let i = 0; i < vs.length; i++) this.push(vs[i])
  }
  hex(): string {
    return this.h.toString(16).padStart(16, '0')
  }
}

const BIDDING = 'bidding'

beforeAll(() => {
  initSync({ module: readFileSync(join(APP, 'src', 'engine', 'pkg', 'tarok_wasm_bg.wasm')) })
})

describe('criterion 8: parity of the rules', () => {
  it('the module is the engine of the golden file', () => {
    expect(engineVersion()).toBe(golden.engine_version)
  })

  it('1,000 deals with seeded random choices at all four seats', () => {
    expect(golden.rules).toHaveLength(1000)
    for (let i = 0; i < 1000; i++) {
      const g = golden.rules[i]
      const seed = (BigInt(i) * 0x9e3779b9n + 17n) & MASK
      const radelci = [i % 3 === 0 ? 1 : 0, i % 5 === 0 ? 1 : 0, 0, i % 7 === 0 ? 2 : 0]
      expect([seed.toString(), i % 4, radelci]).toEqual([String(g.seed), g.dealer, g.radelci])
      const game = new RawGame(seed, i % 4, Uint8Array.from(radelci))
      const pick = new Picker(seed ^ 0xa5a5n)
      const legalD = new Digest()
      const chosenD = new Digest()
      let decisions = 0
      while (!game.isOver()) {
        const legal = Array.from(game.legal())
        legalD.extend(legal)
        legalD.push(0xffff)
        // The same steering as golden.rs: klop deals, low-contract deals.
        const phase = game.phase()
        let pool = legal
        if (i % 4 === 0 && phase === BIDDING && legal.some((x) => x <= 1)) pool = legal.filter((x) => x <= 1)
        else if (i % 4 === 1 && (phase === BIDDING || phase === 'contractChoice') && legal.some((x) => x <= 4))
          pool = legal.filter((x) => x <= 4)
        else if (i % 4 === 1 && phase === 'announcements' && legal.includes(88)) pool = [88]
        const slot = pool[pick.index(pool.length)]
        chosenD.push(slot)
        game.apply(slot)
        decisions++
      }
      const got = {
        legal: legalD.hex(),
        chosen: chosenD.hex(),
        decisions,
        entries: Array.from(game.entries()!),
        parts: Array.from(game.parts()!),
      }
      expect(got, `rule deal ${i}`).toEqual({
        legal: g.legal,
        chosen: g.chosen,
        decisions: g.decisions,
        entries: g.entries,
        parts: g.parts,
      })
      game.free()
    }
  })

  for (const level of ['rules', 'random']) {
    it(`200 deals with the ${level} bots at three seats (criterion 7: the same bot actions)`, () => {
      const deals = golden.bots.filter((b: { level: string }) => b.level === level)
      expect(deals).toHaveLength(200)
      for (let i = 0; i < 200; i++) {
        const g = deals[i]
        const sessionSeed = 5000n + BigInt(i)
        const table = new Table(sessionSeed, BigInt(1 + (i % 3)), i % 4, new Uint8Array(4), [level, level, level])
        const pick = new Picker(sessionSeed)
        const legalD = new Digest()
        while (!table.isOver()) {
          if (table.toAct() === 0) {
            const legal = Array.from(table.legal())
            legalD.extend(legal)
            legalD.push(0xffff)
            table.apply(legal[pick.index(legal.length)])
          } else {
            table.botStep()
          }
        }
        const actions = table.actions()
        const actionsD = new Digest()
        actionsD.extend(actions)
        const result = JSON.parse(table.result()!)
        expect(
          { actions: actionsD.hex(), legal: legalD.hex(), n: actions.length, entries: result.entries },
          `${level} deal ${i}`,
        ).toEqual({ actions: g.actions, legal: g.legal, n: g.n_actions, entries: g.entries })
        table.free()
      }
    })
  }
})

describe('criterion 3: slots across the boundary', () => {
  it('an illegal slot throws and changes nothing', () => {
    // Seed with dealer 2: the user speaks first.
    const t = new Table(8n, 1n, 2, new Uint8Array(4), ['rules', 'rules', 'rules'])
    const before = t.view()
    const legal = Array.from(t.legal())
    const illegal = [200, 159, 90, 23].filter((s) => !legal.includes(s))
    for (const s of illegal) {
      expect(() => t.apply(s)).toThrow(/illegal slot/)
      expect(t.view()).toBe(before)
    }
    expect(Array.from(t.actions())).toEqual([])
  })

  it('a number the boundary would cut down is refused, not wrapped', () => {
    const t = new Table(8n, 1n, 2, new Uint8Array(4), ['rules', 'rules', 'rules'])
    const before = t.view()
    for (const s of [65536, 65536 + legalFirst(t), -1, 1.5, NaN, Infinity]) {
      expect(() => t.apply(s), String(s)).toThrow(/illegal slot/)
    }
    expect(t.view()).toBe(before)
    expect(() => new Table(8n, 1n, 258, new Uint8Array(4), ['rules', 'rules', 'rules'])).toThrow(/illegal seat/)
    expect(() => new RawGame(1n, 4, new Uint8Array(4))).toThrow(/illegal seat/)
  })

  it('an ended session refuses actions', () => {
    const s = new Session(9n, 'rules')
    s.end()
    expect(() => s.botStep()).toThrow(/ended/)
    expect(() => s.apply(0)).toThrow(/ended/)
  })
})

/** The first legal slot of a table, so 65536 + it would wrap onto a legal slot. */
function legalFirst(t: Table): number {
  return t.legal()[0]
}

describe('criterion 9: the game record from the module', () => {
  it('carries the engine version and the deal seed', () => {
    const s = new Session(123n, 'rules')
    const pick = new Picker(1n)
    while (!s.isOver()) {
      if (s.toAct() === 0) {
        const legal = Array.from(s.legal())
        s.apply(legal[pick.index(legal.length)])
      } else s.botStep()
    }
    const record = JSON.parse(JSON.parse(s.result()!).record)
    expect(record.engine_version).toBe(engineVersion())
    const actions = JSON.parse(s.snapshot()).current.actions
    expect(record.decisions.map((d: { chosen: number }) => d.chosen)).toEqual(actions)
    expect(record.seed).toBe(dealSeed(123n, 1n).toString())
  })
})

describe('criterion 11: measurements (reported, no threshold)', () => {
  it('rule-bot decisions and whole deals in Node', () => {
    const steps: number[] = []
    const deals: number[] = []
    for (let i = 0; i < 1000; i++) {
      const t0 = performance.now()
      const t = new Table(BigInt(90000 + i), 1n, i % 4, new Uint8Array(4), ['rules', 'rules', 'rules'])
      const pick = new Picker(BigInt(i))
      while (!t.isOver()) {
        if (t.toAct() === 0) {
          const legal = Array.from(t.legal())
          t.apply(legal[pick.index(legal.length)])
        } else {
          const a = performance.now()
          t.botStep()
          steps.push(performance.now() - a)
        }
      }
      deals.push(performance.now() - t0)
      t.free()
    }
    const q = (xs: number[], p: number) => [...xs].sort((a, b) => a - b)[Math.floor(p * (xs.length - 1))]
    const report = {
      botDecisions: steps.length,
      decisionMedianMs: q(steps, 0.5),
      decisionMaxMs: Math.max(...steps),
      dealMedianMs: q(deals, 0.5),
      dealMaxMs: Math.max(...deals),
    }
    console.log('criterion 11:', JSON.stringify(report))
    expect(steps.length).toBeGreaterThan(10000)
  })
})
