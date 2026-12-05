// @vitest-environment node
// The forward pass in the WASM build under Node (spec 020, criteria 28 to 33). Needs the
// module (npm run wasm) and a golden folder: TAROK_GOLDEN_DIR with one subfolder per
// network (model-f32/f16, golden, native-f32/f16 .safetensors) and games.json, written by
// `python -m tarok_train.golden` and `net_golden --native-out` (forward.yml). Without the
// folder the tests are skipped and say so; with TAROK_REQUIRE_GOLDEN=1 they fail.
import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'
import { initSync, NetModel, RawGame } from '../../src/engine/pkg/tarok_wasm.js'

const APP = join(__dirname, '..', '..')
const DIR = process.env.TAROK_GOLDEN_DIR ?? ''
const REQUIRED = process.env.TAROK_REQUIRE_GOLDEN === '1'
const HAVE = DIR !== '' && existsSync(DIR)
if (!HAVE && REQUIRED) throw new Error('TAROK_GOLDEN_DIR is not set and TAROK_REQUIRE_GOLDEN=1')
if (!HAVE) console.log('skipped: TAROK_GOLDEN_DIR is not set (spec 020 forward tests)')

const OUT = { logits: [0, 160], q: [160, 320], value: [320, 330], partner: [330, 334], cards: [334, 550] } as const
const N_TOKENS = 128 * 5
const N_STATE = 1382
const N_ACTIONS = 160

type Typed = Float32Array | Int16Array | Int32Array | Uint8Array | Uint16Array

/** The metadata of a safetensors file. */
function metadataOf(path: string): Record<string, string> {
  const buf = readFileSync(path)
  const len = Number(buf.readBigUInt64LE(0))
  return (JSON.parse(buf.subarray(8, 8 + len).toString('utf8')).__metadata__ ?? {}) as Record<string, string>
}

/** A safetensors file (spec 020, criterion 2). */
function readSafetensors(path: string): Record<string, { shape: number[]; data: Typed }> {
  const buf = readFileSync(path)
  const len = Number(buf.readBigUInt64LE(0))
  const header = JSON.parse(buf.subarray(8, 8 + len).toString('utf8')) as Record<string, { dtype: string; shape: number[]; data_offsets: [number, number] }>
  const out: Record<string, { shape: number[]; data: Typed }> = {}
  for (const [name, e] of Object.entries(header)) {
    if (name === '__metadata__') continue
    const [s, t] = e.data_offsets as [number, number]
    const bytes = new Uint8Array(buf.subarray(8 + len + s, 8 + len + t)) // a copy: aligned
    const ctor = { F32: Float32Array, F16: Uint16Array, I32: Int32Array, I16: Int16Array, U8: Uint8Array }[e.dtype as string]
    if (!ctor) throw new Error(`${name}: dtype ${e.dtype}`)
    out[name] = { shape: e.shape, data: new ctor(bytes.buffer, 0, bytes.byteLength / ctor.BYTES_PER_ELEMENT) }
  }
  return out
}

const networks = HAVE ? readdirSync(DIR).filter((d) => existsSync(join(DIR, d, 'golden.safetensors'))) : []

beforeAll(() => {
  initSync({ module: readFileSync(join(APP, 'src', 'engine', 'pkg', 'tarok_wasm_bg.wasm')) })
})

function wasmOutputs(model: NetModel, g: ReturnType<typeof readSafetensors>, i: number): Float32Array {
  const tokens = (g.tokens.data as Int16Array).subarray(i * N_TOKENS, (i + 1) * N_TOKENS)
  const n = (g.n_tokens.data as Int32Array)[i]
  const state = (g.state.data as Float32Array).subarray(i * N_STATE, (i + 1) * N_STATE)
  const mask = (g.mask.data as Uint8Array).subarray(i * N_ACTIONS, (i + 1) * N_ACTIONS)
  return new Float32Array(model.prefix(tokens, n, state, mask))
}

describe.skipIf(!HAVE)('criteria 31 and 32: WASM against native and PyTorch on the golden states', () => {
  for (const kind of networks) {
    for (const dtype of ['f16', 'f32'] as const) {
      it(`${kind}, ${dtype} file`, () => {
        const model = new NetModel(readFileSync(join(DIR, kind, `model-${dtype}.safetensors`)))
        const g = readSafetensors(join(DIR, kind, 'golden.safetensors'))
        // D186: strict limits for a seeded random network, release limits for a trained one.
        const release = metadataOf(join(DIR, kind, 'golden.safetensors')).limits === 'release'
        const native = readSafetensors(join(DIR, kind, `native-${dtype}.safetensors`))
        const states = (g.n_tokens.data as Int32Array).length
        const worst: Record<string, number> = {}
        const worst32: Record<string, number> = {}
        const relative: Record<string, number> = {}
        let unequal = 0
        let sameAction = 0
        for (let i = 0; i < states; i++) {
          const w = wasmOutputs(model, g, i)
          const ref32Logits = (g['ref32.logits'].data as Float32Array).subarray(i * N_ACTIONS, (i + 1) * N_ACTIONS)
          if (argmax(w.subarray(0, N_ACTIONS)) === argmax(ref32Logits)) sameAction++
          for (const [name, [a, b]] of Object.entries(OUT)) {
            const width = b - a
            const nat = native[`native.${name}`].data as Float32Array
            const ref = g[`${dtype === 'f16' ? 'ref16' : 'ref32'}.${name}`].data as Float32Array
            const ref32 = g[`ref32.${name}`].data as Float32Array
            for (let j = 0; j < width; j++) {
              const x = w[a + j]
              const y = nat[i * width + j]
              // Criterion 31 (D177 D): equal bit for bit.
              if (!Object.is(x, y)) unequal++
              const r = ref[i * width + j]
              if (r === -Infinity) {
                expect(x).toBe(-Infinity)
                continue
              }
              worst[name] = Math.max(worst[name] ?? 0, Math.abs(x - r))
              relative[name] = Math.max(relative[name] ?? 0, Math.abs(x - r) / Math.max(1, Math.abs(r)))
              worst32[name] = Math.max(worst32[name] ?? 0, Math.abs(x - ref32[i * width + j]))
            }
          }
        }
        expect(unequal).toBe(0)
        // Criterion 32: the limits of criteria 19 to 21 (D186, D187).
        for (const name of Object.keys(OUT)) {
          if (release) expect(relative[name]).toBeLessThanOrEqual(2e-3)
          else expect(worst[name]).toBeLessThanOrEqual(1e-4)
          if (dtype === 'f16' && !release) expect(worst32[name]).toBeLessThanOrEqual(1e-2)
        }
        if (dtype === 'f16' && release) expect(sameAction / states).toBeGreaterThanOrEqual(0.999)
      })
    }
  }
})

