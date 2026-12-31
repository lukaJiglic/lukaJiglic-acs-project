// Spec 025, criteria 21, 24 and 25: the template audit G13 on 500 decisions
// of the shipped model's own play, its planted faults, and the time of
// `explain`. The checker below is written apart from src/explain: it reads
// the raw explain JSON and recomputes every clause, number and key.
import { afterAll, afterEach, describe, expect, it } from 'vitest'
import { EngineHost } from '../../src/engine/host'
import type { RequestBody } from '../../src/engine/protocol'
import type { DealReview, Explanation, Phase, TableState, Why } from '../../src/engine/types'
import { explainPanel, whyClauses, type Panel, type WhyPanel } from '../../src/explain/clauses'
import { slotLabel } from '../../src/game/slots'
import { language } from '../../src/i18n'
import { en } from '../../src/i18n/en'
import { sl } from '../../src/i18n/sl'
import { SHIPPED_SIGNALS as S } from '../../src/model/shipped'
import { loadModule, modelFile } from './engine-helper'

const host = new EngineHost(loadModule())
host.setModel(modelFile().bytes, 'shipped', modelFile().sha256, S)
afterAll(() => host.dispose())
const ask = <T>(body: RequestBody) => structuredClone(host.handle({ ...body, id: 1 })) as T

// ---- The checker. ----

interface Said {
  id: string
  key: string
  params: Record<string, string | number>
}

const sign = (n: number) => (n > 0 ? `+${n}` : n < 0 ? `−${-n}` : '0')
const round = (x: number) => (Object.is(Math.round(x), -0) ? 0 : Math.round(x))
function tock(n: number, forms: [string, string, string, string]): string {
  const m = Math.abs(n) % 100
  return forms[m === 1 ? 0 : m === 2 ? 1 : m === 3 || m === 4 ? 2 : 3]
}

/** The checker's own words, in both languages (spec 053, criterion 6). */
const WORDS = {
  sl: {
    texts: sl as Record<string, string>,
    result: (n: number) => tock(n, ['točka', 'točki', 'točke', 'točk']),
    by: (n: number) => tock(n, ['točko', 'točki', 'točke', 'točk']),
    percent: ' %',
    thousand: '.',
    silent: 'brez nove napovedi',
    pass: 'rekel: naprej',
    done: 'rekel: brez nove napovedi',
    barvni: 'zvišal v barvni valat',
    did: { bid: 'licitiral: ', choose: 'izbral igro: ', king: 'klical: ', packet: 'vzel: ', discard: 'založil: ', announce: 'napovedal: ', kontra: 'rekel: ', play: 'igral: ' },
    seats: ['ti', 'Levi', 'Zgornji', 'Desni'],
    at: { own: 'v tvoji roki', hand: 'v roki', played: 'odigran', laidAway: 'založen', talon: 'v talonu', out: 'še zunaj' },
    parts: ['igra', 'razlika', 'trula', 'kralji', 'kralj ultimo', 'pagat ultimo', 'valat', 'izgubljeni mond', 'klop'],
  },
  en: {
    texts: en as Record<string, string>,
    result: (n: number) => (n === 1 || n === -1 ? 'point' : 'points'),
    by: (n: number) => (n === 1 || n === -1 ? 'point' : 'points'),
    percent: '%',
    thousand: ',',
    silent: 'no new announcement',
    pass: 'pass',
    done: 'announce nothing more',
    barvni: 'raise to barvni valat',
    did: { bid: 'bid ', choose: 'choose ', king: 'call the ', packet: 'take ', discard: 'discard ', announce: 'announce ', kontra: 'say ', play: 'play ' },
    seats: ['you', 'Left', 'Top', 'Right'],
    at: { own: 'in your hand', hand: 'in the hand', played: 'played', laidAway: 'discarded', talon: 'in the talon', out: 'still out' },
    parts: ['game', 'difference', 'trula', 'kralji', 'kralj ultimo', 'pagat ultimo', 'valat', 'lost mond', 'klop'],
  },
}
const W = () => WORDS[language.value]
afterEach(() => (language.value = 'sl'))

