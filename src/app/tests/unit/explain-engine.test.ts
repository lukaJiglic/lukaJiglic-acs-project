// Spec 025, criteria 4, 7 to 9 and 12 through the real WASM module under
// Node: the JSON against its TypeScript type, the requests of the host and
// their refusals, the record indices of the review, a version 2 network.
import { afterAll, describe, expect, it } from 'vitest'
import { EngineHost, HostError } from '../../src/engine/host'
import type { RequestBody } from '../../src/engine/protocol'
import type {
  CardAgainst,
  DealReview,
  DiscardLink,
  ExplainedAction,
  Explanation,
  Facts,
  PartnerHead,
  Phase,
  PlayView,
  Role,
  TableState,
  Teammate,
  TrulaPlace,
} from '../../src/engine/types'
import { SHIPPED_SIGNALS } from '../../src/model/shipped'
import type { Level } from '../../src/stores/table'
import { loadModule, modelFile } from './engine-helper'

/** Whole deals with the network at every decision: more than the default 5 s on a busy machine. */
const SLOW = 120_000

const hosts: EngineHost[] = []
afterAll(() => hosts.forEach((h) => h.dispose()))

function host(bytes: Uint8Array | null = modelFile().bytes): EngineHost {
  const h = new EngineHost(loadModule())
  hosts.push(h)
  if (bytes) h.setModel(bytes, 'tarok-c6', modelFile().sha256, SHIPPED_SIGNALS)
  return h
}
let shared: EngineHost | null = null
const c1 = () => (shared ??= host())

const ask = <T>(h: EngineHost, body: RequestBody) => structuredClone(h.handle({ ...body, id: 1 })) as T

function refusal(h: EngineHost, body: RequestBody): HostError {
  try {
    h.handle({ ...body, id: 1 })
  } catch (err) {
    expect(err).toBeInstanceOf(HostError)
    return err as HostError
  }
  throw new Error(`${body.kind} was not refused`)
}

/**
 * Plays the live deal to its end. The user plays the agent's choice, and a
 * discard is the whole chain in one act, as the app sends it.
 */
function playDeal(h: EngineHost, state: TableState, seen: (e: Explanation, s: TableState) => void): TableState {
  let s = state
  while (!s.isOver) {
    if (s.toAct !== 0) {
      s = ask<TableState>(h, { kind: 'botStep' })
      continue
    }
    const e = ask<Explanation>(h, { kind: 'explain' })
    seen(e, s)
    const slots = e.discardChain ? e.discardChain.map((l) => 23 + l.card) : [e.choice]
    s = ask<TableState>(h, { kind: 'apply', slots })
  }
  return s
}

// ---- The type at run time. Each checker has exactly the keys of its type:
// a field added to the type alone, or to the JSON alone, fails here. ----

type Check = (v: unknown, at: string) => void
type Shape<T> = { [K in keyof Required<T>]: Check }

function object<T>(shape: Shape<T>): Check {
  return (v, at) => {
    expect(v, at).toBeTypeOf('object')
    expect(Object.keys(v as object).sort(), at).toEqual(Object.keys(shape).sort())
    for (const [k, check] of Object.entries(shape) as [string, Check][]) {
      check((v as Record<string, unknown>)[k], `${at}.${k}`)
    }
  }
}
const int =
  (min: number, max: number): Check =>
  (v, at) => {
    expect(Number.isInteger(v), `${at}: ${v}`).toBe(true)
    expect(v as number, at).toBeGreaterThanOrEqual(min)
    expect(v as number, at).toBeLessThanOrEqual(max)
  }
const finite: Check = (v, at) => expect(Number.isFinite(v), `${at}: ${v}`).toBe(true)
const share: Check = (v, at) => {
  finite(v, at)
  expect(v as number, at).toBeGreaterThanOrEqual(0)
  expect(v as number, at).toBeLessThanOrEqual(1)
}
const bool: Check = (v, at) => expect(v, at).toBeTypeOf('boolean')
const oneOf =
  <T extends string>(all: Record<T, true>): Check =>
  (v, at) =>
    expect(Object.keys(all), at).toContain(v)
const orNull =
  (check: Check): Check =>
  (v, at) => {
    if (v !== null) check(v, at)
  }
const list =
  (check: Check, length?: number): Check =>
  (v, at) => {
    expect(Array.isArray(v), at).toBe(true)
    if (length !== undefined) expect(v, at).toHaveLength(length)
    ;(v as unknown[]).forEach((x, i) => check(x, `${at}[${i}]`))
  }

const seat = int(0, 3)
const place = oneOf<TrulaPlace>({ hand: true, played: true, laidAway: true, talon: true, out: true })
const teammate: Check = (v, at) => {
  const named: Check = () => {}
  const shapes: { [K in Teammate['kind']]: Shape<Extract<Teammate, { kind: K }>> } = {
    notFixed: { kind: named },
    noTeams: { kind: named },
    alone: { kind: named, public: bool },
    seat: { kind: named, seat, public: bool },
    hidden: { kind: named },
  }
  const kind = (v as Teammate).kind
  expect(Object.keys(shapes), at).toContain(kind)
  object(shapes[kind] as Shape<object>)(v, at)
}

