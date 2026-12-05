// Spec 020, criterion 34: the forward pass in the WASM build under Node, SIMD, f16 file.
// Reports the median and the 95th percentile of a cached decision and of a prefix pass
// at 32, 64 and 128 tokens, both networks; the time to load the weights; the sizes of
// the .wasm (raw and gzipped) and of the JS glue. Gate (D177 B): the transformer's
// median cached decision at most 20 ms; the .wasm at most 1.5 MB raw.
//
// Run (cmd, from src\app, after npm run wasm):
//   node scripts\measure-forward.mjs <transformer weights> <mlp weights> [out.json]
import { readFileSync, statSync, writeFileSync } from 'node:fs'
import { gzipSync } from 'node:zlib'
import { join } from 'node:path'
import { performance } from 'node:perf_hooks'
import { initSync, NetModel, RawGame } from '../src/engine/pkg/tarok_wasm.js'

const pkg = join(import.meta.dirname, '..', 'src', 'engine', 'pkg')
const wasmBytes = readFileSync(join(pkg, 'tarok_wasm_bg.wasm'))
initSync({ module: wasmBytes })

const [transformerPath, mlpPath, outPath] = process.argv.slice(2)
if (!transformerPath || !mlpPath) {
  console.error('usage: node scripts/measure-forward.mjs <transformer weights> <mlp weights> [out.json]')
  process.exit(2)
}

const MASK64 = (1n << 64n) - 1n
function splitmix64(z) {
  z = (z + 0x9e3779b97f4a7c15n) & MASK64
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK64
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK64
  return z ^ (z >> 31n)
}

function quantile(values, q) {
  const s = [...values].sort((a, b) => a - b)
  return s[Math.min(s.length - 1, Math.floor(q * s.length))]
}

function measure(path) {
  const bytes = readFileSync(path)
  const t0 = performance.now()
  const model = new NetModel(bytes)
  const load = performance.now() - t0
  // Cached decisions over whole seeded games, every seat with its own cache.
  const cached = []
  const prefix = { 32: [], 64: [], 128: [] }
  let samples = null
  for (let game = 0; game < 20; game++) {
    const g = new RawGame(splitmix64(BigInt(31_000 + game)), game % 4, new Uint8Array(4))
    const seats = [0, 1, 2, 3].map(() => model.newSeat())
    let d = 0
    while (!g.isOver()) {
      const seat = g.toAct()
      const tokens = new Int16Array(g.obsTokens())
      const n = g.obsTokenCount()
      const state = new Float32Array(g.obsState())
      const mask = new Uint8Array(g.obsMask())
      const s = performance.now()
      seats[seat].step(model, tokens, n, state, mask)
      cached.push(performance.now() - s)
      if (!samples && n >= 30) samples = { tokens, state, mask }
      const legal = Array.from(g.legal())
      g.apply(legal[Number(splitmix64(BigInt(game * 1000 + d)) % BigInt(legal.length))])
      d++
    }
    seats.forEach((x) => x.free())
    g.free()
  }
  // Prefix passes at fixed token counts: tokens of a real state, repeated to the length.
  const tokens128 = new Int16Array(128 * 5)
  for (let i = 0; i < 128; i++) tokens128.set(samples.tokens.subarray((i % 30) * 5, (i % 30) * 5 + 5), i * 5)
  for (const n of [32, 64, 128]) {
    for (let k = 0; k < 30; k++) {
      const s = performance.now()
      model.prefix(tokens128, n, samples.state, samples.mask)
      prefix[n].push(performance.now() - s)
    }
  }
  const row = (v) => ({ median_ms: quantile(v, 0.5), p95_ms: quantile(v, 0.95), count: v.length })
  const kind = model.kind()
  model.free()
  return { kind, load_ms: load, cached: row(cached), prefix: { 32: row(prefix[32]), 64: row(prefix[64]), 128: row(prefix[128]) } }
}

const report = {
  node: process.version,
  wasm_bytes: wasmBytes.length,
  wasm_gzip_bytes: gzipSync(wasmBytes).length,
  js_glue_bytes: statSync(join(pkg, 'tarok_wasm.js')).size,
  transformer: measure(transformerPath),
  mlp: measure(mlpPath),
}
report.gate = {
  cached_median_at_most_20_ms: report.transformer.cached.median_ms <= 20,
  wasm_at_most_1_5_mb: report.wasm_bytes <= 1_500_000,
}
console.log(JSON.stringify(report, null, 1))
if (outPath) writeFileSync(outPath, JSON.stringify(report, null, 1))
process.exit(report.gate.cached_median_at_most_20_ms && report.gate.wasm_at_most_1_5_mb ? 0 : 1)