const result = (x: number) => `${sign(round(x))} ${W().result(round(x))}`
const by = (x: number) => `${round(x)} ${W().by(round(x))}`
const pct = (x: number) => (x < 1 && x >= 0.995 ? '> 99' : x > 0 && x < 0.005 ? '< 1' : `${Math.round(100 * x)}`) + W().percent
const small = (s: string) => s[0].toLowerCase() + s.substring(1)
const name = (e: Explanation, slot: number) =>
  slot === 88 ? W().silent : small(slotLabel(slot, slot >= 82 && slot <= 87 ? e.kontra[slot - 82] : 0))

function sentence(e: Explanation): string {
  const x = name(e, e.choice)
  const { pass, done, barvni, did } = W()
  if (e.choice === 0) return pass
  if (e.choice <= 12) return e.phase === 'bidding' ? did.bid + x : did.choose + x
  if (e.choice <= 16) return did.king + x
  if (e.choice <= 22) return did.packet + x
  if (e.choice <= 76) return did.discard + e.discardChain!.map((l) => small(slotLabel(23 + l.card))).join(', ')
  if (e.choice <= 81) return did.announce + x
  if (e.choice <= 87) return did.kontra + x
  if (e.choice === 88) return done
  if (e.choice === 89) return barvni
  return did.play + x
}

/** The seats P1 weighs, with their shares. */
function mates(e: Explanation): [number, number][] {
  if (e.teammate.kind !== 'hidden') return []
  const open = e.partner.possible.filter((s) => !(e.sides[s] !== null && e.sides[s] !== e.sides[e.seat]))
  if (open.length < 2) return []
  const of = (s: number) => e.partner.p[(4 + s - e.seat) % 4]
  const total = open.map(of).reduce((a, b) => a + b)
  return open.map((s) => [s, of(s) / total])
}

/** The network's likelier move at the talon or the discards, if the agent makes another. */
function leftBefore(e: Explanation) {
  if (e.phase !== 'talonPick' && e.phase !== 'discard') return undefined
  const mine = e.actions.find((a) => a.slot === e.choice)!
  const [top] = [...e.actions].sort((a, b) => b.pi - a.pi)
  if (!(top.pi > mine.pi)) return undefined
  return { slot: top.slot, laid: (e.discardChain ?? []).some((l) => 23 + l.card === top.slot) }
}

