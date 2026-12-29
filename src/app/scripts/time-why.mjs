// How long the numbers of the panel "Zakaj?" take in the module (spec 027,
// criterion 9): the learner's decisions of whole seeded deals under Node,
// every one with two or more legal actions. Three times each: the cards alone,
// and with the counterfactual for the likeliest and for the least likely other
// move (one card, no set). The search for a changed hand stops at the first
// one that fits, so an unlikely move takes longest; a learner's move lies
// between the two.
// The learner plays the agent's choice against the rule bots.
// Run from src/app after the module is built:
//   node scripts/time-why.mjs [model folder] [seed ...]
// The release's belief network is used where there is one (spec 054); set
// BELIEF to try another file.
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { NetModel, Session, initSync } from '../src/engine/pkg/tarok_wasm.js'

const APP = fileURLToPath(new URL('..', import.meta.url))
const name = process.argv[2] ?? 'tarok-c6'
const seeds = process.argv.length > 3 ? process.argv.slice(3) : ['98', '48', '3']
/** A phone against this machine, and the limit (the criterion). */
const PHONE = 4
const LIMIT = 2000
/** The slot of the discard of card 0 (docs/encoding.md, section 5). */
const DISCARD = 23

initSync({ module: readFileSync(join(APP, 'src/engine/pkg/tarok_wasm_bg.wasm')) })
const belief = process.env.BELIEF ?? [join(APP, '../../models', name, 'belief.safetensors')].find((f) => existsSync(f))
const model = new NetModel(readFileSync(join(APP, '../../models', name, 'model.safetensors')), belief && readFileSync(belief))

/** { kind, phase, ms } of every number asked for. */
const times = []
function timed(kind, phase, f) {
  const t = performance.now()
  f()
  times.push({ kind, phase, ms: performance.now() - t })
}
for (const seed of seeds) {
  const s = new Session(BigInt(seed), 'rules')
  while (!s.isOver()) {
    if (s.toAct() !== 0) {
      s.botStep()
      continue
    }
    const { phase } = JSON.parse(s.view())
    const e = JSON.parse(s.explain(model))
    if (e.actions.length > 1) {
      timed('cards', phase, () => s.why(model, e.choice))
      // A set of discards gets no comparison (D368).
      if ((e.discardChain?.length ?? 0) <= 1) {
        const others = e.actions.filter((a) => a.slot !== e.choice).sort((a, b) => b.pi - a.pi)
        timed('with the likeliest other move', phase, () => s.why(model, e.choice, others[0].slot))
        timed('with the least likely other move', phase, () => s.why(model, e.choice, others[others.length - 1].slot))
      }
    }
    // A set is one decision.
    for (const slot of e.discardChain?.map((l) => DISCARD + l.card) ?? [e.choice]) s.apply(slot)
  }
  s.free()
}

function line(what, list) {
  const ms = list.map((t) => t.ms).sort((a, b) => a - b)
  const at = (q) => ms[Math.min(ms.length - 1, Math.ceil(q * ms.length) - 1)]
  const met = PHONE * at(0.95) <= LIMIT ? 'met' : 'not met'
  console.log(`${what}: ${ms.length} decisions, median ${at(0.5).toFixed(0)} ms, p95 ${at(0.95).toFixed(0)} ms, most ${at(1).toFixed(0)} ms; p95 times ${PHONE}: ${met}`)
}
console.log(`${name}, seeds ${seeds.join(', ')}`)
for (const kind of new Set(times.map((t) => t.kind))) {
  const mine = times.filter((t) => t.kind === kind)
  line(kind, mine)
  for (const phase of new Set(mine.map((t) => t.phase))) line(`  ${phase}`, mine.filter((t) => t.phase === phase))
}
