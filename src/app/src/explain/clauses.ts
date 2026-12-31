// The templates of the explanation panel (spec 025, the table "The
// templates"). Each is a function of the engine's explain JSON and the
// model's measured signals: a condition on unrounded numbers, an i18n key
// and the values it used. No text is written here and none is generated
// (D16); the component only renders what these functions give.
import type { ExplainedAction, Explanation, Judgement, PlayView, TrulaPlace, Why } from '../engine/types'
import { SLOT, slotGroup, slotLabel } from '../game/slots'
import { thousands } from '../game/strength'
import { countForm, english, signed, t, type Key } from '../i18n'
import type { ModelSignals } from '../model/signals'

/** From this policy on the agent is sure (T3). */
export const SURE = 0.9
/** Under this policy it is not (T4); from this share on a partner is named (P1). */
export const HALF = 0.5
/** Under this policy Q is not reliable (spec 024): no number is shown. */
export const RARE = 0.01
/** Two actions closer than this, in points, are a close decision (open point D). */
export const CLOSE_CALL = 6
/** A part of the deal's result is shown from this size on, in points. */
export const PART = 1
/** An attribution is named from this size on, in probability (spec 027, A1 and A2). */
export const WEIGHT = 0.05
/** At most this many cards are named. */
const WEIGHTS = 3
/** The parts shown: the last one, radelc, is training-only (reading 4). */
const SHOWN_PARTS = 9

/** D1: a discard, which card the numbers are about. R1: after the deal, what was played. */
export type ClauseId =
  | 'T1' | 'T2' | 'T3' | 'T4' | 'T5' | 'T6' | 'T7' | 'T8' | 'T9' | 'T10' | 'T11' | 'T12'
  | 'P1' | 'F1' | 'F2' | 'F3' | 'M1' | 'M2' | 'D1' | 'R1'
  | 'A0' | 'A1' | 'A2' | 'K1' | 'K2' | 'K3' | 'C1'

export interface Clause {
  id: ClauseId
  key: Key
  params: Record<string, string | number>
  /** The unrounded values behind it. */
  used: Record<string, number | string>
}

/** A seat that can be the teammate and its share. */
export interface PartnerBar {
  id: 'P1'
  seat: number
  share: number
}
/** B1: an action with its numbers. `share` is π, for the bar. */
export interface ActionRow {
  id: 'B1'
  slot: number
  label: string
  /** The estimate of this move; null in card play (D365). */
  q: string | null
  pi: string
  share: number
  choice: boolean
}
/** B2: an action under 1 %, without numbers. */
export interface RareRow {
  id: 'B2'
  slot: number
  label: string
  /** The network never trained with the rule that allows it. */
  untrained: boolean
  /** The agent's card: the draws may choose one the network hardly plays (spec 040). */
  choice: boolean
}
/** B3: a part of the deal's estimated result. */
export interface PartRow {
  id: 'B3'
  part: number
  key: Key
  value: string
}

export interface Panel {
  layer1: Clause[]
  partner: PartnerBar[]
  actions: ActionRow[]
  /** What the numbers of a row are. */
  actionsNote: Key
  rare: RareRow[]
  parts: PartRow[]
  /** The sum of the parts shown; null without any. */
  total: string | null
  /** Layer 2's measured numbers: M1, M2. */
  notes: Clause[]
  /** The slots to mark where the user acts: the choice, or every card of the discard. */
  marks: number[]
}

/** The sign after its number: "72 %", in English "72%". */
const percentSign = (): string => (english() ? '%' : ' %')
const underOne = (): string => `< 1${percentSign()}`

/** 0.72 → "72 %"; what is not whole never reads 0 % or 100 %. */
export function percent(x: number): string {
  const n = Math.round(x * 100)
  if (n >= 100 && x < 1) return `> 99${percentSign()}`
  if (n <= 0 && x > 0) return underOne()
  return `${n}${percentSign()}`
}

/** A whole number of points; −0 is 0. */
const whole = (x: number): number => Math.round(x) + 0

