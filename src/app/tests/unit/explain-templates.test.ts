// Spec 025, criteria 14, 15 and 26: the templates on hand-made explain JSON,
// each on both sides of its thresholds, and the labels of the 144 slots.
import { describe, expect, it } from 'vitest'
import type { ExplainedAction, Explanation, PlayView } from '../../src/engine/types'
import { CLOSE_CALL, explainPanel, type ClauseId } from '../../src/explain/clauses'
import { slotLabel } from '../../src/game/slots'
import { t } from '../../src/i18n'
import type { ModelSignals } from '../../src/model/signals'

const SIGNALS: ModelSignals = {
  partner: { declarer: { accuracy: 0.7234, decisions: 9000, deals: 1500 }, opponent: { accuracy: 0.611, decisions: 8000, deals: 1600 } },
  qError: { bidding: 21.4, contractChoice: 20, kingCall: 19, talonPick: 18, discard: 17, announcements: 16, play: 11.6 },
}

type Four = [number, number, number, number]
const act = (slot: number, pi: number, q: number, choosable = true): ExplainedAction => ({ slot, pi, q, choosable })
const head = (p: Four, possible: number[]) => ({ raw: [0, 0, 0, 0] as Four, p, possible })

/** A card play of the user, an opponent in ena with a called king not seen. */
function play(over: Partial<Explanation> = {}): Explanation {
  return {
    decision: 40,
    phase: 'play',
    seat: 0,
    level: 'user',
    declarer: 1,
    contract: 3,
    kontra: [0, 0, 0, 0, 0, 0],
    actions: [act(95, 0.01, 1.2), act(97, 0.004, 60), act(134, 0.286, 2.1), act(135, 0.7, 12.4)],
    choice: 135,
    play: null,
    discardChain: null,
    value: [10.2, -3.4, 0.4, 0, 0, 0, 0, -1.6, 0, 44],
    partner: head([0.001, 0.1, 0.5, 0.2], [2, 3]),
    role: 'opponent',
    teammate: { kind: 'hidden' },
    sides: [false, true, null, null],
    facts: { taroksOut: 9, pagat: 'out', mond: 'hand', skis: 'played' },
    taken: null,
    ...over,
  }
}
const panel = (over: Partial<Explanation> = {}) => explainPanel(play(over), SIGNALS)
const ids = (over: Partial<Explanation> = {}) => panel(over).layer1.map((c) => c.id)
const text = (over: Partial<Explanation>, id: ClauseId) => {
  const c = panel(over).layer1.find((x) => x.id === id)
  return c ? t(c.key, c.params) : null
}
/** Two actions: the choice with policy pi and value q, the other with the rest. */
const two = (pi: number, q: number, other: number, qOther: number) => ({
  actions: [act(134, other, qOther), act(135, pi, q)],
  choice: 135,
})

/** A phase that is not card play, where an estimate per move is still shown (D365). */
const EARLY = { phase: 'announcements' as const }

