// Spec 027, criteria 10 and 11: the sentences A0 to C1 on hand-made JSON,
// and when the panel asks for the numbers. Written from the criteria and the
// table "The sentences".
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ExplainPanel from '../../src/components/table/ExplainPanel.vue'
import type { ExplainedAction, Explanation, PlayView, Why } from '../../src/engine/types'
import { whyClauses } from '../../src/explain/clauses'
import { slotLabel } from '../../src/game/slots'
import { t } from '../../src/i18n'
import type { ModelSignals } from '../../src/model/signals'

const SIGNALS: ModelSignals = {
  partner: { declarer: null, opponent: null },
  qError: { bidding: 21, contractChoice: 20, kingCall: 19, talonPick: 18, discard: 17, announcements: 16, play: 11 },
}

type Four = [number, number, number, number]
const act = (slot: number, pi: number, q: number): ExplainedAction => ({ slot, pi, q, choosable: true })

/** A card play of the user: the agent plays card 45, the network too. */
function play(over: Partial<Explanation> = {}): Explanation {
  return {
    decision: 40,
    phase: 'play',
    seat: 0,
    level: 'user',
    declarer: 1,
    contract: 3,
    kontra: [0, 0, 0, 0, 0, 0],
    actions: [act(95, 0.005, 1.2), act(134, 0.29, 2.1), act(135, 0.705, 12.4)],
    choice: 135,
    play: null,
    discardChain: null,
    value: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    partner: { raw: [0, 0, 0, 0] as Four, p: [0.25, 0.25, 0.25, 0.25] as Four, possible: [2, 3] },
    role: 'opponent',
    teammate: { kind: 'hidden' },
    sides: [false, true, null, null],
    facts: { taroksOut: 9, pagat: 'out', mond: 'hand', skis: 'played' },
    taken: null,
    ...over,
  }
}

/** Bidding: two bids; an estimate per move may be named. */
const bidding = (over: Partial<Explanation> = {}) =>
  play({ phase: 'bidding', contract: null, actions: [act(0, 0.2, -1), act(4, 0.8, 2.4)], choice: 4, ...over })

const searched = (cards: [number, number, number][]): PlayView => ({
  decider: 'search',
  network: 134,
  draws: 128,
  pool: 512,
  guessed: true,
  better: 40,
  worse: 10,
  cards: cards.map(([slot, better, worse]) => ({ slot, loss: 1, error: 0.5, better, worse })),
})

const why = (over: Partial<Why> = {}): Why => ({ decision: 40, attribution: [], counterfactual: null, ...over })
const row = (card: number, without: number, value = 0.7) => ({ card, with: value, without })
const card = (c: number) => {
  const label = slotLabel(90 + c)
  return label.charAt(0).toLowerCase() + label.slice(1)
}
const said = (e: Explanation, w: Why | null, own?: number[]) => {
  const p = whyClauses(e, w, own)
  return { weights: p.weights.map((c) => t(c.key, c.params)), contrast: p.contrast.map((c) => t(c.key, c.params)) }
}
const ids = (e: Explanation, w: Why | null, own?: number[]) => {
  const p = whyClauses(e, w, own)
  return [...p.weights, ...p.contrast].map((c) => c.id)
}

describe('A0 to A2: what the choice depends on', () => {
  it('three rows at most, the largest first, each way with its sentence', () => {
    const w = why({ attribution: [row(30, 0.4), row(44, 0.8), row(10, 0.66), row(2, 0.2), row(3, 0.64)] })
    expect(said(play(), w).weights).toEqual([
      'Od česa je odvisna izbira mreže:',
      `Brez karte ${card(2)} bi mreža to izbrala redkeje: 20 % namesto 70 %.`,
      `Brez karte ${card(30)} bi mreža to izbrala redkeje: 40 % namesto 70 %.`,
      `Brez karte ${card(44)} bi mreža to izbrala pogosteje: 80 % namesto 70 %.`,
    ])
    expect(ids(play(), w)).toEqual(['A0', 'A1', 'A1', 'A2'])
  })

  it('from 5 points of probability on, either way; without a row there is no heading', () => {
    expect(ids(play(), why({ attribution: [row(30, 0.65)] }))).toEqual(['A0', 'A1'])
    expect(ids(play(), why({ attribution: [row(30, 0.75)] }))).toEqual(['A0', 'A2'])
    expect(ids(play(), why({ attribution: [row(30, 0.651), row(31, 0.749)] }))).toEqual([])
    expect(ids(play(), why())).toEqual([])
    expect(ids(play(), null)).toEqual([])
  })
})