/** 1 točka, 2 točki, 3 and 4 točke, then točk; 1 point, then points. */
function points(n: number, form: 'nom' | 'acc', text: string): string {
  return t(`explain.points.${form}.${countForm(n)}`, { n: text })
}
export const inPoints = (x: number): string => points(whole(x), 'nom', signed(whole(x)))
const byPoints = (x: number): string => points(whole(x), 'acc', String(whole(x)))

const lower = (s: string): string => s.charAt(0).toLowerCase() + s.slice(1)
export const label = (e: Explanation, slot: number): string =>
  slot === SLOT.done
    ? t('explain.noMore')
    : lower(slotLabel(slot, slotGroup(slot) === 'kontra' ? e.kontra[slot - SLOT.kontra(0)] : 0))
/** The user's own move: one action, or the cards of the discard. */
export function ownMove(j: Judgement): string {
  return j.steps
    .map((s) => s.slot)
    .sort((a, b) => a - b)
    .map((slot) => label(j.explanation, slot))
    .join(', ')
}

/** A seat inside a sentence: "ti", "Levi". */
const who = (seat: number): string => (seat === 0 ? t('strip.you') : t(`seat.${seat}` as Key))

/** "igral: pik kralj", after "Agent bi". */
export function doing(e: Explanation): string {
  const slot = e.choice
  const group = slotGroup(slot)
  if (slot === SLOT.pass) return t('explain.do.pass')
  if (group === 'done') return t('explain.do.done')
  if (group === 'barvniValat') return t('explain.do.barvniValat')
  if (group === 'discard') {
    const cards = e.discardChain?.map((l) => SLOT.discard(l.card)) ?? [slot]
    return t('explain.do.discard', { x: cards.map((s) => label(e, s)).join(', ') })
  }
  const verb = group === 'bid' && e.phase === 'contractChoice' ? 'choose' : group
  return t(`explain.do.${verb}` as Key, { x: label(e, slot) })
}

/** Card play shows no points per move and no difference (D365, after D318). */
const perMove = (e: Explanation): boolean => e.phase !== 'play'

/** The other actions a number may be read for: legal, π of 1 % or more. */
const others = (e: Explanation): ExplainedAction[] => e.actions.filter((a) => a.slot !== e.choice && a.pi >= RARE)

/**
 * How the hands were dealt, as the end of a sentence's key: the likelier ones
 * of a pool (spec 044), straight from the guess (spec 046), or evenly.
 */
const dealt = (p: PlayView): '.likely' | '.guess' | '' => (p.pool > 0 ? '.likely' : p.guessed ? '.guess' : '')

/**
 * Why the agent left the network's card (spec 040, criterion 11): T10 the
 * redrawn hands, T11 the points rule. Null where it kept it.
 */
function playClause(e: Explanation): Clause | null {
  const p = e.play
  if (!p || p.decider === 'network') return null
  if (p.decider === 'search') {
    const { network, draws, pool, better, worse } = p
    return {
      id: 'T10',
      key: `explain.T10${dealt(p)}`,
      params: { action: label(e, network), n: draws, better, worse, ...(pool > 0 && { pool }) },
      used: { slot: network, draws, pool, better, worse },
    }
  }
  // The rule gives a teammate the highest card of the suit, an opponent the lowest.
  const top = e.choice === Math.max(...e.actions.map((a) => a.slot))
  return {
    id: 'T11',
    key: top ? 'explain.T11.mate' : 'explain.T11.opponent',
    params: { action: label(e, p.network) },
    used: { slot: p.network, choice: e.choice },
  }
}

/** The decisions before the first card that the agent searches (spec 047). */
const AHEAD: readonly string[] = ['talonPick', 'discard']

/** The network's move, where the search before the first card left it. */
function leftMove(e: Explanation): ExplainedAction | null {
  if (!AHEAD.includes(e.phase)) return null
  const top = e.actions.reduce((a, b) => (b.pi > a.pi ? b : a))
  const choice = e.actions.find((a) => a.slot === e.choice)!
  return top.pi > choice.pi ? top : null
}

