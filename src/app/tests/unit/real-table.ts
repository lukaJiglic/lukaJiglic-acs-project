// A real table for the tests of the adviser (spec 029): a deal played by
// the engine, and what a learner at seat 0 would enter at each turn. Only
// what is seen at the table is told.
import type { AdviserEntry, AdviserTurn, DealReview } from '../../src/engine/types'
import { slotGroup } from '../../src/game/slots'
import { loadModule, Picker } from './engine-helper'

export interface RealDeal {
  dealer: number
  radelci: number[]
  hand: number[]
  record: string
  review: DealReview
  /** What happens next at the table: one entry, or the learner's discards together. */
  next(turn: AdviserTurn): AdviserEntry[]
}

type Pick = (legal: number[], view: { phase: string }) => number

/** Seats 1 to 3 are rule bots; seat 0 is drawn, or plays what `pick` says. */
export function realDeal(seed: number, dealer = 0, radelci = [0, 0, 0, 0], pick?: Pick): RealDeal {
  const mod = loadModule()
  const table = new mod.Table(BigInt(seed), 1n, dealer, Uint8Array.from(radelci), ['rules', 'rules', 'rules'])
  const picker = new Picker(BigInt(seed))
  while (!table.isOver()) {
    if (table.toAct() !== 0) table.botStep()
    else {
      const legal = Array.from(table.legal())
      table.apply(pick ? pick(legal, JSON.parse(table.view())) : legal[picker.index(legal.length)])
    }
  }
  const record = (JSON.parse(table.result()!) as { record: string }).record
  table.free()
  return told(record)
}

export function told(record: string): RealDeal {
  const review = JSON.parse(loadModule().review(record)) as DealReview
  const { decisions, dealer, radelci } = JSON.parse(record) as {
    decisions: { seat: number; chosen: number }[]
    dealer: number
    radelci: number[]
  }
  const shown = review.events.filter((e) => e.kind === 'discardShown').map((e) => e.value!)
  const own = review.result.declarer === 0
  const acts = decisions.map((d) => ({ seat: d.seat, slot: d.chosen })).filter((d) => own || slotGroup(d.slot) !== 'discard')
  let at = 0
  let open = 0
  return {
    dealer,
    radelci,
    hand: review.hands[0],
    record,
    review,
    next(turn) {
      if (turn.kind === 'act') {
        const out = [acts[at++]]
        if (slotGroup(out[0].slot) === 'discard') while (slotGroup(acts[at].slot) === 'discard') out.push(acts[at++])
        return out.map((d) => ({ kind: 'act', seat: d.seat, slot: d.slot }))
      }
      if (turn.kind === 'talon') {
        const klop = review.result.contract === 0
        return [{ kind: 'talon', card: klop ? review.tricks[plays(acts, at) / 4 - 1].gift! : review.talon[turn.index] }]
      }
      if (turn.kind === 'shown') return [shown.length ? { kind: 'shown', card: shown.shift()! } : { kind: 'noMoreShown' }]
      if (turn.kind === 'open') {
        const first = review.tricks[0]
        const played = first.cards[(turn.declarer - first.leader + 4) % 4]
        return [{ kind: 'open', card: review.hands[turn.declarer].filter((c) => c !== played)[open++] }]
      }
      throw new Error(`nothing to enter at ${turn.kind}`)
    },
  }
}

const plays = (acts: { slot: number }[], at: number) => acts.slice(0, at).filter((d) => slotGroup(d.slot) === 'play').length