/** The first slot with the largest value, as `argmax` in net_golden. */
function argmax(v: Float32Array): number {
  let best = 0
  for (let i = 1; i < v.length; i++) if (v[i] > v[best]) best = i
  return best
}

const MASK64 = (1n << 64n) - 1n
function splitmix64(z: bigint): bigint {
  z = (z + 0x9e3779b97f4a7c15n) & MASK64
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK64
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK64
  return z ^ (z >> 31n)
}

/** Criterion 16's action function, as `golden.choose` in Python. */
function choose(seed: bigint, game: number, decision: number, legal: number[]): number {
  const low = [0, 2, 3, 4]
  let pool = legal
  if (game % 2 === 1 && legal.some((s) => low.includes(s))) pool = legal.filter((s) => low.includes(s) || s >= 13)
  const r = splitmix64((seed + (BigInt(game) << 20n) + BigInt(decision)) & MASK64)
  return pool[Number(r % BigInt(pool.length))]
}

function arraysBytes(g: RawGame): Buffer {
  const tokens = Buffer.from(new Int16Array(g.obsTokens()).buffer)
  const count = Buffer.alloc(4)
  count.writeUInt32LE(g.obsTokenCount())
  const state = Buffer.from(new Float32Array(g.obsState()).buffer)
  const mask = Buffer.from(g.obsMask())
  return Buffer.concat([tokens, count, state, mask])
}

describe.skipIf(!HAVE)('criterion 30: the games of Python replay in WASM', () => {
  it('1,000 games: the same choices, encoding arrays, records and entries', () => {
    const where = [DIR, ...networks.map((n) => join(DIR, n))].map((d) => join(d, 'games.json')).find(existsSync)
    expect(where).toBeDefined()
    const file = JSON.parse(readFileSync(where!, 'utf8'))
    const seed = BigInt(file.seed)
    expect(file.games.length).toBeGreaterThanOrEqual(1000)
    for (const game of file.games) {
      const g = new RawGame(BigInt(game.deal_seed), game.dealer, new Uint8Array(4))
      const hash = createHash('sha256')
      game.slots.forEach((slot: number, d: number) => {
        hash.update(arraysBytes(g))
        expect(choose(seed, game.game, d, Array.from(g.legal()))).toBe(slot)
        g.apply(slot)
      })
      expect(g.isOver()).toBe(true)
      expect(hash.digest('hex')).toBe(game.arrays_sha256)
      expect(g.record()).toBe(game.record)
      expect(Array.from(g.entries() ?? [])).toEqual(game.entries)
      g.free()
    }
  })
})

describe.skipIf(!HAVE || !networks.includes('transformer'))('criterion 33: in WASM the cached path equals the prefix path', () => {
  it('every decision of 50 whole games, bit for bit', () => {
    const model = new NetModel(readFileSync(join(DIR, 'transformer', 'model-f16.safetensors')))
    let decisions = 0
    for (let game = 0; game < 50; game++) {
      const g = new RawGame(splitmix64(BigInt(7_000 + game)), game % 4, new Uint8Array(4))
      const seats = [0, 1, 2, 3].map(() => model.newSeat())
      let d = 0
      while (!g.isOver()) {
        const seat = g.toAct()
        const tokens = new Int16Array(g.obsTokens())
        const n = g.obsTokenCount()
        const state = new Float32Array(g.obsState())
        const mask = new Uint8Array(g.obsMask())
        const cached = seats[seat].step(model, tokens, n, state, mask)
        const prefix = model.prefix(tokens, n, state, mask)
        expect(cached.length).toBe(550)
        for (let j = 0; j < 550; j++) if (!Object.is(cached[j], prefix[j])) throw new Error(`game ${game}, decision ${d}, output ${j}`)
        g.apply(choose(9n, game, d, Array.from(g.legal())))
        d++
        decisions++
      }
      seats.forEach((s) => s.free())
      g.free()
    }
    expect(decisions).toBeGreaterThan(1000)
  })
})