const explanation = object<Explanation>({
  decision: int(0, 200),
  phase: oneOf<Exclude<Phase, 'over'>>({
    bidding: true,
    contractChoice: true,
    kingCall: true,
    talonPick: true,
    discard: true,
    announcements: true,
    play: true,
  }),
  seat,
  level: orNull(oneOf<'user' | Level>({ user: true, random: true, rules: true, net: true })),
  declarer: orNull(seat),
  contract: orNull(int(0, 11)),
  kontra: list(int(0, 4), 6),
  actions: list(object<ExplainedAction>({ slot: int(0, 143), pi: share, q: finite, choosable: bool })),
  choice: int(0, 143),
  play: orNull(
    object<PlayView>({
      decider: oneOf<PlayView['decider']>({ network: true, points: true, search: true }),
      network: int(0, 143),
      draws: int(0, 128),
      pool: int(0, 512),
      guessed: bool,
      better: int(0, 128),
      worse: int(0, 128),
      cards: list(object<CardAgainst>({ slot: int(0, 143), loss: finite, error: finite, better: int(0, 128), worse: int(0, 128) })),
    }),
  ),
  discardChain: orNull(list(object<DiscardLink>({ card: int(0, 53), pi: share }))),
  value: list(finite, 10),
  partner: object<PartnerHead>({ raw: list(finite, 4), p: list(share, 4), possible: list(seat) }),
  role: orNull(oneOf<Role>({ declarer: true, partner: true, opponent: true, noTeams: true })),
  teammate,
  sides: list(orNull(bool), 4),
  facts: object<Facts>({ taroksOut: int(0, 22), pagat: place, mond: place, skis: place }),
  taken: orNull(int(0, 143)),
})

describe('spec 025, criterion 4: the JSON of explain is its TypeScript type', () => {
  it('in every phase of seeded deals, live and from the record', () => {
    const h = c1()
    const phases = new Set<string>()
    for (let seed = 1; seed <= 30 && phases.size < 7; seed++) {
      const live: Explanation[] = []
      const start = ask<TableState>(h, { kind: 'start', seed: String(seed), level: 'rules' })
      const s = playDeal(h, start, (e, before) => {
        explanation(e, `seed ${seed}, decision ${e.decision}`)
        expect(e.actions.map((a) => a.slot)).toEqual(before.legal)
        expect(e.level).toBe('user')
        expect(e.taken).toBeNull()
        phases.add(e.phase)
        live.push(e)
      })
      const record = s.result!.record
      // Criterion 7, through the module: the record gives the same numbers.
      for (const e of live.slice(0, 5)) {
        const again = ask<Explanation>(h, { kind: 'explainRecord', record, decision: e.decision })
        explanation(again, `record, decision ${e.decision}`)
        expect(again).toEqual({ ...e, taken: JSON.parse(record).decisions[e.decision].chosen })
      }
    }
    expect([...phases].sort()).toEqual(
      ['announcements', 'bidding', 'contractChoice', 'discard', 'kingCall', 'play', 'talonPick'],
    )
  }, SLOW)
})

describe('spec 025, criterion 9: the requests of the host', () => {
  it('without a model both answer noModel, with or without a session', () => {
    const h = host(null)
    expect(refusal(h, { kind: 'explain' }).code).toBe('noModel')
    expect(refusal(h, { kind: 'explainRecord', record: '{}', decision: 0 }).code).toBe('noModel')
    ask(h, { kind: 'start', seed: '5', level: 'rules' })
    expect(refusal(h, { kind: 'explain' }).code).toBe('noModel')
  })

  it('explain without a session answers noSession', () => {
    expect(refusal(host(), { kind: 'explain' }).code).toBe('noSession')
  })

  it('explain refuses when a bot is to act and when the deal is over; the table stays as it is', () => {
    const h = c1()
    let s = ask<TableState>(h, { kind: 'start', seed: '5', level: 'rules' })
    while (s.toAct === 0) s = ask(h, { kind: 'apply', slots: [s.legal[0]] })
    const bot = refusal(h, { kind: 'explain' })
    expect(bot.code).toBe('other')
    expect(bot.message).toMatch(/not the user/)
    expect(ask<TableState>(h, { kind: 'state' })).toEqual(s)
    playDeal(h, s, (_, before) => {
      // A hint changes nothing at the table; it is only counted (criterion 20).
      const after = ask<TableState>(h, { kind: 'state' })
      expect(after.info.hints).toBeGreaterThan(0)
      const plain = (s: TableState) => ({ ...s, botMove: undefined, snapshot: undefined, info: { ...s.info, hints: undefined } })
      expect(plain(after)).toEqual(plain(before))
    })
    expect(refusal(h, { kind: 'explain' }).message).toMatch(/over/)
  })

  it('explainRecord needs no session, takes the level, and refuses a broken record and a missing decision', () => {
    const played = c1()
    const s = ask<TableState>(played, { kind: 'start', seed: '6', level: 'net' })
    const record = playDeal(played, s, () => {}).result!.record
    const decisions = JSON.parse(record).decisions as { seat: number; chosen: number }[]
    const h = host()
    const bot = decisions.findIndex((d) => d.seat !== 0)
    const e = ask<Explanation>(h, { kind: 'explainRecord', record, decision: bot, level: 'net' })
    explanation(e, 'a bot')
    expect(e).toMatchObject({ seat: decisions[bot].seat, level: 'net', taken: decisions[bot].chosen })
    // The bot of the level net, at T = 0, took what the panel calls its choice.
    expect(e.choice).toBe(e.taken)
    expect(ask<Explanation>(h, { kind: 'explainRecord', record, decision: bot }).level).toBeNull()
    for (const decision of [decisions.length, -1, 1.5]) {
      expect(refusal(h, { kind: 'explainRecord', record, decision }).message).toMatch(/decision/)
    }
    const broken = JSON.stringify({ ...JSON.parse(record), entries: [1, 2, 3, 4] })
    expect(refusal(h, { kind: 'explainRecord', record: broken, decision: 0 }).code).toBe('replay')
  })
})