/**
 * T12: the search left the network's move. The hands are not counted there,
 * so the sentence has no numbers. Null also where the network's card is laid
 * away too, only later.
 */
function aheadClause(e: Explanation): Clause | null {
  const left = leftMove(e)
  if (!left || e.discardChain?.some((l) => SLOT.discard(l.card) === left.slot)) return null
  return { id: 'T12', key: 'explain.T12', params: { action: label(e, left.slot) }, used: { slot: left.slot, pi: left.pi } }
}

/** Why the agent's move is not the network's own: T10, T11 or T12. */
export const searchClause = (e: Explanation): Clause | null => playClause(e) ?? aheadClause(e)

function decision(e: Explanation, signals: ModelSignals): Clause[] {
  const out: Clause[] = []
  const add = (id: ClauseId, key: Key, params: Clause['params'], used: Clause['used']) => out.push({ id, key, params, used })
  const choice = e.actions.find((a) => a.slot === e.choice)!
  // Open point J: a discard is one move. With its first card forced and more
  // to lay away, the whole set is named and the numbers are the first card's.
  const set = (e.discardChain?.length ?? 0) > 1
  if (e.actions.length === 1 && !set) {
    add('T2', 'explain.T2', { action: label(e, e.choice) }, { slot: e.choice })
  } else {
    add('T1', 'explain.T1', { action: doing(e) }, { slot: e.choice })
    if (set) add('D1', 'explain.D1', { action: label(e, e.choice) }, { slot: e.choice })
  }
  // The network's shares and estimates speak for its own card, not for this one.
  const how = searchClause(e)
  if (how) out.push(how)
  else if (e.actions.length > 1 && !leftMove(e)) {
    if (choice.pi >= SURE) add('T3', 'explain.T3', { pi: percent(choice.pi) }, { pi: choice.pi })
    else if (choice.pi < HALF) add('T4', 'explain.T4', { pi: percent(choice.pi) }, { pi: choice.pi })
    const rest = others(e)
    if (!rest.length) add('T8', 'explain.T8', {}, {})
    else if (perMove(e)) {
      const best = rest.reduce((a, b) => (b.q > a.q ? b : a))
      const m = choice.q - best.q
      const params = { action: label(e, best.slot) }
      const used = { m, slot: best.slot }
      if (m >= CLOSE_CALL) add('T5', 'explain.T5', { ...params, m: byPoints(m) }, used)
      else if (m <= -CLOSE_CALL) add('T7', 'explain.T7', { ...params, m: byPoints(-m) }, used)
      else add('T6', 'explain.T6', params, used)
    }
  }
  if (choice.pi < RARE && e.actions.length > 1) return out
  const mae = signals.qError[e.phase]
  add('T9', 'explain.T9', { q: inPoints(choice.q), mae: whole(mae) }, { q: choice.q, mae })
  return out
}

/**
 * The shares of the seats that can be the teammate. A seat that a kontra
 * showed on the other side is left out: the head still lists it.
 */
function partnerBars(e: Explanation): PartnerBar[] {
  if (e.teammate.kind !== 'hidden') return []
  const mine = e.sides[e.seat]
  const seats = e.partner.possible.filter((s) => e.sides[s] === null || e.sides[s] === mine)
  if (seats.length < 2) return []
  const p = (s: number) => e.partner.p[(s - e.seat + 4) % 4]
  const sum = seats.reduce((a, s) => a + p(s), 0)
  return seats.map((seat) => ({ id: 'P1', seat, share: p(seat) / sum }))
}

