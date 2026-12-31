// How long one card of the agent takes in the module (spec 040, criterion
// 10): whole deals of the level "Agent" at its strongest step under Node.
// Counted are the decisions of seat 0 with two or more legal cards; the
// hint computes the same choice as a bot, and the panel's numbers with it.
// Run from src/app after the module is built:
//   node scripts/time-play.mjs [deals] [model folder]
// The release's belief network is used where there is one (spec 054); set
// BELIEF to try another file.
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { NetModel, Session, initSync } from '../src/engine/pkg/tarok_wasm.js'

const APP = fileURLToPath(new URL('..', import.meta.url))
const deals = Number(process.argv[2] ?? 100)
const name = process.argv[3] ?? 'tarok-c6'
/** A phone against this machine (the criterion's factor). */
const PHONE = 4
const LIMIT = 300

initSync({ module: readFileSync(join(APP, 'src/engine/pkg/tarok_wasm_bg.wasm')) })
const belief = process.env.BELIEF ?? [join(APP, '../../models', name, 'belief.safetensors')].find((f) => existsSync(f))
const bytes = readFileSync(join(APP, '../../models', name, 'model.safetensors'))
const model = new NetModel(bytes, belief && readFileSync(belief))
const sha = createHash('sha256').update(bytes).digest('hex')

const times = []
/** The hint at the talon and the discards, where the agent searches there (spec 047); a set takes a search per card. */
const ahead = []
for (let seed = 0; seed < deals; seed++) {
  const s = Session.startWithModel(BigInt(40_000 + seed), 'net', model, name, sha, 0)
  while (!s.isOver()) {
    const t = performance.now()
    if (s.toAct() === 0) {
      const e = JSON.parse(s.explain(model))
      if (e.play) (e.phase === 'play' ? times : ahead).push(performance.now() - t)
      s.apply(e.choice)
    } else s.botStep()
  }
  s.free()
}
for (const list of [times, ahead]) list.sort((a, b) => a - b)
const at = (q, list = times) => list[Math.min(list.length - 1, Math.floor(q * list.length))]
const line = (list) => `median ${at(0.5, list).toFixed(1)} ms, p95 ${at(0.95, list).toFixed(1)} ms, most ${at(1, list).toFixed(1)} ms`
console.log(`${name}, ${deals} deals, ${times.length} cards: ${line(times)}`)
if (ahead.length) console.log(`${ahead.length} talon picks and discards: ${line(ahead)}`)
console.log(`${PHONE} x p95 = ${(PHONE * at(0.95)).toFixed(0)} ms, limit ${LIMIT} ms`)
process.exit(PHONE * at(0.95) <= LIMIT ? 0 : 1)