/** Layer 1 and the notes as the spec's table of templates gives them. */
function wanted(e: Explanation): Said[] {
  const out: Said[] = []
  const say = (id: string, key: string, params: Said['params'] = {}) => out.push({ id, key, params })
  const mine = e.actions.find((a) => a.slot === e.choice)!
  const cards = e.discardChain?.length ?? 0
  if (cards >= 2 || e.actions.length >= 2) say('T1', 'explain.T1', { action: sentence(e) })
  else say('T2', 'explain.T2', { action: name(e, e.choice) })
  if (cards >= 2) say('D1', 'explain.D1', { action: name(e, e.choice) })
  const p = e.play
  if (p && p.network !== e.choice) {
    // Spec 040, criterion 11: the sentence of who changed the card.
    const action = name(e, p.network)
    const slots = e.actions.map((a) => a.slot).sort((a, b) => a - b)
    if (p.decider === 'search') say('T10', p.pool ? 'explain.T10.likely' : p.guessed ? 'explain.T10.guess' : 'explain.T10', { action, n: p.draws, better: p.better, worse: p.worse, ...(p.pool ? { pool: p.pool } : {}) })
    else say('T11', e.choice === slots[slots.length - 1] ? 'explain.T11.mate' : 'explain.T11.opponent', { action })
  } else if (leftBefore(e)) {
    // Spec 047: before the first card the search says no counts.
    const { slot, laid } = leftBefore(e)!
    if (!laid) say('T12', 'explain.T12', { action: name(e, slot) })
  } else if (e.actions.length > 1) {
    if (!(mine.pi < 0.9)) say('T3', 'explain.T3', { pi: pct(mine.pi) })
    if (!(mine.pi >= 0.5)) say('T4', 'explain.T4', { pi: pct(mine.pi) })
    const read = e.actions.filter((a) => a !== mine && a.pi >= 0.01).sort((a, b) => b.q - a.q)
    if (read.length === 0) say('T8', 'explain.T8')
    else {
      const m = mine.q - read[0].q
      const action = name(e, read[0].slot)
      // D365: card play states no difference.
      const early = e.phase !== 'play'
      if (early && m >= 6) say('T5', 'explain.T5', { m: by(m), action })
      if (early && Math.abs(m) < 6) say('T6', 'explain.T6', { action })
      if (early && m <= -6) say('T7', 'explain.T7', { m: by(-m), action })
    }
  }
  if (mine.pi >= 0.01 || e.actions.length === 1) say('T9', 'explain.T9', { q: result(mine.q), mae: round(S.qError[e.phase]) })
  if (e.taken !== null) say('R1', 'explain.R1', { action: name(e, e.taken) })
  const seats = mates(e)
  const role = e.role === 'declarer' ? 'declarer' : 'opponent'
  if (seats.length) {
    const top = [...seats].sort((a, b) => b[1] - a[1])[0]
    if (top[1] < 0.5) say('P1', `explain.P1.${role}.unsure`)
    else if (top[0] === 0) say('P1', `explain.P1.${role}.you`)
    else say('P1', `explain.P1.${role}`, { seat: W().seats[top[0]] })
  }
  const who = (s: number) => W().seats[s]
  if (e.teammate.kind === 'alone') say('F1', 'explain.F1.alone')
  if (e.teammate.kind === 'seat') {
    if (e.role === 'declarer') say('F1', 'explain.F1.partner', { seat: who(e.teammate.seat) })
    if (e.role === 'opponent') say('F1', 'explain.F1.mate', { seat: who(e.teammate.seat) })
    if (e.role === 'partner') say('F1', e.seat === 0 ? 'explain.F1.youPartner' : 'explain.F1.isPartner', e.seat === 0 ? {} : { seat: who(e.seat) })
  }
  if (e.contract !== null) {
    say('F2', 'explain.F2', { n: e.facts.taroksOut })
    const at = { ...W().at, hand: e.seat === 0 ? W().at.own : W().at.hand }
    for (const c of ['pagat', 'mond', 'skis'] as const) say('F3', `explain.F3.${c}`, { place: at[e.facts[c]] })
  }
  const g8 = S.partner[role]
  if (seats.length && g8) {
    const deals = g8.deals >= 1000 ? `${Math.floor(g8.deals / 1000)}${W().thousand}${String(g8.deals % 1000).padStart(3, '0')}` : String(g8.deals)
    say('M1', `explain.M1.${role}`, { acc: pct(g8.accuracy), n: deals })
  }
  say('M2', 'explain.M2', { mae: by(S.qError[e.phase]) })
  return out
}