function partnerClause(e: Explanation, bars: PartnerBar[]): Clause[] {
  if (!bars.length) return []
  const side = e.role === 'declarer' ? 'declarer' : 'opponent'
  const top = bars.reduce((a, b) => (b.share > a.share ? b : a))
  const used = { seat: top.seat, share: top.share }
  if (top.share < HALF) return [{ id: 'P1', key: `explain.P1.${side}.unsure`, params: {}, used }]
  if (top.seat === 0) return [{ id: 'P1', key: `explain.P1.${side}.you`, params: {}, used }]
  return [{ id: 'P1', key: `explain.P1.${side}`, params: { seat: who(top.seat) }, used }]
}

function facts(e: Explanation): Clause[] {
  const out: Clause[] = []
  const mate = e.teammate
  if (mate.kind === 'alone') out.push({ id: 'F1', key: 'explain.F1.alone', params: {}, used: {} })
  else if (mate.kind === 'seat') {
    const used = { seat: mate.seat }
    if (e.role === 'partner' && e.seat === 0) out.push({ id: 'F1', key: 'explain.F1.youPartner', params: {}, used })
    else if (e.role === 'partner') out.push({ id: 'F1', key: 'explain.F1.isPartner', params: { seat: who(e.seat) }, used })
    else if (e.role === 'declarer') out.push({ id: 'F1', key: 'explain.F1.partner', params: { seat: who(mate.seat) }, used })
    else out.push({ id: 'F1', key: 'explain.F1.mate', params: { seat: who(mate.seat) }, used })
  }
  if (e.contract === null) return out
  out.push({ id: 'F2', key: 'explain.F2', params: { n: e.facts.taroksOut }, used: { n: e.facts.taroksOut } })
  const place = (p: TrulaPlace) => t(p === 'hand' && e.seat !== 0 ? 'explain.place.handOther' : `explain.place.${p}`)
  for (const card of ['pagat', 'mond', 'skis'] as const)
    out.push({ id: 'F3', key: `explain.F3.${card}`, params: { place: place(e.facts[card]) }, used: { card, place: e.facts[card] } })
  return out
}

/** The names of the score's parts, as on the result sheet. */
const PART_KEYS: Key[] = [
  'result.game',
  'result.difference',
  'target.1',
  'target.2',
  'target.3',
  'target.4',
  'target.5',
  'result.mondfang',
  'result.klop',
]

function notes(e: Explanation, signals: ModelSignals, bars: PartnerBar[]): Clause[] {
  const out: Clause[] = []
  const role = e.role === 'declarer' ? 'declarer' : 'opponent'
  const measured = signals.partner[role]
  if (bars.length && measured)
    out.push({
      id: 'M1',
      key: `explain.M1.${role}`,
      params: { acc: percent(measured.accuracy), n: thousands(measured.deals) },
      used: { accuracy: measured.accuracy, deals: measured.deals },
    })
  const mae = signals.qError[e.phase]
  out.push({ id: 'M2', key: 'explain.M2', params: { mae: byPoints(mae) }, used: { mae } })
  return out
}

/** Everything the panel shows for one decision. */
export function explainPanel(e: Explanation, signals: ModelSignals): Panel {
  const bars = partnerBars(e)
  const byPolicy = [...e.actions].sort((a, b) => b.pi - a.pi || a.slot - b.slot)
  const parts = e.value.slice(0, SHOWN_PARTS).flatMap((v, part) => (Math.abs(v) >= PART ? [{ part, v: whole(v) }] : []))
  const layer1 = decision(e, signals)
  if (e.taken !== null) layer1.push({ id: 'R1', key: 'explain.R1', params: { action: label(e, e.taken) }, used: { slot: e.taken } })
  layer1.push(...partnerClause(e, bars), ...facts(e))
  return {
    layer1,
    partner: bars,
    actions: byPolicy
      .filter((a) => a.pi >= RARE)
      .map((a) => ({
        id: 'B1',
        slot: a.slot,
        label: label(e, a.slot),
        q: perMove(e) ? signed(whole(a.q)) : null,
        pi: percent(a.pi),
        share: a.pi,
        choice: a.slot === e.choice,
      })),
    actionsNote: perMove(e) ? 'explain.actionsNote' : 'explain.actionsNotePlay',
    rare: byPolicy
      .filter((a) => a.pi < RARE)
      .map((a) => ({ id: 'B2', slot: a.slot, label: label(e, a.slot), untrained: !a.choosable, choice: a.slot === e.choice })),
    parts: parts.map(({ part, v }) => ({ id: 'B3', part, key: PART_KEYS[part], value: signed(v) })),
    total: parts.length ? signed(parts.reduce((a, r) => a + r.v, 0)) : null,
    notes: notes(e, signals, bars),
    marks: e.discardChain ? e.discardChain.map((l) => SLOT.discard(l.card)) : [e.choice],
  }
}