describe('K1 to C1: the learner’s move against the agent’s', () => {
  it('no layer 3 without a move of one’s own, for the agent’s own move and for a discard set', () => {
    const w = why({ counterfactual: { out: 44, into: 3 } })
    expect(ids(play(), w)).toEqual([])
    expect(ids(play(), w, [135])).toEqual([])
    const set = bidding({ phase: 'discard', discardChain: [{ card: 1, pi: 0.9 }, { card: 2, pi: 0.8 }] })
    expect(ids(set, w, [23, 24])).toEqual([])
  })

  it('K1 names both moves with the network’s probabilities', () => {
    expect(said(play(), why(), [134]).contrast).toEqual([
      `Tvoja poteza: ${card(44)}, mreža ji da 29 %. Agentova: ${card(45)}, 71 %.`,
    ])
    expect(said(play(), why(), [95]).contrast[0]).toContain('mreža ji da < 1 %.')
  })

  it('K2 counts the redrawn hands where the search ran', () => {
    const e = play({ play: searched([[95, 1, 2], [134, 10, 40], [135, 0, 0]]) })
    expect(said(e, why(), [134]).contrast[1]).toBe(
      'Na 128 verjetnejših razdelitvah skritih kart, izbranih med 512, je bila tvoja karta boljša 10-krat, agentova 40-krat.',
    )
    // Klop and berač use the even draws themselves.
    const even = play({ play: { ...e.play!, pool: 0, guessed: false } })
    expect(said(even, why(), [134]).contrast[1]).toBe('Na 128 razdelitvah skritih kart je bila tvoja karta boljša 10-krat, agentova 40-krat.')
    // Dealt straight from the guess (spec 046).
    const guessed = play({ play: { ...e.play!, pool: 0, guessed: true } })
    expect(said(guessed, why(), [134]).contrast[1]).toBe(
      'Na 128 razdelitvah skritih kart, med katerimi so verjetnejše pogostejše, je bila tvoja karta boljša 10-krat, agentova 40-krat.',
    )
    // Before the first card (spec 047): a move, and no points of the network beside the counts.
    const talon = bidding({ phase: 'talonPick', actions: [act(17, 0.2, -3), act(18, 0.8, 2.4)], choice: 18, play: { ...searched([[17, 90, 120], [18, 0, 0]]), draws: 256, pool: 0, guessed: false } })
    expect(said(talon, why(), [17]).contrast.slice(1)).toEqual(['Na 256 razdelitvah skritih kart je bila tvoja poteza boljša 90-krat, agentova 120-krat.'])
    const none = play({ play: { ...searched([]), draws: 0, decider: 'network' } })
    expect(ids(none, why(), [134])).toEqual(['K1'])
  })

  it('K3 gives points only before the first card, only above 0 and only for reliable moves', () => {
    expect(said(bidding(), why(), [0]).contrast[1]).toBe('Po oceni je agentova poteza boljša za 3 točke.')
    expect(ids(bidding({ actions: [act(0, 0.2, 9), act(4, 0.8, 2.4)] }), why(), [0])).toEqual(['K1'])
    expect(ids(bidding({ actions: [act(0, 0.2, 2.1), act(4, 0.8, 2.4)] }), why(), [0])).toEqual(['K1'])
    expect(ids(bidding({ actions: [act(0, 0.005, -40), act(4, 0.995, 2.4)] }), why(), [0])).toEqual(['K1'])
    expect(ids(play(), why(), [134])).toEqual(['K1'])
  })

  it('C1 only with a counterfactual', () => {
    const w = why({ counterfactual: { out: 44, into: 3 } })
    expect(said(play(), w, [134]).contrast.at(-1)).toBe(
      `Če bi namesto karte ${card(44)} imel ${card(3)}, bi tudi agent izbral tvojo potezo.`,
    )
    expect(ids(play(), why(), [134])).not.toContain('C1')
    expect(ids(play(), null, [134])).toEqual(['K1'])
  })

  it('criterion 11: card play names no points', () => {
    const e = play({ play: searched([[134, 10, 40], [135, 0, 0]]) })
    const w = why({ attribution: [row(30, 0.2)], counterfactual: { out: 44, into: 3 } })
    const all = said(e, w, [134])
    expect([...all.weights, ...all.contrast].join(' ')).not.toMatch(/točk/)
  })
})