describe('criterion 26: layer 1 at its thresholds', () => {
  it('T1 names the choice; T2 the only action', () => {
    expect(text({}, 'T1')).toBe('Agent bi igral: pik kralj.')
    expect(ids()).not.toContain('T2')
    const one = { actions: [act(135, 1, -3.2)], choice: 135 }
    expect(text(one, 'T2')).toBe('Edina možnost: pik kralj.')
    // A forced decision says nothing about certainty or a better move.
    expect(ids(one).filter((x) => x.startsWith('T'))).toEqual(['T2', 'T9'])
    expect(text(one, 'T9')).toBe('Pričakovani izid: −3 točke (običajna napaka ±12).')
  })

  it.each([
    [0.9, 'T3'],
    [0.8999, null],
    [0.5, null],
    [0.4999, 'T4'],
  ] as const)('π %f → %s', (pi, want) => {
    const got = ids(two(pi, 20, 1 - pi, 0)).filter((x) => x === 'T3' || x === 'T4')
    expect(got).toEqual(want ? [want] : [])
  })

  it('a certainty that rounds to 100 % is not called 100 %', () => {
    expect(text(two(0.9961, 0, 0.0039, 0), 'T3')).toBe('Agent je tu odločen: > 99 %.')
    expect(text(two(0.4, 0, 0.6, 0), 'T4')).toBe('Agent ni odločen: tej potezi da le 40 %.')
  })

  it.each([
    [CLOSE_CALL, 'T5'],
    [CLOSE_CALL - 0.001, 'T6'],
    [0, 'T6'],
    [-CLOSE_CALL + 0.001, 'T6'],
    [-CLOSE_CALL, 'T7'],
  ] as const)('margin %f → %s', (m, want) => {
    expect(ids({ ...EARLY, ...two(0.6, m, 0.4, 0) }).filter((x) => ['T5', 'T6', 'T7', 'T8'].includes(x))).toEqual([want])
  })

  it('the margin names the best other action with π of 1 % or more, never a rarer one', () => {
    expect(text(EARLY, 'T5')).toBe('Po oceni agenta je to za 10 točk bolje od poteze »pik dama«.')
    // At exactly 1 % an action counts; just under it does not.
    const at = (pi: number) => ({ ...EARLY, actions: [act(95, pi, 20), act(134, 0.19, 0), act(135, 0.8, 5)], choice: 135 })
    expect(text(at(0.01), 'T7')).toBe('Ocena vrednosti daje prednost potezi »tarok VI« za 15 točk, agent pa vseeno izbere svojo.')
    expect(text(at(0.0099), 'T7')).toBeNull()
    expect(ids(at(0.0099))).toContain('T6')
  })

  it('T8 when every other action is under 1 %', () => {
    const alone = { actions: [act(134, 0.005, 50), act(135, 0.995, 5)], choice: 135 }
    expect(ids(alone).filter((x) => x.startsWith('T'))).toEqual(['T1', 'T3', 'T8', 'T9'])
  })

  it('the points follow the Slovenian number', () => {
    const words = [1, 2, 3, 4, 5, 11, 101, 102, 0].map((q) => text(two(0.6, q, 0.4, q), 'T9')!.match(/: (.*) \(/)![1])
    expect(words).toEqual(['+1 točka', '+2 točki', '+3 točke', '+4 točke', '+5 točk', '+11 točk', '+101 točka', '+102 točki', '0 točk'])
    expect(text(two(0.6, -0.4, 0.4, 0), 'T9')).toContain(': 0 točk ')
  })
})

/** What the draws said, when the card is not the network's own. */
const found = (decider: PlayView['decider'], network: number): PlayView => ({ decider, network, draws: 32, pool: 0, guessed: false, better: 12, worse: 4, cards: [] })

describe('spec 040, criterion 11: the card is not the network’s own', () => {
  const ts = (over: Partial<Explanation>) => ids(over).filter((x) => x.startsWith('T'))

  it('T10 names the network’s card and both counts, the worse one too', () => {
    const over = { choice: 134, play: found('search', 135) }
    expect(text(over, 'T10')).toBe(
      'Mreža sama bi igrala: pik kralj. Agent je skrite karte 32-krat razdelil na novo in odigral vse možnosti do konca. Njegova karta je bila boljša 12-krat, slabša 4-krat, sicer enaka.',
    )
    // The network's certainty and margins are about its own card.
    expect(ts(over)).toEqual(['T1', 'T10', 'T9'])
    // Spec 044: 512 hands are dealt and 128 likelier ones are taken.
    const likely = { ...over, play: { ...over.play, draws: 128, pool: 512 } }
    expect(text(likely, 'T10')).toBe(
      'Mreža sama bi igrala: pik kralj. Agent je skrite karte 512-krat razdelil na novo, izbral 128 verjetnejših razdelitev in na njih odigral vse možnosti do konca. Njegova karta je bila boljša 12-krat, slabša 4-krat, sicer enaka.',
    )
    // Spec 046: 128 hands are dealt straight from the guess, without a pool.
    const guessed = { ...over, play: { ...over.play, draws: 128, guessed: true } }
    expect(text(guessed, 'T10')).toBe(
      'Mreža sama bi igrala: pik kralj. Agent je skrite karte 128-krat razdelil na novo, tako da so bile verjetnejše razdelitve pogostejše, in odigral vse možnosti do konca. Njegova karta je bila boljša 12-krat, slabša 4-krat, sicer enaka.',
    )
    // Hands picked from a pool follow the guess too; their sentence names the pool.
    expect(text({ ...likely, play: { ...likely.play, guessed: true } }, 'T10')).toBe(text(likely, 'T10'))
  })

  it('T11 names the rule: most points to a teammate, fewest to an opponent', () => {
    const actions = [act(132, 0.6, 1), act(134, 0.2, 1), act(135, 0.2, 1)]
    expect(text({ actions, choice: 135, play: found('points', 132) }, 'T11')).toContain('Štih gre soigralcu')
    expect(text({ actions, choice: 132, play: found('points', 135) }, 'T11')).toContain('Štih gre nasprotniku')
    expect(ts({ actions, choice: 135, play: found('points', 132) })).toEqual(['T1', 'T11', 'T9'])
  })

  it('a card the network gives under 1 % has no number', () => {
    expect(ts({ choice: 97, play: found('search', 135) })).toEqual(['T1', 'T10'])
  })

  it('where the network’s card stays, the sentences are as before', () => {
    expect(ids({ play: found('network', 135) })).toEqual(ids())
  })
})

describe('spec 047: a search before the first card left the network’s move', () => {
  const ts = (over: Partial<Explanation>) => ids(over).filter((x) => x.startsWith('T') || x === 'D1')
  const talon = { phase: 'talonPick' as const, actions: [act(17, 0.6, 9), act(18, 0.3, 2), act(19, 0.1, 1)] }
  const link = (card: number, pi: number) => ({ card, pi })

  it('T12 names the network’s move, and its certainty and margins stay out', () => {
    expect(text({ ...talon, choice: 18 }, 'T12')).toBe(
      `Mreža sama bi izbrala: ${slotLabel(17).toLowerCase()}. Agent je skrite karte večkrat razdelil na novo in odigral vse možnosti do konca. Njegova poteza je bila v povprečju boljša.`,
    )
    expect(ts({ ...talon, choice: 18 })).toEqual(['T1', 'T12', 'T9'])
    expect(ts({ ...talon, choice: 17 })).toEqual(['T1', 'T5', 'T9'])
  })

  it('a tie in the network is no other move', () => {
    const tie = { ...talon, actions: [act(17, 0.5, 9), act(18, 0.5, 9)] }
    expect(ts({ ...tie, choice: 18 })).not.toContain('T12')
  })

  it('a phase without a search has no such sentence', () => {
    expect(ts({ ...talon, phase: 'kingCall', choice: 18 })).not.toContain('T12')
  })

  it('a discard: only where the network’s first card stays in the hand', () => {
    const actions = [act(23, 0.7, 5), act(24, 0.2, 4), act(25, 0.1, 3)]
    const lay = (...cards: number[]) => ({ phase: 'discard' as const, actions, choice: 23 + cards[0], discardChain: cards.map((c) => link(c, 0.2)) })
    expect(ts(lay(1, 2))).toEqual(['T1', 'D1', 'T12', 'T9'])
    // Laid away too, only later: nothing is said about the network's own order.
    expect(ts(lay(1, 0))).toEqual(['T1', 'D1', 'T9'])
    expect(ts(lay(1))).toEqual(['T1', 'T12', 'T9'])
  })
})

describe('criterion 26: the partner and the facts', () => {
  it('P1 shares the possible seats only; a name from 50 % on', () => {
    expect(panel().partner.map((b) => [b.seat, b.share])).toEqual([
      [2, 0.5 / 0.7],
      [3, 0.2 / 0.7],
    ])
    expect(text({}, 'P1')).toBe('Soigralec je najverjetneje Zgornji.')
    expect(text({ partner: head([0, 0, 0.3, 0.3], [2, 3]) }, 'P1')).toBe('Soigralec je najverjetneje Zgornji.')
    const three: Partial<Explanation> = {
      role: 'declarer',
      declarer: 0,
      sides: [true, null, null, null],
      partner: head([0, 0.2, 0.21, 0.2], [1, 2, 3]),
    }
    expect(text(three, 'P1')).toBe('Agent še ne ve, kdo je partner.')
  })

  it('P1 leaves out a seat that a kontra showed on the other side', () => {
    const declarer: Partial<Explanation> = { role: 'declarer', declarer: 0, partner: head([0, 0.6, 0.2, 0.2], [1, 2, 3]) }
    expect(panel({ ...declarer, sides: [true, false, null, null] }).partner.map((b) => b.seat)).toEqual([2, 3])
    // With one seat left there is nothing to weigh.
    expect(ids({ ...declarer, sides: [true, false, false, null] })).not.toContain('P1')
  })

  it('the classes turn with the seat that decides', () => {
    // Seat 2: the classes 1, 2, 3 are the seats 3, 0, 1.
    const p = panel({ seat: 2, sides: [null, true, false, null], partner: head([0, 0.3, 0.6, 0.1], [3, 0]) })
    expect(p.partner.map((b) => b.seat)).toEqual([3, 0])
    expect(p.partner[1].share).toBeCloseTo(2 / 3)
    expect(t(p.layer1.find((c) => c.id === 'P1')!.key)).toBe('Soigralec si najverjetneje ti.')
  })

  it('P1 and M1 only while the teammate is hidden', () => {
    expect(panel().notes.map((c) => c.id)).toEqual(['M1', 'M2'])
    const known: Partial<Explanation> = { teammate: { kind: 'seat', seat: 2, public: true } }
    expect(ids(known)).not.toContain('P1')
    expect(panel(known).partner).toEqual([])
    expect(panel(known).notes.map((c) => c.id)).toEqual(['M2'])
  })

  it('M1 needs a measured role', () => {
    const none = explainPanel(play(), { ...SIGNALS, partner: { ...SIGNALS.partner, opponent: null } })
    expect(none.layer1.map((c) => c.id)).toContain('P1')
    expect(none.notes.map((c) => c.id)).toEqual(['M2'])
    const c = panel().notes[0]
    expect(t(c.key, c.params)).toBe('Agent ugane soigralca v 61 % primerov (merjeno na 1.600 igrah).')
  })

  it.each([
    ['an opponent in a two-against-two game', { teammate: { kind: 'seat', seat: 3, public: true } }, 'Soigralec: Desni.'],
    ['the declarer whose partner is known', { role: 'declarer', teammate: { kind: 'seat', seat: 3, public: true } }, 'Partner: Desni.'],
    ['the called partner', { role: 'partner', teammate: { kind: 'seat', seat: 1, public: false } }, 'Ti si partner.'],
    ['the called partner, another seat', { seat: 2, role: 'partner', teammate: { kind: 'seat', seat: 1, public: false } }, 'Zgornji je partner.'],
    ['the declarer who holds the called king', { role: 'declarer', teammate: { kind: 'alone', public: false } }, 'Igralec igra sam.'],
    ['solo', { contract: 4, teammate: { kind: 'alone', public: true } }, 'Igralec igra sam.'],
    ['berač', { contract: 7, teammate: { kind: 'alone', public: true } }, 'Igralec igra sam.'],
    ['klop', { contract: 0, declarer: null, role: 'noTeams', teammate: { kind: 'noTeams' } }, null],
    ['before the king call', { teammate: { kind: 'notFixed' } }, null],
    ['hidden', {}, null],
  ] as [string, Partial<Explanation>, string | null][])('F1: %s', (_, over, want) => {
    expect(text(over, 'F1')).toBe(want)
  })

  it('F2 and F3 once the contract is fixed', () => {
    const c = panel().layer1.filter((x) => x.id === 'F2' || x.id === 'F3')
    expect(c.map((x) => t(x.key, x.params))).toEqual(['Tarokov zunaj: 9.', 'Pagat: še zunaj.', 'Mond: v tvoji roki.', 'Škis: odigran.'])
    expect(ids({ contract: null })).not.toContain('F2')
    expect(ids({ contract: null })).not.toContain('F3')
    const other = panel({ seat: 2, facts: { taroksOut: 0, pagat: 'laidAway', mond: 'talon', skis: 'hand' } }).layer1.filter((x) => x.id === 'F3')
    expect(other.map((x) => t(x.key, x.params))).toEqual(['Pagat: založen.', 'Mond: v talonu.', 'Škis: v roki.'])
  })
})

describe('criterion 26: layer 2', () => {
  it('B1 a row per action of 1 % or more, by π; B2 the rest without numbers', () => {
    const p = panel(EARLY)
    expect(p.actions.map((r) => [r.slot, r.label, r.q, r.pi, r.choice])).toEqual([
      [135, 'pik kralj', '+12', '70 %', true],
      [134, 'pik dama', '+2', '29 %', false],
      [95, 'tarok VI', '+1', '1 %', false],
    ])
    expect(p.rare).toEqual([{ id: 'B2', slot: 97, label: 'tarok VIII', untrained: false, choice: false }])
  })

  it('the agent’s card is marked among the rare ones too, when the draws chose it', () => {
    const p = panel({ choice: 97, play: found('search', 135) })
    expect(p.actions.some((r) => r.choice)).toBe(false)
    expect(p.rare.filter((r) => r.choice).map((r) => r.slot)).toEqual([97])
  })

  it('a move of a rule the network was not trained with is listed as such', () => {
    const p = panel({ phase: 'bidding', contract: null, actions: [act(0, 1, 0), act(10, 0, 80, false)], choice: 0 })
    expect(p.rare).toEqual([{ id: 'B2', slot: 10, label: 'odprti berač', untrained: true, choice: false }])
  })

  it('B3 parts of 1 point or more, their sum, and never the training-only part', () => {
    const p = panel({ value: [10.2, -3.4, 0.999, 1, 0, 0, 0, -1.6, 0, 44] })
    expect(p.parts.map((r) => [r.part, r.value])).toEqual([
      [0, '+10'],
      [1, '−3'],
      [3, '+1'],
      [7, '−2'],
    ])
    expect(p.total).toBe('+6')
    expect(panel({ value: [0.5, 0, 0, 0, 0, 0, 0, 0, 0, 70] })).toMatchObject({ parts: [], total: null })
  })

  it('M2 with the phase’s own error', () => {
    const c = panel({ phase: 'discard', choice: 68, actions: [act(68, 1, 0)] }).notes.find((x) => x.id === 'M2')!
    expect(t(c.key, c.params)).toBe('Ocena izida se v tej fazi v povprečju zmoti za 17 točk.')
  })
})

describe('D365 (Batch 69 B): card play shows no points per move and no difference', () => {
  it.each([CLOSE_CALL, 0, -CLOSE_CALL])('margin %f: none of T5, T6 and T7', (m) => {
    const got = ids(two(0.6, m, 0.4, 0))
    expect(got.filter((x) => ['T5', 'T6', 'T7'].includes(x))).toEqual([])
    // The certainty and the expected result of the deal stay.
    expect(got).toContain('T9')
  })

  it('layer 2 keeps the share of each move, without its estimate', () => {
    const p = panel()
    expect(p.actions.map((r) => [r.pi, r.q])).toEqual([
      ['70 %', null],
      ['29 %', null],
      ['1 %', null],
    ])
    expect(t(p.actionsNote)).toBe('V odstotkih, kako pogosto jo agent izbere.')
    expect(p.parts.length).toBeGreaterThan(0)
  })

  it('every other phase keeps both', () => {
    const p = panel(EARLY)
    expect(p.actions.every((r) => r.q !== null)).toBe(true)
    expect(t(p.actionsNote)).toBe('V odstotkih, kako pogosto jo agent izbere. Na koncu vrstice ocenjeni izid v točkah.')
  })
})

describe('the sentence of every phase', () => {
  it.each([
    ['bidding', 0, 'Agent bi rekel: naprej.'],
    ['bidding', 5, 'Agent bi licitiral: solo tri.'],
    ['contractChoice', 3, 'Agent bi izbral igro: dve.'],
    ['kingCall', 15, 'Agent bi klical: pikov kralj.'],
    ['talonPick', 18, 'Agent bi vzel: kupček 2.'],
    ['announcements', 77, 'Agent bi napovedal: trula.'],
    ['announcements', 82, 'Agent bi rekel: kontra · igra.'],
    ['announcements', 88, 'Agent bi rekel: brez nove napovedi.'],
    ['announcements', 89, 'Agent bi zvišal v barvni valat.'],
  ] as const)('%s %i', (phase, slot, want) => {
    const other = slot === 0 ? 1 : slot - 1
    expect(text({ phase, choice: slot, actions: [act(slot, 0.6, 1), act(other, 0.4, 0)] }, 'T1')).toBe(want)
  })

  it('a kontra has the name of its level', () => {
    const re = { phase: 'announcements' as const, kontra: [1, 0, 0, 0, 0, 0], choice: 82, actions: [act(82, 0.6, 1), act(88, 0.4, 0)] }
    expect(text(re, 'T1')).toBe('Agent bi rekel: re · igra.')
  })

  it('the discards are the whole chain; the numbers are those of the first card (open point J)', () => {
    const d: Partial<Explanation> = {
      phase: 'discard',
      choice: 53,
      actions: [act(53, 0.7, 4), act(54, 0.3, -9)],
      discardChain: [
        { card: 30, pi: 0.7 },
        { card: 38, pi: 0.9 },
      ],
    }
    expect(text(d, 'T1')).toBe('Agent bi založil: karo 4, pik 7.')
    expect(text(d, 'D1')).toBe('Ocene spodaj veljajo za prvo karto: karo 4.')
    expect(ids({ ...d, discardChain: [d.discardChain![0]] })).not.toContain('D1')
    expect(panel(d).marks).toEqual([53, 61])
    expect(panel().marks).toEqual([135])
  })

  it('after the deal the played action is named, with no loss', () => {
    expect(text({ taken: 134 }, 'R1')).toBe('Odigrano: pik dama.')
    expect(ids()).not.toContain('R1')
  })
})

describe('criterion 15: a label for each of the 144 action slots', () => {
  it('is Slovenian text, never a number', () => {
    const labels = Array.from({ length: 144 }, (_, s) => slotLabel(s))
    for (const [s, l] of labels.entries()) expect(l, `slot ${s}`).toMatch(/[a-zšžč]{3}/i)
    expect(slotLabel(23 + 21)).toBe('škis')
    expect(slotLabel(90)).toBe('tarok I')
    // Within a group every label is its own.
    for (const [a, b] of [[0, 13], [13, 17], [17, 23], [23, 77], [77, 82], [82, 88], [90, 144]])
      expect(new Set(labels.slice(a, b)).size, `slots ${a} to ${b - 1}`).toBe(b - a)
  })
})
