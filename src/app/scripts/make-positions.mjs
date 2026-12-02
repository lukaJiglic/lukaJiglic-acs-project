// Writes the positions of criterion 64 (spec 019): one stored session per
// table state T-1 to T-8 and the klop, berač and valat variants. Each is
// the binding's snapshot (seed, level, the deal's actions), so a test
// restores it through the engine. The user's choices are steered by hand
// (pass, bid tri, bid berač, bid valat) so the rare states come up.
//
// Run from src/app after npm run wasm:  node scripts/make-positions.mjs
import { readFileSync, writeFileSync } from 'node:fs'

const mod = await import('../src/engine/pkg/tarok_wasm.js')
mod.initSync({ module: readFileSync(new URL('../src/engine/pkg/tarok_wasm_bg.wasm', import.meta.url)) })

const MASK = (1n << 64n) - 1n
const GAMMA = 0x9e3779b97f4a7c15n
function mix(z) {
  z = (z + GAMMA) & MASK
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK
  return z ^ (z >> 31n)
}
class Picker {
  constructor(state) {
    this.state = BigInt(state)
  }
  index(n) {
    const out = mix(this.state)
    this.state = (this.state + GAMMA) & MASK
    return Number(out % BigInt(n))
  }
}

/** The user's choices: a wish in the bidding, then "done" in the round, else the picker. */
const chooser = (wish) => (view, legal, pick) => {
  if (view.phase === 'bidding' && wish !== null) {
    if (wish === 0 && legal.includes(0)) return 0
    if (legal.includes(wish)) return wish
    if (legal.includes(0)) return 0
  }
  if (view.phase === 'announcements' && legal.includes(88)) return 88
  return legal[pick.index(legal.length)]
}

const PASS = chooser(0)
const TRI = chooser(2)
const BERAC = chooser(8)
const VALAT = chooser(12)

const TARGETS = [
  ['T1-deal', 'rules', TRI, (v) => v.phase === 'bidding' && v.events.length === 1],
  ['T2-bidding', 'rules', TRI, (v, st) => v.phase === 'bidding' && st.toAct === 0 && v.events.some((e) => e.seat !== null && e.seat !== 0)],
  ['T3-king-call', 'rules', TRI, (v, st) => v.phase === 'kingCall' && st.toAct === 0],
  ['T4-talon', 'rules', TRI, (v, st) => v.phase === 'talonPick' && st.toAct === 0 && v.talon !== null],
  ['T4-discard', 'rules', TRI, (v) => v.phase === 'discard' && v.declarer === 0],
  ['T5-announcements', 'rules', TRI, (v, st) => v.phase === 'announcements' && st.toAct === 0 && v.declarer !== 0],
  ['T6-trick', 'rules', TRI, (v, st) => v.phase === 'play' && st.toAct === 0 && v.current.length >= 1],
  ['T7-trick-end', 'rules', TRI, (v) => v.phase === 'play' && v.tricks.length >= 1 && v.current.length === 0],
  ['T8-deal-end', 'rules', TRI, (v, st) => st.isOver && v.tricks.length === 12],
  ['klop-start', 'rules', PASS, (v) => v.contract === 0 && v.phase === 'play' && v.tricks.length === 0 && v.current.length === 0 && v.forehand !== 0],
  ['klop', 'rules', PASS, (v) => v.contract === 0 && v.phase === 'play' && v.tricks.length >= 1 && v.tricks.length <= 6 && v.current.length === 0],
  ['berac', 'random', BERAC, (v, st) => v.contract === 7 && v.phase === 'play' && st.toAct === 0],
  ['berac-early-end', 'rules', BERAC, (v, st) => st.isOver && v.contract === 7 && v.tricks.length < 12],
  ['valat', 'rules', VALAT, (v, st) => v.contract === 11 && v.phase === 'play' && st.toAct === 0],
  ['valat-end', 'rules', VALAT, (v, st) => st.isOver && v.contract === 11],
]

const out = {}
for (const [name, level, choose, test] of TARGETS) {
  let found = null
  for (let seed = 1; seed < 5000 && !found; seed++) {
    const s = new mod.Session(BigInt(seed), level)
    const pick = new Picker(seed)
    for (;;) {
      const view = JSON.parse(s.view())
      const st = { toAct: s.toAct(), isOver: s.isOver() }
      if (test(view, st)) {
        found = { seed, snapshot: s.snapshot() }
        break
      }
      if (st.isOver) break
      if (st.toAct === 0) s.apply(choose(view, Array.from(s.legal()), pick))
      else s.botStep()
    }
    s.free()
  }
  if (!found) throw new Error(`no position for ${name}`)
  out[name] = JSON.parse(found.snapshot)
  console.log(`${name}: seed ${found.seed}, ${out[name].current.actions.length} actions`)
}
writeFileSync(new URL('../tests/unit/positions.json', import.meta.url), JSON.stringify(out, null, 1) + '\n')