/**
 * The learner's move against the agent's, where they differ (spec 027): one
 * action. A discard of more than one card is no single move and gets none.
 */
export function contrastMove(e: Explanation, own?: readonly number[]): number | null {
  if (own?.length !== 1 || (e.discardChain?.length ?? 0) > 1) return null
  return own[0] !== e.choice && e.actions.some((a) => a.slot === own[0]) ? own[0] : null
}

export interface WhyPanel {
  /** A0 and up to three of A1 and A2: the cards the choice depends on. */
  weights: Clause[]
  /** K1, K2, K3 and C1: the learner's move against the agent's. */
  contrast: Clause[]
}

/** The sentences of spec 027. `why` is null while it is not computed. */
export function whyClauses(e: Explanation, why: Why | null, own?: readonly number[]): WhyPanel {
  const card = (c: number) => label(e, SLOT.play(c))
  const weights: Clause[] = (why?.attribution ?? [])
    .map((a) => ({ ...a, value: a.with - a.without }))
    // A part in a million of room, so that 70 % minus 65 % counts as 5 points.
    .filter((a) => Math.abs(a.value) >= WEIGHT - 1e-6)
    .sort((a, b) => Math.abs(b.value) - Math.abs(a.value) || a.card - b.card)
    .slice(0, WEIGHTS)
    .map((a) => {
      const id = a.value > 0 ? 'A1' : 'A2'
      return {
        id,
        key: `explain.${id}`,
        params: { card: card(a.card), without: percent(a.without), with: percent(a.with) },
        used: { card: a.card, with: a.with, without: a.without },
      }
    })
  if (weights.length) weights.unshift({ id: 'A0', key: 'explain.A0', params: {}, used: {} })

  const contrast: Clause[] = []
  const slot = contrastMove(e, own)
  if (slot === null) return { weights, contrast }
  const move = e.actions.find((a) => a.slot === slot)!
  const choice = e.actions.find((a) => a.slot === e.choice)!
  contrast.push({
    id: 'K1',
    key: 'explain.K1',
    params: { move: label(e, slot), p: move.pi < RARE ? underOne() : percent(move.pi), choice: label(e, e.choice), q: percent(choice.pi) },
    used: { slot, pi: move.pi, choice: e.choice, choicePi: choice.pi },
  })
  const against = e.play?.cards.find((c) => c.slot === slot)
  if (e.play && e.play.draws > 0 && against) {
    const { draws, pool } = e.play
    const { better, worse } = against
    contrast.push({
      id: 'K2',
      key: `explain.K2${dealt(e.play)}`,
      params: { n: draws, better, worse, ...(pool > 0 && { pool }) },
      used: { slot, draws, pool, better, worse },
    })
  }
  // Points per move only before the first card (D365), and only where both estimates are reliable.
  const m = choice.q - move.q
  if (perMove(e) && move.pi >= RARE && choice.pi >= RARE && whole(m) > 0)
    contrast.push({ id: 'K3', key: 'explain.K3', params: { points: byPoints(m) }, used: { m, slot } })
  const changed = why?.counterfactual
  if (changed)
    contrast.push({
      id: 'C1',
      key: 'explain.C1',
      params: { out: card(changed.out), into: card(changed.into) },
      used: { out: changed.out, into: changed.into, slot },
    })
  return { weights, contrast }
}