/** What is wrong with a panel of `e`; empty when every clause is backed. Also counts the clauses. */
function audit(e: Explanation, p: Panel): { wrong: string[]; clauses: number } {
  const wrong: string[] = []
  const same = (what: string, got: unknown, want: unknown) => {
    if (JSON.stringify(got) !== JSON.stringify(want)) wrong.push(`${what}: ${JSON.stringify(got)} for ${JSON.stringify(want)}`)
  }
  const order = (q: Record<string, unknown>) => Object.fromEntries(Object.entries(q).sort(([a], [b]) => (a < b ? -1 : 1)))
  const said = [...p.layer1, ...p.notes]
  const want = wanted(e)
  same('the clauses', said.map((c) => c.id), want.map((c) => c.id))
  for (const [i, c] of said.entries()) {
    if (!want[i]) break
    same(c.id, [c.key, order(c.params)], [want[i].key, order(want[i].params)])
    if (!(c.key in W().texts)) wrong.push(`${c.id}: no text ${c.key}`)
    const holes = [...W().texts[c.key].matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort()
    same(`${c.id} parameters`, Object.keys(c.params).sort(), holes)
  }
  same('P1 bars', p.partner.map((b) => [b.seat, b.share]), mates(e))
  const seen = [...e.actions].sort((a, b) => b.pi - a.pi || a.slot - b.slot)
  same(
    'B1',
    p.actions.map((r) => [r.slot, r.label, r.q, r.pi, r.share, r.choice]),
    seen.filter((a) => a.pi >= 0.01).map((a) => [a.slot, name(e, a.slot), e.phase === 'play' ? null : sign(round(a.q)), pct(a.pi), a.pi, a.slot === e.choice]),
  )
  same(
    'B2',
    p.rare.map((r) => [r.slot, r.label, r.untrained]),
    seen.filter((a) => !(a.pi >= 0.01)).map((a) => [a.slot, name(e, a.slot), !a.choosable]),
  )
  const parts = e.value.map((v, i) => [i, v]).filter(([i, v]) => i < 9 && (v >= 1 || v <= -1))
  same('B3', p.parts.map((r) => [r.part, W().texts[r.key], r.value]), parts.map(([i, v]) => [i, W().parts[i], sign(round(v))]))
  same('B3 sum', p.total, parts.length ? sign(parts.reduce((a, [, v]) => a + round(v), 0)) : null)
  same('marks', p.marks, e.discardChain ? e.discardChain.map((l) => 23 + l.card) : [e.choice])
  return { wrong, clauses: said.length + p.partner.length + p.actions.length + p.rare.length + p.parts.length }
}

// ---- The decisions: whole deals of the agent, every seat. ----

/** How many of each phase: the one-per-deal phases at the spec's 30, the rest to 500. */
const QUOTA: Record<Exclude<Phase, 'over'>, number> = {
  bidding: 90,
  contractChoice: 30,
  kingCall: 30,
  talonPick: 30,
  discard: 90,
  announcements: 90,
  play: 140,
}

const phaseOf = (slot: number, after: boolean): Exclude<Phase, 'over'> =>
  slot <= 12 ? (after ? 'contractChoice' : 'bidding') : slot <= 16 ? 'kingCall' : slot <= 22 ? 'talonPick' : slot <= 76 ? 'discard' : slot <= 89 ? 'announcements' : 'play'

let sample: Explanation[] | null = null
/** The record a decision of the sample was taken from, for `whyRecord`. */
const from = new Map<Explanation, string>()

/** The same 500 for every test here. */
function decisions(): Explanation[] {
  if (sample) return sample
  const out: Explanation[] = []
  const left = { ...QUOTA }
  for (let seed = 1; Object.values(left).some((n) => n > 0); seed++) {
    let s = ask<TableState>({ kind: 'start', seed: String(seed), level: 'net', temperature: 0 })
    while (!s.isOver) {
      if (s.toAct !== 0) s = ask<TableState>({ kind: 'botStep' })
      else {
        const e = ask<Explanation>({ kind: 'explain' })
        s = ask<TableState>({ kind: 'apply', slots: e.discardChain ? e.discardChain.map((l) => 23 + l.card) : [e.choice] })
      }
    }
    const record = s.result!.record
    const taken = (JSON.parse(record) as { decisions: { chosen: number }[] }).decisions.map((d) => d.chosen)
    const review = ask<DealReview>({ kind: 'review', record })
    const choice = review.decisions.events[review.events.findIndex((x) => x.kind === 'contract')]
    const byPhase = new Map<string, number[]>()
    taken.forEach((slot, k) => {
      const phase = phaseOf(slot, choice !== null && choice !== undefined && k >= choice)
      byPhase.set(phase, [...(byPhase.get(phase) ?? []), k])
    })
    for (const [phase, ks] of byPhase) {
      // Up to four of a phase per deal, spread over it.
      const take = Math.min(4, ks.length, left[phase as keyof typeof left])
      for (let i = 0; i < take; i++) {
        const k = ks[Math.floor(((i + (seed % 5) / 5) * ks.length) / take)]
        const e = ask<Explanation>({ kind: 'explainRecord', record, decision: k, level: 'net' })
        expect(e.phase, `seed ${seed} decision ${k}`).toBe(phase)
        expect(e.taken).toBe(taken[k])
        out.push(e)
        from.set(e, record)
        left[phase as keyof typeof left]--
      }
    }
  }
  return (sample = out)
}

let rare: Explanation | null = null
/**
 * One card of the points rule (T11). With 128 draws (D343) it decides about
 * one card in a hundred, so the 500 need not hold one.
 */
function pointsRuleCard(): Explanation {
  for (let seed = 1; !rare && seed <= 200; seed++) {
    let s = ask<TableState>({ kind: 'start', seed: String(seed), level: 'net', temperature: 0 })
    while (!s.isOver && !rare) {
      if (s.toAct !== 0) s = ask<TableState>({ kind: 'botStep' })
      else {
        const e = ask<Explanation>({ kind: 'explain' })
        if (e.play?.decider === 'points') rare = e
        s = ask<TableState>({ kind: 'apply', slots: e.discardChain ? e.discardChain.map((l) => 23 + l.card) : [e.choice] })
      }
    }
  }
  if (!rare) throw new Error('no card of the points rule in 200 deals')
  return rare
}

describe('criterion 24: G13, every clause backed by its signal', () => {
  it.each(['sl', 'en'] as const)('500 decisions, at least 30 of each phase, 100 %% of the clauses pass (%s)', (l) => {
    language.value = l
    const all = decisions()
    expect(all).toHaveLength(500)
    const count: Record<string, number> = {}
    const ids: Record<string, number> = {}
    let clauses = 0
    const wrong: string[] = []
    for (const e of [...all, pointsRuleCard()]) {
      if (e !== rare) count[e.phase] = (count[e.phase] ?? 0) + 1
      const p = explainPanel(e, S)
      const r = audit(e, p)
      clauses += r.clauses
      wrong.push(...r.wrong.map((w) => `${e.phase} ${e.decision}: ${w}`))
      for (const c of [...p.layer1, ...p.notes]) ids[c.id] = (ids[c.id] ?? 0) + 1
    }
    process.stderr.write(`G13 (${l}): ${all.length} decisions, ${clauses} clauses, ${wrong.length} wrong; ${JSON.stringify(count)}; ${JSON.stringify(ids)}\n`)
    expect(wrong).toEqual([])
    for (const n of Object.values(QUOTA)) expect(n).toBeGreaterThanOrEqual(30)
    expect(count).toEqual(QUOTA)
    // Every template came up at least once, so none went unchecked.
    for (const id of ['T1', 'T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'T8', 'T9', 'T10', 'T11', 'D1', 'P1', 'F1', 'F2', 'F3', 'M1', 'M2', 'R1'])
      expect(ids[id] ?? 0, id).toBeGreaterThan(0)
  }, 600_000)
})

// ---- Planted faults: a panel with the fault, as the faulty template would
// give it. The audit must see each one. ----

type Fault = (e: Explanation, p: Panel) => Panel | null
/** Replaces the clause `id`; null where the decision has none. */
const swap = (p: Panel, id: string, put: (c: Panel['layer1'][number]) => Partial<Panel['layer1'][number]>): Panel | null =>
  p.layer1.some((c) => c.id === id) ? { ...p, layer1: p.layer1.map((c) => (c.id === id ? { ...c, ...put(c) } : c)) } : null

const FAULTS: [string, Fault][] = [
  ['(a) the condition of T5 inverted', (_, p) => swap(p, 'T5', () => ({ id: 'T7', key: 'explain.T7' }))],
  [
    '(b) T9 reads another action’s Q',
    (e, p) => {
      const other = e.actions.find((a) => a.slot !== e.choice && round(a.q) !== round(e.actions.find((x) => x.slot === e.choice)!.q))
      return other ? swap(p, 'T9', (c) => ({ params: { ...c.params, q: result(other.q) } })) : null
    },
  ],
  [
    '(c) P1 shown when the teammate is known',
    (e, p) => {
      if (e.teammate.kind !== 'seat') return null
      const hidden = explainPanel({ ...e, teammate: { kind: 'hidden' }, sides: [null, null, null, null], partner: { ...e.partner, possible: [0, 1, 2, 3].filter((s) => s !== e.seat) } }, S)
      return { ...p, layer1: [...p.layer1.filter((c) => !c.id.startsWith('F')), ...hidden.layer1.filter((c) => c.id === 'P1'), ...p.layer1.filter((c) => c.id.startsWith('F'))], partner: hidden.partner }
    },
  ],
  [
    '(d) an action with π under 1 % shown with a number',
    (e, p) => {
      const rare = e.actions.find((a) => a.pi < 0.01)
      if (!rare) return null
      const row = { id: 'B1' as const, slot: rare.slot, label: name(e, rare.slot), q: sign(round(rare.q)), pi: pct(rare.pi), share: rare.pi, choice: false }
      return { ...p, actions: [...p.actions, row], rare: p.rare.filter((r) => r.slot !== rare.slot) }
    },
  ],
  [
    '(e) the margin of T5 taken over an action with π under 1 %',
    (e, p) => {
      const mine = e.actions.find((a) => a.slot === e.choice)!
      const rare = e.actions.find((a) => a.pi < 0.01 && mine.q - a.q >= 6)
      return rare && p.layer1.some((c) => c.id === 'T5') ? swap(p, 'T5', () => ({ params: { m: by(mine.q - rare.q), action: name(e, rare.slot) } })) : null
    },
  ],
  [
    '(f) a value part under the chosen action’s label',
    (e, p) => (p.parts.length ? { ...p, parts: p.parts.map((r, i) => (i ? r : { ...r, key: `explain.T1` as const, value: `${name(e, e.choice)} ${r.value}` })) } : null),
  ],
  [
    '(g) the partner bars not shared over the possible seats',
    (e, p) => (p.partner.length ? { ...p, partner: p.partner.map((b) => ({ ...b, share: e.partner.p[(4 + b.seat - e.seat) % 4] })) } : null),
  ],
  [
    '(h) the training-only part shown',
    (e, p) => ({ ...p, parts: [...p.parts, { id: 'B3' as const, part: 9, key: 'session.radelci' as const, value: sign(round(e.value[9])) }] }),
  ],
  [
    '(i) the count of the worse deals left out',
    (_, p) => swap(p, 'T10', (c) => ({ params: { ...c.params, worse: 0, better: Number(c.params.better) + 1 } })),
  ],
  ['(j) the points rule turned round', (_, p) => swap(p, 'T11', (c) => ({ key: c.key === 'explain.T11.mate' ? 'explain.T11.opponent' : 'explain.T11.mate' }))],
  [
    '(k) an estimate per move in card play (D365)',
    (e, p) => (e.phase === 'play' && p.actions.length ? { ...p, actions: p.actions.map((r) => ({ ...r, q: sign(round(e.actions.find((a) => a.slot === r.slot)!.q)) })) } : null),
  ],
]

describe('criterion 25: the audit catches each planted fault', () => {
  it.each(FAULTS)('%s', (_, fault) => {
    let planted = 0
    for (const e of [...decisions(), pointsRuleCard()]) {
      const good = explainPanel(e, S)
      const bad = fault(e, good)
      if (!bad) continue
      planted++
      expect(audit(e, good).wrong).toEqual([])
      expect(audit(e, bad).wrong.length, `${e.phase} ${e.decision}`).toBeGreaterThan(0)
    }
    expect(planted).toBeGreaterThan(0)
  }, 600_000)
})

// ---- Spec 027, criterion 12: the sentences of the attribution and of the learner's move. ----

/** A move that is not the agent's: the one it gives the most after its own. */
function other(e: Explanation): number | undefined {
  if ((e.discardChain?.length ?? 0) > 1) return undefined
  return [...e.actions].filter((a) => a.slot !== e.choice && a.choosable).sort((a, b) => b.pi - a.pi || a.slot - b.slot)[0]?.slot
}

/** The clauses of spec 027 as its table gives them. */
function wantedWhy(e: Explanation, why: Why, own: number | undefined): { weights: Said[]; contrast: Said[] } {
  const card = (c: number) => small(slotLabel(90 + c))
  const rows = why.attribution
    .filter((r) => Math.abs(r.with - r.without) >= 0.05 - 1e-6)
    .sort((a, b) => Math.abs(b.with - b.without) - Math.abs(a.with - a.without) || a.card - b.card)
    .slice(0, 3)
  const weights: Said[] = rows.map((r) => {
    const id = r.with > r.without ? 'A1' : 'A2'
    return { id, key: `explain.${id}`, params: { card: card(r.card), without: pct(r.without), with: pct(r.with) } }
  })
  if (weights.length) weights.unshift({ id: 'A0', key: 'explain.A0', params: {} })
  const contrast: Said[] = []
  if (own === undefined) return { weights, contrast }
  const move = e.actions.find((a) => a.slot === own)!
  const choice = e.actions.find((a) => a.slot === e.choice)!
  const say = (id: string, params: Said['params']) => contrast.push({ id, key: `explain.${id}`, params })
  say('K1', { move: name(e, own), p: move.pi < 0.01 ? `< 1${W().percent}` : pct(move.pi), choice: name(e, e.choice), q: pct(choice.pi) })
  const drawn = e.play?.cards.find((c) => c.slot === own)
  if (e.play && e.play.draws > 0 && drawn) {
    const { draws: n, pool, guessed } = e.play
    const params = { n, better: drawn.better, worse: drawn.worse, ...(pool ? { pool } : {}) }
    contrast.push({ id: 'K2', key: pool ? 'explain.K2.likely' : guessed ? 'explain.K2.guess' : 'explain.K2', params })
  }
  const gap = choice.q - move.q
  if (e.phase !== 'play' && move.pi >= 0.01 && choice.pi >= 0.01 && round(gap) > 0) say('K3', { points: by(gap) })
  if (why.counterfactual) say('C1', { out: card(why.counterfactual.out), into: card(why.counterfactual.into) })
  return { weights, contrast }
}

const same = (got: Said[], want: Said[]) =>
  JSON.stringify(got.map((c) => [c.id, c.key, Object.entries(c.params).sort()])) ===
  JSON.stringify(want.map((c) => [c.id, c.key, Object.entries(c.params).sort()]))

function auditWhy(e: Explanation, why: Why, own: number | undefined, p: WhyPanel): { wrong: string[]; clauses: number } {
  const want = wantedWhy(e, why, own)
  const wrong: string[] = []
  for (const part of ['weights', 'contrast'] as const)
    if (!same(p[part], want[part])) wrong.push(`${part}: ${JSON.stringify(p[part])} != ${JSON.stringify(want[part])}`)
  // Every sentence exists and takes all its values.
  for (const c of [...p.weights, ...p.contrast]) {
    const text: string | undefined = W().texts[c.key]
    if (text === undefined) wrong.push(`${c.id}: no text`)
    else for (const m of text.matchAll(/\{(\w+)\}/g)) if (!(m[1] in c.params)) wrong.push(`${c.id}: no ${m[1]}`)
    // Criterion 11: no points in card play.
    if (e.phase === 'play' && c.id === 'K3') wrong.push('K3 in card play')
  }
  return { wrong, clauses: p.weights.length + p.contrast.length }
}

let numbers: [Explanation, Why, number | undefined][] | null = null
/** The numbers of every decision of the sample, computed once. */
function computed(): [Explanation, Why, number | undefined][] {
  numbers ??= decisions().map((e) => {
    const wanted = other(e)
    const why = ask<Why>({ kind: 'whyRecord', record: from.get(e)!, decision: e.decision, choice: e.choice, wanted })
    return [e, why, wanted]
  })
  return numbers
}

describe('spec 027, criterion 12: G13 for the attribution and the learner’s move', () => {
  it.each(['sl', 'en'] as const)('500 decisions, 100 %% of the clauses pass (%s)', (l) => {
    language.value = l
    const started = Date.now()
    let clauses = 0
    const ids: Record<string, number> = {}
    const wrong: string[] = []
    for (const [e, why, own] of computed()) {
      const p = whyClauses(e, why, own === undefined ? undefined : [own])
      const r = auditWhy(e, why, own, p)
      clauses += r.clauses
      wrong.push(...r.wrong.map((w) => `${e.phase} ${e.decision}: ${w}`))
      for (const c of [...p.weights, ...p.contrast]) ids[c.id] = (ids[c.id] ?? 0) + 1
    }
    process.stderr.write(`G13, spec 027: ${clauses} clauses, ${wrong.length} wrong; ${JSON.stringify(ids)}; ${Math.round((Date.now() - started) / 1000)} s\n`)
    expect(wrong.slice(0, 5)).toEqual([])
    for (const id of ['A0', 'A1', 'A2', 'K1', 'K2', 'K3', 'C1']) expect(ids[id] ?? 0, id).toBeGreaterThan(0)
  }, 3_600_000)

  it.each([
    [
      'the sign of A1 and A2 swapped',
      (_e: Explanation, p: WhyPanel): WhyPanel => ({
        ...p,
        weights: p.weights.map((c) => {
          const id = c.id === 'A1' ? 'A2' : c.id === 'A2' ? 'A1' : c.id
          return { ...c, id, key: `explain.${id}` as typeof c.key }
        }),
      }),
      (p: WhyPanel) => p.weights.length > 0,
    ],
    [
      'C1 shown without a verified hand',
      (_e: Explanation, p: WhyPanel): WhyPanel => ({
        ...p,
        contrast: [...p.contrast, { id: 'C1', key: 'explain.C1', params: { out: 'pik kralj', into: 'tarok II' }, used: {} }],
      }),
      (p: WhyPanel) => p.contrast.length > 0 && !p.contrast.some((c) => c.id === 'C1'),
    ],
    [
      'K3 shown in card play',
      (e: Explanation, p: WhyPanel): WhyPanel =>
        e.phase !== 'play'
          ? p
          : { ...p, contrast: [...p.contrast, { id: 'K3', key: 'explain.K3', params: { points: '3 točke' }, used: {} }] },
      (p: WhyPanel) => p.contrast.length > 0,
    ],
  ])('catches %s', (_name, fault, has) => {
    let tried = 0
    for (const [e, why, own] of computed()) {
      const good = whyClauses(e, why, own === undefined ? undefined : [own])
      if (!has(good) || (_name === 'K3 shown in card play' && e.phase !== 'play')) continue
      expect(auditWhy(e, why, own, fault(e, good)).wrong.length, `${e.phase} ${e.decision}`).toBeGreaterThan(0)
      tried++
    }
    expect(tried).toBeGreaterThan(0)
  }, 3_600_000)
})

describe('criterion 21: the time of a hint', () => {
  /** Plays a deal as the app does: the cache is warmed at every turn of the user; `hint` says where one is asked. */
  function deal(seed: string, hint: (s: TableState) => boolean, warm = true): { hints: number[]; warms: number[]; cards: number[] } {
    const hints: number[] = []
    const warms: number[] = []
    const cards: number[] = []
    const clock = <T>(f: () => T, into: number[]): T => {
      const t0 = performance.now()
      const r = f()
      into.push(performance.now() - t0)
      return r
    }
    let s = ask<TableState>({ kind: 'start', seed, level: 'rules' })
    while (!s.isOver) {
      if (s.toAct !== 0) {
        s = ask<TableState>({ kind: 'botStep' })
        continue
      }
      if (warm) clock(() => ask<null>({ kind: 'warm' }), warms)
      if (hint(s)) {
        clock(() => ask<Explanation>({ kind: 'explain' }), hints)
        cards.push(s.view.hand.length)
      }
      s = ask<TableState>({ kind: 'apply', slots: s.view.phase === 'discard' ? s.legal.slice(0, s.view.packetSize!) : [s.legal[0]] })
    }
    return { hints, warms, cards }
  }
  const p95 = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.ceil(0.95 * xs.length) - 1]
  const SEEDS = Array.from({ length: 12 }, (_, i) => String(i + 3))

  it('p95, times 4, is at most 500 ms: a hint at every decision, and one hint alone late in a deal', () => {
    const every = SEEDS.slice(0, 3).map((s) => deal(s, () => true))
    const all = every.flatMap((d) => d.hints)
    const warms = every.flatMap((d) => d.warms)
    const late = SEEDS.map((s) => deal(s, (st) => st.view.phase === 'play' && st.view.hand.length === 2))
    const alone = late.flatMap((d) => d.hints)
    const cold = SEEDS.flatMap((s) => deal(s, (st) => st.view.phase === 'play' && st.view.hand.length === 2, false).hints)
    const say = (what: string, xs: number[]) => `${what} ${xs.length}, p95 times 4 = ${(4 * p95(xs)).toFixed(0)} ms`
    process.stderr.write(`explain: ${say('every decision', all)}; ${say('the warm step', warms)}; ${say('one late hint alone', alone)}; ${say('the same without the warm step', cold)}\n`)
    // The probe is there: deals that reach the last two cards.
    expect(alone.length).toBeGreaterThanOrEqual(6)
    expect(4 * p95(all)).toBeLessThanOrEqual(500)
    expect(4 * p95(alone)).toBeLessThanOrEqual(500)
  }, 240_000)
})