describe('criterion 8: the numbers are asked for only when they are shown', () => {
  const panel = (mode: 'hint' | 'review', e: Explanation, own?: number[]) => {
    const asked: [number, number | undefined][] = []
    const answers: ((w: Why) => void)[] = []
    const fetch = (choice: number, wanted?: number) => {
      asked.push([choice, wanted])
      return new Promise<Why>((resolve) => answers.push(resolve))
    }
    const w = mount(ExplainPanel, { props: { mode, status: 'ready', explanation: e, signals: SIGNALS, own, why: fetch } })
    return { w, asked, answers, answer: (x: Why) => answers.at(-1)!(x) }
  }

  it('a hint asks when "Več" opens, shows "računam" meanwhile, and asks once', async () => {
    const { w, asked, answer } = panel('hint', play())
    await flushPromises()
    expect(asked).toEqual([])
    await w.find('[data-test=explain-more]').trigger('click')
    expect(asked).toEqual([[135, undefined]])
    expect(w.find('[data-test=why-wait]').text()).toBe('računam')
    answer(why({ attribution: [row(30, 0.2)] }))
    await flushPromises()
    expect(w.find('[data-test=why-wait]').exists()).toBe(false)
    expect(w.findAll('[data-id=A1]')).toHaveLength(1)
    await w.find('[data-test=explain-more]').trigger('click')
    await w.find('[data-test=explain-more]').trigger('click')
    expect(asked).toHaveLength(1)
  })

  it('a differing move asks at once and shows layer 3 without "Več"', async () => {
    const { w, asked, answer } = panel('hint', play(), [134])
    await flushPromises()
    expect(asked).toEqual([[135, 134]])
    expect(w.find('[data-id=K1]').exists()).toBe(true)
    answer(why({ attribution: [row(30, 0.2)], counterfactual: { out: 44, into: 3 } }))
    await flushPromises()
    expect(w.find('[data-id=C1]').exists()).toBe(true)
    expect(w.find('[data-test=layer2]').exists()).toBe(false)
  })

  it('a move of one’s own that arrives after the first ask is asked about too', async () => {
    const { w, asked } = panel('review', play())
    await flushPromises()
    await w.setProps({ own: [134] })
    await flushPromises()
    expect(asked).toEqual([
      [135, undefined],
      [135, 134],
    ])
  })

  it('the review asks at once; another decision asks again and drops the old answer', async () => {
    const { w, asked, answers } = panel('review', play())
    await flushPromises()
    expect(asked).toHaveLength(1)
    const late = answers[0]
    await w.setProps({ explanation: play({ decision: 44 }) })
    await flushPromises()
    expect(asked).toHaveLength(2)
    late(why({ attribution: [row(30, 0.2)] }))
    await flushPromises()
    expect(w.find('[data-id=A1]').exists()).toBe(false)
  })

  it('a failed answer leaves the panel as it was', async () => {
    const w = mount(ExplainPanel, {
      props: { mode: 'review', status: 'ready', explanation: play(), signals: SIGNALS, why: () => Promise.reject(new Error('no')) },
    })
    await flushPromises()
    expect(w.find('[data-test=why-wait]').exists()).toBe(false)
    expect(w.find('[data-test=layer1]').exists()).toBe(true)
  })
})
