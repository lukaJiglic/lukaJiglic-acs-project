// Spec 028, criteria 9 and 11: the triggers of the eleven rule cards, one
// test per card on a seeded deal of the real engine, and the texts by the
// rules in force. Written from the trigger table of the spec before the code.
// @vitest-environment node
import { appendFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { EngineHost } from '../../src/engine/host'
import type { TableState } from '../../src/engine/types'
import { RULE_CARDS, ruleCard, triggered, type RuleCardId } from '../../src/game/rule-cards'
import { SLOT } from '../../src/game/slots'
import { DEFAULT_RULES, ENGINE_TOGGLES, PRESETS, ROWS, rulesText, type RuleValues } from '../../src/lib/rules'
import { loadModule, Picker } from './engine-helper'

const [PAGAT, MOND, SKIS] = [0, 20, 21]
const [KLOP, TRI, BERAC, SOLO_BREZ, ODPRTI, BARVNI, VALAT] = [0, 1, 7, 8, 9, 10, 11]
const [KRALJ_ULTIMO, PAGAT_ULTIMO, ANNOUNCED_VALAT] = [2, 3, 4]

interface Way {
  /** What the user does wherever it is legal, the first of the list first. The rest is the picker's. */
  prefer?: number[]
  /** The same in deal 1, where it differs. */
  first?: number[]
  rules?: RuleValues
  level?: 'random' | 'rules'
  /** How many deals of the session; the user passes in the others. */
  deals?: number
}

/** The slots of the plays of `cards`: led out as soon as they may be. */
const plays = (...cards: number[]) => cards.map(SLOT.play)

/** Every state of a session's deals, as the page gets them, from its start. */
function session(seed: number, way: Way): TableState[] {
  const h = new EngineHost(loadModule())
  let id = 0
  const req = (body: object) => h.handle({ ...(body as { kind: 'state' }), id: ++id }) as TableState
  const pick = new Picker(BigInt(seed))
  let st = req({ kind: 'start', seed: String(seed), level: way.level ?? 'random', rules: rulesText(way.rules ?? DEFAULT_RULES) })
  const states = [st]
  for (let deal = 1; ; deal++) {
    while (!st.isOver) {
      if (st.toAct === 0) {
        const wish = (deal === 1 && way.first ? way.first : way.prefer)?.find((s) => st.legal.includes(s))
        st = req({ kind: 'apply', slots: [wish ?? st.legal[pick.index(st.legal.length)]] })
      } else st = req({ kind: 'botStep' })
      states.push(st)
    }
    if (deal >= (way.deals ?? 1)) break
    st = req({ kind: 'nextDeal' })
    states.push(st)
  }
  h.dispose()
  return states
}

const last = (states: TableState[]) => states[states.length - 1]
const fires = (states: TableState[], k: number) => triggered(k === 0 ? null : states[k - 1], states[k])

/** The first deal from `from` in which `there` holds in some state. `from` is the seed found; the search survives a change of the bots. */
function find(from: number, way: Way, there: (s: TableState, states: TableState[]) => boolean): { states: TableState[]; at: number } {
  for (let seed = from; seed < from + 3000; seed++) {
    const states = session(seed, way)
    const at = states.findIndex((s) => there(s, states))
    if (at > 0) {
      if (process.env.SEEDS) appendFileSync(process.env.SEEDS, `${expect.getState().currentTestName}: ${seed}\n`)
      return { states, at }
    }
  }
  throw new Error('no such deal')
}

/** The card fires at the first state that holds the situation, and at none before it. */
function firesFirstAt(id: RuleCardId, { states, at }: { states: TableState[]; at: number }) {
  expect(fires(states, at)).toContain(id)
  for (let k = 0; k < at; k++) expect(fires(states, k), `state ${k}`).not.toContain(id)
}

const trick = (s: TableState) => s.view.tricks[s.view.tricks.length - 1]
const holds = (s: TableState, ...cards: number[]) => !!trick(s) && cards.every((c) => trick(s).cards.includes(c))
/** A part of the result sheet that somebody writes. */
const written = (s: TableState, part: number) => !!s.result?.parts.some((p) => p[part] !== 0)
const QUIET = [SLOT.done]
/** A normal game with a called king: tri only comes to the forehand after three passes. */
const NORMAL = [2, 3, TRI].map(SLOT.bid)

describe('criterion 11: one test per card, on a seeded deal', () => {
  it('klop: the auction ends in klop', () => {
    const deal = find(1, { prefer: [SLOT.pass, SLOT.bid(KLOP)], level: 'rules' }, (s) => s.view.contract === KLOP)
    firesFirstAt('klop', deal)
    expect(fires(deal.states, deal.at)).toEqual(['klop'])
  })

  it('berač, and odprti berač where it is allowed', () => {
    firesFirstAt('berac', find(1, { prefer: [SLOT.bid(BERAC)] }, (s) => s.view.contract === BERAC))
    firesFirstAt('berac', find(1, { prefer: [SLOT.bid(ODPRTI)], rules: PRESETS.pagat }, (s) => s.view.contract === ODPRTI))
  })

  it('the called king lies in the talon, once it is turned up', () => {
    const deal = find(1, { prefer: NORMAL, level: 'rules' }, (s) => !!s.view.talon && s.view.calledKing !== null && s.view.talon.includes(s.view.calledKing))
    firesFirstAt('kralj-v-talonu', deal)
    // A king that is called and lies elsewhere fires nothing.
    const other = find(1, { prefer: NORMAL, level: 'rules' }, (s) => s.isOver && s.view.calledKing !== null && !s.view.talon!.includes(s.view.calledKing))
    other.states.forEach((_, k) => expect(fires(other.states, k)).not.toContain('kralj-v-talonu'))
  })

  it('the talon cards left to the opponents: a packet was taken', () => {
    const deal = find(1, { prefer: NORMAL, level: 'rules' }, (s) => s.view.takenPacket !== null)
    firesFirstAt('ostanek-talona', deal)
  })

  it('kontra: the user or a bot says it', () => {
    firesFirstAt('kontra', find(1, { prefer: [SLOT.pass, SLOT.kontra(0)] }, (s) => s.view.kontra.some((l) => l > 0)))
  })

  it('trula in one trick', () => {
    const deal = find(1, { prefer: plays(SKIS, MOND, PAGAT) }, (s) => holds(s, SKIS, MOND, PAGAT) && s.view.contract !== BARVNI)
    firesFirstAt('trula-v-stihu', deal)
  })

  it('mondfang: the mond falls in a trick with the škis', () => {
    const deal = find(1, { prefer: [...NORMAL, ...plays(MOND, SKIS)], level: 'rules' }, (s) => holds(s, SKIS, MOND) && !holds(s, PAGAT) && s.view.contract! >= TRI && s.view.contract! < BERAC)
    firesFirstAt('mondfang', deal)
    expect(last(deal.states).result!.parts.some((p) => p[7] !== 0)).toBe(true)
  })

  it('kralj ultimo: announced, or made or lost silently', () => {
    firesFirstAt('kralj-ultimo', find(1, { prefer: [SLOT.announce(KRALJ_ULTIMO)], level: 'rules' }, (s) => s.view.announced[KRALJ_ULTIMO] !== null))
    const silent = find(1, { prefer: [...NORMAL, ...QUIET], level: 'rules' }, (s) => written(s, 4) && s.view.announced[KRALJ_ULTIMO] === null)
    expect(trick(last(silent.states)).cards).toContain(last(silent.states).view.calledKing)
    firesFirstAt('kralj-ultimo', silent)
  })

  it('pagat ultimo: announced, or made or lost silently', () => {
    firesFirstAt('pagat-ultimo', find(1, { prefer: [SLOT.announce(PAGAT_ULTIMO)], level: 'rules' }, (s) => s.view.announced[PAGAT_ULTIMO] !== null))
    const silent = find(1, { prefer: [...NORMAL, ...QUIET], level: 'rules' }, (s) => written(s, 5) && s.view.announced[PAGAT_ULTIMO] === null)
    expect(trick(last(silent.states)).cards).toContain(PAGAT)
    firesFirstAt('pagat-ultimo', silent)
  })

  it('valat: the contract, or announced', () => {
    firesFirstAt('valat', find(1, { prefer: [SLOT.bid(VALAT)] }, (s) => s.view.contract === VALAT))
    firesFirstAt('valat', find(1, { prefer: [...NORMAL, SLOT.announce(ANNOUNCED_VALAT)], level: 'rules' }, (s) => s.view.announced[ANNOUNCED_VALAT] !== null))
  })

  it('valat: made silently, read from the result sheet', () => {
    // Twelve tricks to one side are too rare for a search: the sheet of a real deal says it.
    const { states } = find(1, { prefer: [...NORMAL, ...QUIET], level: 'rules' }, (s) => s.isOver && s.view.contract! >= TRI && s.view.contract! < BERAC && s.view.announced[ANNOUNCED_VALAT] === null)
    const [before, after] = [states[states.length - 2], structuredClone(last(states))]
    expect(triggered(before, after)).not.toContain('valat')
    after.result!.parts[0][6] = 250
    expect(triggered(before, after)).toContain('valat')
  })

  it('radelc: every seat gets one at the end of a klop', () => {
    const deal = find(1, { prefer: [SLOT.pass, SLOT.bid(KLOP)], level: 'rules' }, (s) => s.view.contract === KLOP && s.isOver)
    firesFirstAt('radelc', deal)
    expect(last(deal.states).result!.radelciAfter).toEqual([1, 1, 1, 1])
  })

  it('radelc: an entry doubled without a win is one too', () => {
    // Deal 1 gives every seat a radelc, deal 2 is lost by a declarer who has one.
    const lost = (s: TableState) => s.info.deal === 2 && !!s.result && s.result.doubled.some(Boolean) && !s.result.declarerWon && s.view.contract! < BERAC && !written(s, 6)
    const { states } = find(1, { first: [SLOT.bid(VALAT)], prefer: [...NORMAL, ...QUIET], level: 'rules', deals: 2 }, lost)
    expect(last(states).result!.radelciAfter).toEqual(last(states).result!.radelciBefore)
    expect(fires(states, states.length - 1)).toContain('radelc')
  })
})

describe('criterion 11: what does not fire', () => {
  it('no mondfang where the contract does not charge for it', () => {
    const both = (contract: number, way: Way) => {
      const { states, at } = find(1, way, (s) => s.view.contract === contract && holds(s, SKIS, MOND))
      expect(fires(states, at)).not.toContain('mondfang')
    }
    both(KLOP, { prefer: [SLOT.pass, SLOT.bid(KLOP), ...plays(MOND, SKIS)], level: 'rules' })
    both(BERAC, { prefer: [SLOT.bid(BERAC), ...plays(MOND, SKIS)] })
  })

  it('solo brez charges for it', () => {
    const { states, at } = find(1, { prefer: [SLOT.bid(SOLO_BREZ), ...plays(MOND, SKIS)] }, (s) => s.view.contract === SOLO_BREZ && holds(s, SKIS, MOND) && !holds(s, PAGAT))
    expect(fires(states, at)).toEqual(['mondfang'])
  })

  it('S22: no mondfang when the pagat takes the trula trick', () => {
    // S40 b, so the pagat takes it in any order.
    const way = (S22: string): Way => ({ prefer: [...NORMAL, ...plays(SKIS, MOND, PAGAT)], level: 'rules', rules: { ...DEFAULT_RULES, S40: 'b', S22 } })
    const there = (s: TableState) => holds(s, SKIS, MOND, PAGAT) && s.view.contract! >= TRI && s.view.contract! < BERAC
    const charged = find(1, way('a'), there)
    expect(fires(charged.states, charged.at)).toEqual(['trula-v-stihu', 'mondfang'])
    const free = find(1, way('b'), there)
    expect(fires(free.states, free.at)).toEqual(['trula-v-stihu'])
  })

  it('a raise to barvni valat is no valat, and its suit tricks hold no trula rule', () => {
    const { states } = find(1, { prefer: [SLOT.barvniValat, SLOT.bid(4)], rules: PRESETS.pagat }, (s) => s.isOver && s.view.contract === BARVNI)
    states.forEach((_, k) => expect(fires(states, k)).not.toContain('valat'))
    // A trula on a led suit, laid over the last trick of the real deal.
    const [before, after] = [states[states.length - 2], structuredClone(last(states))]
    const tr = trick(after)
    tr.cards = [30, SKIS, MOND, PAGAT]
    expect(triggered(before, after)).not.toContain('trula-v-stihu')
    tr.cards = [5, SKIS, MOND, PAGAT]
    expect(triggered(before, after)).toContain('trula-v-stihu')
  })

  it('nothing at the start, at the next deal, or when a state is read again', () => {
    const states = session(3, { prefer: [SLOT.pass], deals: 3 })
    states.forEach((s, k) => {
      if (k === 0 || states[k - 1].info.deal !== s.info.deal) expect(fires(states, k)).toEqual([])
      expect(triggered(null, s)).toEqual([])
      expect(triggered(s, s)).toEqual([])
    })
    // The same deal number of another session.
    const other = last(session(4, { prefer: [SLOT.pass] }))
    expect(triggered(states[0], other)).toEqual([])
  })

  it('the state holds no other hand than the learner’s (reading 2)', () => {
    // What a trigger can read is what the page holds: the hands are not in it.
    for (const s of session(5, {})) {
      const text = JSON.stringify({ ...s, snapshot: '', result: null })
      expect(text).not.toContain('"hands"')
      expect(s.view.userSeat).toBe(0)
    }
  })
})

describe('two at once', () => {
  it('come in the order of the table in the spec', () => {
    const { states, at } = find(1, { prefer: [...NORMAL, ...plays(SKIS, MOND, PAGAT)], level: 'rules' }, (s) => holds(s, SKIS, MOND, PAGAT) && s.view.contract! >= TRI && s.view.contract! < BERAC)
    expect(fires(states, at).slice(0, 2)).toEqual(['trula-v-stihu', 'mondfang'])
    expect(RULE_CARDS).toHaveLength(11)
  })
})

describe('criterion 9: the texts by the rules in force', () => {
  const text = (id: RuleCardId, change: Partial<RuleValues> = {}) => ruleCard(id, { ...DEFAULT_RULES, ...change }).sentences.join(' ')

  it('every card has a title and two or three sentences, under every value of every toggle', () => {
    for (const id of RULE_CARDS) {
      for (const toggle of ENGINE_TOGGLES) {
        for (const { letter } of ROWS[toggle].options) {
          const { title, sentences } = ruleCard(id, { ...DEFAULT_RULES, [toggle]: letter })
          expect(title.length).toBeGreaterThan(3)
          expect(sentences.length, `${id} ${toggle}=${letter}`).toBeGreaterThanOrEqual(2)
          expect(sentences.length).toBeLessThanOrEqual(3)
          for (const s of sentences) expect(s).toMatch(/^[A-ZČŠŽ].*\.$/)
          expect(sentences.join(' ')).not.toMatch(/[[\]—]/)
        }
      }
    }
  })

  it.each<[RuleCardId, Partial<RuleValues>, RegExp, RegExp]>([
    ['klop', { S28: 'a' }, /35 točk ali več/, /več kot 35 točk/],
    ['klop', { S25: 'b' }, /zaokrožene na 5/, /minus svoje točke\./],
    ['berac', { S6: 'a' }, /izgubljena in končana/, /odprti berač pa 90/],
    ['ostanek-talona', { S29: 'b' }, /−20/, /−21/],
    ['mondfang', { S29: 'b' }, /−20/, /−21/],
    ['mondfang', { S22: 'b' }, /ali če štih s trulo/, /ne pa, če štih s trulo/],
    ['kontra', { S18: 'b' }, /mort ×16/, /višje pa ne gre/],
    ['trula-v-stihu', { S40: 'b' }, /samo, če pade za škisom/, /v katerem koli vrstnem redu/],
    ['kralj-ultimo', { S15: 'b' }, /napovedani 20\./, /25 in 50/],
    ['pagat-ultimo', { S41: 'a' }, /samo tisti/, /zapiše igralčeva stran/],
    ['radelc', { S32: 'b' }, /vsakem valatu/, /Po vsakem klopu/],
    ['radelc', { S32: 'c' }, /dobijo vsi štirje/, /radelcev ni/],
    ['radelc', { S33: 'b' }, /Zmaga izbriše/, /Vsaka taka igra izbriše/],
  ])('%s under %o', (id, change, byDefault, changed) => {
    expect(text(id)).toMatch(byDefault)
    expect(text(id)).not.toMatch(changed)
    expect(text(id, change)).toMatch(changed)
    expect(text(id, change)).not.toMatch(byDefault)
  })
})
