// Chooses the 20 sessions of criterion 63 outside the browser (spec 019).
// The user's choices are a seeded picker (SplitMix64) over the legal slots
// in rising order; that equals the enabled controls in the browser
// (criterion 4). In the discard the picker takes one legal card at a time,
// as the tray does, and the cards go to the engine in that order.
// The set must hold a normal contract with a called king, a klop, and the
// user as declarer taking a talon packet. Writes tests/e2e/sessions.json
// with the expected entries of every deal.
//
// Run from src/app after npm run wasm:  node scripts/choose-sessions.mjs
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
export class Picker {
  constructor(state) {
    this.state = BigInt(state)
  }
  index(n) {
    const out = mix(this.state)
    this.state = (this.state + GAMMA) & MASK
    return Number(out % BigInt(n))
  }
}

const DEALS = 5

/** Plays one session; returns its deals' facts. */
function session(seed, level) {
  const s = new mod.Session(BigInt(seed), level)
  const pick = new Picker(seed)
  const deals = []
  for (let d = 0; d < DEALS; d++) {
    let userTalon = false
    while (!s.isOver()) {
      if (s.toAct() !== 0) {
        s.botStep()
        continue
      }
      const view = JSON.parse(s.view())
      const legal = Array.from(s.legal()).sort((a, b) => a - b)
      if (view.phase === 'talonPick') userTalon = true
      if (view.phase === 'discard') {
        const tray = []
        for (let k = 0; k < view.packetSize; k++) {
          const left = legal.filter((x) => !tray.includes(x))
          tray.push(left[pick.index(left.length)])
        }
        for (const slot of tray) s.apply(slot)
      } else {
        s.apply(legal[pick.index(legal.length)])
      }
    }
    const r = JSON.parse(s.result())
    deals.push({
      entries: r.entries,
      contract: r.contract,
      calledKing: JSON.parse(s.view()).calledKing,
      userTalon,
      // Every action of the deal: the browser must take the same ones.
      actions: JSON.parse(s.snapshot()).current.actions,
    })
    if (d + 1 < DEALS) s.nextDeal()
  }
  s.free()
  return deals
}

const chosen = []
const have = { king: false, klop: false, userTalon: false }
for (let seed = 63000; chosen.length < 20 && seed < 70000; seed++) {
  const level = seed % 2 ? 'random' : 'rules'
  const deals = session(seed, level)
  const king = deals.some((d) => d.calledKing !== null && d.contract >= 1 && d.contract <= 3)
  const klop = deals.some((d) => d.contract === 0)
  const userTalon = deals.some((d) => d.userTalon)
  // Random choices bid valat often, and a lost valat ends after a trick or
  // two. Ten sessions per level, each with at least three deals of another
  // contract (two at Naključni, where the bots bid high too); the last ones
  // must add what is still missing.
  const full = deals.filter((d) => d.contract !== 11).length >= (level === 'rules' ? 3 : 2)
  const perLevel = chosen.filter((c) => c.level === level).length
  const adds = (klop && !have.klop) || (userTalon && !have.userTalon) || (king && !have.king)
  const covered = have.king && have.klop && have.userTalon
  if (full && perLevel < 10 && (chosen.length < 16 || adds || covered)) {
    chosen.push({ seed: String(seed), level, deals })
    have.king ||= king
    have.klop ||= klop
    have.userTalon ||= userTalon
  }
}
if (!have.king || !have.klop || !have.userTalon) throw new Error(`missing: ${JSON.stringify(have)}`)
writeFileSync(new URL('../tests/e2e/sessions.json', import.meta.url), JSON.stringify({ deals: DEALS, sessions: chosen }, null, 1) + '\n')
console.log(`chose ${chosen.length} sessions:`, chosen.map((c) => `${c.seed}/${c.level}`).join(' '))
console.log('covers', have)