describe('spec 025, criterion 8: the review names the decision of each row', () => {
  it('the indices point at the record', () => {
    const h = c1()
    for (const seed of ['7', '8', '9']) {
      const s = ask<TableState>(h, { kind: 'start', seed, level: 'rules' })
      const record = playDeal(h, s, () => {}).result!.record
      const decisions = JSON.parse(record).decisions as { seat: number; chosen: number }[]
      const r = ask<DealReview>(h, { kind: 'review', record })
      expect(Object.keys(r.decisions).sort()).toEqual(['discards', 'events', 'silent', 'tricks'])
      expect(r.decisions.events).toHaveLength(r.events.length)
      r.decisions.events.forEach((k, i) => {
        if (k !== null) expect(decisions[k].seat).toBe(r.events[i].seat)
      })
      expect(r.decisions.discards.map((k) => decisions[k].chosen - 23)).toEqual(r.discards)
      expect(r.decisions.tricks.map((t) => t.map((k) => decisions[k].chosen - 90))).toEqual(r.tricks.map((t) => t.cards))
      for (const x of r.decisions.silent) expect(decisions[x.decision]).toMatchObject({ seat: x.seat, chosen: 88 })
      expect(r.decisions.silent.length).toBeLessThanOrEqual(4)
    }
  }, SLOW)
})

describe('spec 025, criterion 12: a network of encoding version 2', () => {
  /** tarok-c6's bytes with the header's encoding version changed; nothing else. */
  function asVersion(version: number): Uint8Array {
    const bytes = modelFile().bytes.slice()
    const length = Number(new DataView(bytes.buffer).getBigUint64(0, true))
    const header = new TextDecoder().decode(bytes.subarray(8, 8 + length))
    const changed = header.replace(/("encoding_version":\s*)"1"/, `$1"${version}"`)
    expect(changed).not.toBe(header)
    bytes.set(new TextEncoder().encode(changed), 8)
    return bytes
  }

  it('loads, plays a whole deal, and explain returns cards of the hand', () => {
    const h = host(asVersion(2))
    let cards = 0
    const live = new Map<number, Explanation>()
    const start = ask<TableState>(h, { kind: 'start', seed: '12', level: 'net' })
    const s = playDeal(h, start, (e, before) => {
      explanation(e, `decision ${e.decision}`)
      const hand = before.view.hand
      expect(e.actions.map((a) => a.slot)).toEqual(before.legal)
      expect(before.legal).toContain(e.choice)
      if (e.phase === 'play') {
        cards++
        expect(hand).toContain(e.choice - 90)
      }
      for (const l of e.discardChain ?? []) expect(hand).toContain(l.card)
      live.set(e.decision, e)
    })
    expect(s.isOver).toBe(true)
    expect(cards).toBeGreaterThan(5)
    // The same from the record. At the bots' seats the choice is what they
    // played: the bots and the panel map the suits alike.
    const record = s.result!.record
    const decisions = JSON.parse(record).decisions as { seat: number; chosen: number }[]
    let otherwise = 0
    decisions.forEach((d, decision) => {
      // The user's own, and a third of the bots': a whole prefix each.
      if (d.seat !== 0 && decision % 3) return
      const e = ask<Explanation>(h, { kind: 'explainRecord', record, decision, level: 'net' })
      if (live.has(decision)) expect(e).toEqual({ ...live.get(decision)!, taken: d.chosen })
      if (d.seat !== 0) expect(e.choice).toBe(d.chosen)
      const plain = ask<Explanation>(c1(), { kind: 'explainRecord', record, decision, level: 'net' })
      if (plain.actions.some((a, i) => a.pi !== e.actions[i].pi)) otherwise++
    })
    // The same weights answer otherwise: version 2 really reads another order.
    expect(otherwise).toBeGreaterThan(5)
  }, SLOW)

  it('a file of an unknown version is refused', () => {
    expect(() => host(asVersion(3))).toThrow(/encoding/)
  })
})
