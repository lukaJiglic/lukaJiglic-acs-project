// Spec 029 in the store, on the real engine under Node: a whole deal as it
// is entered (criteria 7, 13, 14, 15), undo (5), contradictions and their
// correction (3, 10), and the reload (11).
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { AdviserEntry } from '../../src/engine/types'
import { SLOT, slotGroup } from '../../src/game/slots'
import { idbEvenings, type StoredEvening } from '../../src/lib/storage'
import { keptEvenings, setEveningStore, useAdviserStore } from '../../src/stores/adviser'
import { useGameStore } from '../../src/stores/game'
import { disposeWorkers, inProcessClient, type InProcessWorker } from './engine-helper'
import { realDeal, type RealDeal } from './real-table'

const SLOW = 120_000
type Adviser = ReturnType<typeof useAdviserStore>
let db = 0

beforeEach(() => {
  setActivePinia(createPinia())
  setEveningStore(idbEvenings(`adviser-${++db}`))
})
afterEach(() => {
  vi.restoreAllMocks()
  disposeWorkers()
})

async function page(model = true, tune: (w: InProcessWorker) => void = () => {}) {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  tune(worker)
  game.connect(client)
  await game.hello()
  if (model) await game.loadModel()
  const adviser = useAdviserStore()
  await adviser.open()
  return { game, adviser, worker }
}

async function sitDown(adviser: Adviser, deal: RealDeal, names = ['', '', '']) {
  adviser.setup = { dealer: deal.dealer, names, radelci: [...deal.radelci] }
  await adviser.begin('')
  await adviser.setHand(deal.hand)
}

/** Enters what happens until `stop` says so, or the deal is over. Own moves go in as they were made. */
async function tell(adviser: Adviser, deal: RealDeal, stop: (a: Adviser) => boolean = () => false) {
  while (adviser.live!.turn.kind !== 'over' && !stop(adviser)) {
    const entries = deal.next(adviser.live!.turn)
    expect(await adviser.enter(entries), JSON.stringify([entries, adviser.refused])).toBe(true)
  }
}
const plain = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T
const inPlay = (n: number) => (a: Adviser) => (a.live!.view?.tricks.length ?? 0) >= n && a.live!.view?.phase === 'play'
const contractOf = (d: RealDeal) => d.review.result.contract

/** The first seeds whose deal passes `ok`. */
function deals(ok: (d: RealDeal) => boolean, n = 1): RealDeal[] {
  const out: RealDeal[] = []
  for (let seed = 1; out.length < n; seed++) {
    if (seed > 3000) throw new Error('no such deal')
    const d = realDeal(seed, seed % 4)
    if (ok(d)) out.push(d)
  }
  return out
}

describe('criteria 7 and 13 to 15: a deal at a real table', () => {
  it(
    'takes every entry; the score, the record and the review are those of the true deal',
    async () => {
      const kinds: ((d: RealDeal) => boolean)[] = [
        (d) => contractOf(d) === 0,
        (d) => d.review.result.declarer === 0 && contractOf(d)! <= 6,
        (d) => (d.review.result.declarer ?? 0) !== 0 && contractOf(d)! <= 6,
        (d) => contractOf(d) === 7,
        (d) => d.review.events.some((e) => e.kind === 'discardShown') && d.review.result.declarer !== 0,
      ]
      const { adviser, game } = await page(false)
      for (const kind of kinds) {
        const [deal] = deals(kind)
        await sitDown(adviser, deal)
        await tell(adviser, deal)
        const r = adviser.live!.result!
        expect(r.entries).toEqual(deal.review.result.entries)
        expect(r.parts).toEqual(deal.review.result.parts)
        expect(adviser.live!.totals).toEqual(r.entries)
        const found = await game.review(r.record)
        if (found.kind !== 'review') throw new Error(found.kind)
        expect(found.review.tricks).toEqual(deal.review.tricks)
        expect(found.review.entered).toEqual({ seat: 0, unseen: expect.any(Array) })
        await adviser.end()
        adviser.close()
      }
    },
    SLOW,
  )

  it('"Nova igra" keeps the seats and the radelci and moves the deal on; "Končaj sejo" settles', async () => {
    const { adviser } = await page(false)
    const deal = realDeal(5, 3, [2, 0, 1, 0])
    await sitDown(adviser, deal, ['Ana', '', 'Cene'])
    await tell(adviser, deal)
    const after = adviser.live!.result!
    await adviser.next()
    expect(adviser.live).toMatchObject({ deal: 2, dealer: 0, radelci: after.radelciAfter, totals: after.entries, turn: { kind: 'hand' } })
    expect(adviser.names).toEqual(['Ana', '', 'Cene'])
    expect(await adviser.recordOf(1)).toBe(after.record)
    expect((await adviser.review(1)).kind).toBe('review')
    expect((await adviser.review(2)).kind).toBe('none')
    await adviser.end()
    const penalty = after.radelciAfter.map((r) => (r ? -70 * r : 0))
    expect(adviser.live!.ended!.penalty.map((p) => p || 0)).toEqual(penalty)
    expect(await keptEvenings()).toMatchObject([{ status: 'finished', names: ['Ana', '', 'Cene'] }])
  })

  it('a deal can end without a score (D315)', async () => {
    const { adviser } = await page(false)
    const deal = realDeal(8)
    await sitDown(adviser, deal)
    await tell(adviser, deal, (a) => a.live!.entries.length >= 6)
    await adviser.drop()
    expect(adviser.live).toMatchObject({ deal: 2, rows: [], totals: [0, 0, 0, 0], turn: { kind: 'hand' } })
  })
})

describe('criterion 7 and D316: the intended move first', () => {
  it(
    'the agent’s own move is entered with one tap, another waits for the real one',
    async () => {
      const { adviser } = await page()
      const [deal] = deals((d) => d.review.tricks.length === 12)
      await sitDown(adviser, deal)
      let same = 0
      let asked = 0
      while (adviser.live!.turn.kind !== 'over') {
        const entries = deal.next(adviser.live!.turn)
        if (!adviser.ownTurn) {
          await adviser.enter(entries)
          continue
        }
        const slots = entries.map((e) => (e as { slot: number }).slot)
        const before = adviser.live!.entries.length
        const choices = adviser.live!.slots.length
        await adviser.intend(slots)
        if (adviser.asked) {
          asked++
          expect(adviser.asked.slots).toEqual(slots)
          expect(['other', 'unjudged']).toContain(adviser.asked.verdict.kind)
          expect(adviser.live!.entries).toHaveLength(before)
          await adviser.real(slots)
          expect(adviser.agreed).toBe(false)
        } else if (choices > 1) {
          same++
          expect(adviser.agreed).toBe(true)
        }
        expect(adviser.asked).toBeNull()
        expect(adviser.live!.entries).toHaveLength(before + entries.length)
      }
      expect(same).toBeGreaterThan(0)
      expect(asked).toBeGreaterThan(0)
      expect(adviser.live!.result!.entries).toEqual(deal.review.result.entries)
    },
    SLOW,
  )

  it('without the model the entries go on without advice', async () => {
    const { adviser } = await page(true, (w) => (w.modelFails = true))
    const deal = realDeal(3, 3)
    await sitDown(adviser, deal)
    await tell(adviser, deal, (a) => a.ownTurn && a.live!.slots.length > 1)
    const n = adviser.live!.entries.length
    await adviser.intend([adviser.live!.slots[0]])
    expect(adviser.live!.entries).toHaveLength(n + 1)
    expect(adviser.asked).toBeNull()
    // Then the page asks for the real move.
    expect(adviser.compares).toBe(false)
  })

  it('a move that does not fit is refused with its reason, and the model stays', async () => {
    const { adviser } = await page()
    const [deal] = deals((d) => d.review.tricks.length === 12)
    await sitDown(adviser, deal)
    await tell(adviser, deal, (a) => a.ownTurn && a.live!.view?.phase === 'play' && a.live!.slots.length > 1)
    expect(adviser.compares).toBe(true)
    const n = adviser.live!.entries.length
    const bad = Array.from({ length: 54 }, (_, c) => SLOT.play(c)).find((s) => !adviser.live!.slots.includes(s))!
    await adviser.intend([bad])
    expect(adviser.refused).not.toBeNull()
    expect(adviser.noAdvice).toBe(false)
    expect(adviser.live!.entries).toHaveLength(n)
  })
})

describe('criteria 3, 5 and 10: undo, contradictions and corrections', () => {
  it('undo steps back one entry at a time, to the hand', async () => {
    const { adviser } = await page(false)
    const [deal] = deals((d) => d.review.result.declarer === 0 && contractOf(d)! <= 3)
    await sitDown(adviser, deal)
    const states = [plain(adviser.live!)]
    while (!inPlay(1)(adviser)) {
      await adviser.enter(deal.next(adviser.live!.turn))
      states.push(plain(adviser.live!))
    }
    for (let i = states.length - 2; i >= 0; i--) {
      await adviser.undo()
      expect(adviser.live!.entries).toEqual(states[i].entries)
      expect(adviser.live!.turn).toEqual(states[i].turn)
      expect(adviser.live!.slots).toEqual(states[i].slots)
    }
    await adviser.undo()
    expect(adviser.live!.turn.kind).toBe('hand')
    expect(adviser.live!.up.slice().sort()).toEqual([...deal.hand].sort())
    await adviser.undo()
    expect(adviser.live!.turn.kind).toBe('hand')
  })

  /** A seat that was entered as void in the led suit, and later the true card that says it was not. */
  async function wrongCard(adviser: Adviser) {
    for (let seed = 1; seed < 400; seed++) {
      const deal = realDeal(seed, seed % 4)
      if (contractOf(deal)! < 1 || contractOf(deal)! > 6 || deal.review.tricks.length < 12) continue
      await sitDown(adviser, deal)
      await tell(adviser, deal, (a) => a.live!.view?.phase === 'play' && a.live!.turn.kind === 'act' && a.live!.turn.seat !== 0 && a.live!.view.current.length > 0)
      const [right] = deal.next(adviser.live!.turn) as { kind: 'act'; seat: number; slot: number }[]
      const led = adviser.live!.view!.current[0].card
      const tarok = adviser.live!.slots.find((s) => led > 21 && s < SLOT.play(22) && s !== right.slot)
      if (slotGroup(right.slot) === 'play' && right.slot >= SLOT.play(22) && tarok !== undefined) {
        const at = adviser.live!.entries.length
        expect(await adviser.enter([{ ...right, slot: tarok }])).toBe(true)
        // On with the true deal, until it contradicts the wrong card.
        while (adviser.live!.turn.kind === 'act') {
          const turn = adviser.live!.turn
          const entries = deal.next(turn)
          if ((entries[0] as { seat: number }).seat !== turn.seat) break
          if (!(await adviser.enter(entries))) {
            const why = adviser.refused!.why
            if (why.kind === 'contradicts' && why.entries.includes(at)) return { deal, at, right, refused: entries }
            break
          }
        }
      }
      await adviser.end()
      adviser.close()
    }
    throw new Error('no such deal')
  }

  it(
    '"Popravi" goes back to the wrong entry and enters the rest again by itself',
    async () => {
      const { adviser } = await page(false)
      const { at, right, refused } = await wrongCard(adviser)
      const before = plain(adviser.live!.entries)
      await adviser.correct(at)
      expect(adviser.live!.entries).toEqual(before.slice(0, at))
      expect(adviser.refused).toBeNull()
      expect(adviser.fix).toEqual({ original: [before[at]], tail: [...before.slice(at + 1), ...refused] })
      expect(await adviser.enter([right])).toBe(true)
      expect(adviser.fix).toBeNull()
      expect(adviser.live!.entries).toEqual([...before.slice(0, at), right, ...before.slice(at + 1), ...refused])
    },
    SLOW,
  )

  it(
    'a correction can be left as it was, undone further, or cut short',
    async () => {
      const { adviser } = await page(false)
      const { at, refused } = await wrongCard(adviser)
      const before = plain(adviser.live!.entries)
      await adviser.correct(at)
      await adviser.undo()
      expect(adviser.fix).toEqual({ original: [before[at - 1]], tail: [...before.slice(at), ...refused] })
      // The old entries again: the same contradiction stands again.
      await adviser.keepOriginal()
      expect(adviser.live!.entries).toEqual(before)
      expect(adviser.refused).toMatchObject({ entries: refused, why: { kind: 'contradicts' } })
      expect(adviser.fix).toEqual({ original: refused, tail: [] })
      await adviser.correct(at)
      await adviser.dropRest()
      expect(adviser.fix).toBeNull()
      expect(adviser.live!.entries).toEqual(before.slice(0, at))
    },
    SLOW,
  )

  type Act = Extract<AdviserEntry, { kind: 'act' }>
  const isAct = (e: AdviserEntry, group: string) => e.kind === 'act' && slotGroup(e.slot) === group
  /** Answers what the correction leaves open: a seat that still owes a word says nothing. */
  async function silences(adviser: Adviser) {
    let n = 0
    while (adviser.fix && adviser.refused!.why.kind !== 'contradicts' && n < 20) {
      const turn = adviser.live!.turn as { kind: string; seat: number }
      expect(turn.kind).toBe('act')
      expect(adviser.live!.view!.phase).toBe('announcements')
      expect(await adviser.enter([{ kind: 'act', seat: turn.seat, slot: SLOT.done }])).toBe(true)
      n++
    }
    return n
  }

  it(
    'an announcement put in or taken out keeps every entry after it',
    async () => {
      const { adviser } = await page(false)
      const found = deals((d) => contractOf(d)! >= 1 && contractOf(d)! <= 6 && d.review.tricks.length === 12, 12)
      let added = 0
      let removed = 0
      for (const deal of found) {
        await sitDown(adviser, deal)
        await tell(adviser, deal, inPlay(3))
        const before = plain(adviser.live!.entries)
        const plays = before.filter((e) => isAct(e, 'play'))
        // A silence of another seat becomes an announcement nobody made, if it may.
        const k = before.findIndex((e) => isAct(e, 'done') && (e as Act).seat !== 0)
        const { seat } = before[k] as Act
        await adviser.correct(k)
        const word = adviser.live!.slots.find((s) => slotGroup(s) === 'announce' && !before.some((e) => e.kind === 'act' && e.slot === s))
        if (word === undefined) {
          await adviser.keepOriginal()
          expect(adviser.live!.entries).toEqual(before)
        } else {
          expect(await adviser.enter([{ kind: 'act', seat, slot: word }])).toBe(true)
          const typed = await silences(adviser)
          expect(typed).toBeGreaterThan(0)
          if (adviser.fix) {
            // The made-up word said something about the cards that the play denies.
            const why = adviser.refused!.why as { kind: string; entries: number[] }
            expect(why).toMatchObject({ kind: 'contradicts', entries: expect.arrayContaining([adviser.live!.entries.findIndex((e) => e.kind === 'act' && e.slot === word)]) })
            await adviser.end()
            adviser.close()
            continue
          }
          expect(adviser.live!.entries.filter((e) => isAct(e, 'play'))).toEqual(plays)
          // Nothing of the old entries is lost, the silences included.
          expect(adviser.live!.entries).toHaveLength(before.length + 1 + typed - 1)
          added++
          // And out again: the silences nobody owes fall away by themselves.
          const at = adviser.live!.entries.findIndex((e) => e.kind === 'act' && e.slot === word)
          await adviser.correct(at)
          expect(await adviser.enter([{ kind: 'act', seat, slot: SLOT.done }])).toBe(true)
          expect(adviser.fix).toBeNull()
          expect(adviser.live!.entries).toEqual(before)
          removed++
        }
        await adviser.end()
        adviser.close()
      }
      expect(added).toBeGreaterThan(2)
      expect(removed).toBe(added)
    },
    SLOW,
  )

  it(
    'a slip during a correction costs nothing: the old entry stays in line',
    async () => {
      const { adviser } = await page(false)
      const { at, right, refused } = await wrongCard(adviser)
      const before = plain(adviser.live!.entries)
      await adviser.correct(at)
      const old = plain(adviser.fix!)
      const played = before.find((e) => isAct(e, 'play')) as Act
      const slip: AdviserEntry = { kind: 'act', seat: right.seat, slot: played.slot }
      expect(await adviser.enter([slip])).toBe(false)
      expect(adviser.fix).toEqual(old)
      // "Pusti, kot je bilo" still has the old entry.
      await adviser.keepOriginal()
      expect(adviser.live!.entries).toEqual(before)
      // "Razveljavi" after a slip forgets the slip and nothing else.
      await adviser.correct(at)
      expect(await adviser.enter([slip])).toBe(false)
      await adviser.undo()
      expect(adviser.fix).toEqual({ original: [before[at - 1]], tail: [...before.slice(at), ...refused] })
    },
    SLOW,
  )

  it(
    'another contract or packet keeps the discards and the silences in line',
    async () => {
      const { adviser } = await page(false)
      const own = deals((d) => d.review.result.declarer === 0 && contractOf(d)! >= 1 && contractOf(d)! <= 3 && d.review.tricks.length === 12, 6)
      let seen = 0
      for (const deal of own) {
        await sitDown(adviser, deal)
        await tell(adviser, deal, inPlay(1))
        const before = plain(adviser.live!.entries)
        const count = (list: readonly AdviserEntry[]) => list.filter((e) => isAct(e, 'done')).length
        const k = before.findIndex((e) => isAct(e, 'king')) - 1
        await adviser.correct(k)
        const was = (before[k] as Act).slot
        const other = adviser.live!.slots.find((s) => s !== was && s > was)
        if (other !== undefined && slotGroup(other) === 'bid') {
          await adviser.enter([{ kind: 'act', seat: 0, slot: other }])
          for (let i = 0; i < 12 && adviser.fix && adviser.live!.view!.phase !== 'play'; i++) {
            const queue = adviser.fix.original === 'hand' ? [] : [...adviser.fix.original, ...adviser.fix.tail]
            expect(count(adviser.live!.entries) + count(queue)).toBe(count(before))
            // A solo has no king: the old call did not happen.
            if (adviser.live!.turn.kind !== 'act') {
              expect(adviser.fix.original).toMatchObject([{ kind: 'act', seat: 0 }])
              await adviser.skip()
              continue
            }
            const need = adviser.live!.view!.phase === 'discard' ? adviser.live!.view!.packetSize! : 1
            // Never half a discard on the table: the group can be made anew.
            if (adviser.live!.view!.phase === 'discard') expect(isAct(adviser.live!.entries.at(-1)!, 'discard')).toBe(false)
            expect(await adviser.enter(adviser.live!.slots.slice(0, need).map((slot) => ({ kind: 'act', seat: (adviser.live!.turn as { seat: number }).seat, slot })))).toBe(true)
          }
          seen++
        }
        await adviser.end()
        adviser.close()
      }
      expect(seen).toBeGreaterThan(0)
    },
    SLOW,
  )

  it('an entry that did not happen can be skipped', async () => {
    const { adviser } = await page(false)
    const { at } = await wrongCard(adviser)
    const before = plain(adviser.live!.entries)
    await adviser.correct(at)
    await adviser.keepOriginal()
    expect(adviser.fix).not.toBeNull()
    await adviser.skip()
    expect(adviser.fix).toBeNull()
    expect(adviser.live!.entries).toEqual(before)
  }, SLOW)

  it('a card during the announcements is refused as out of place', async () => {
    const { adviser } = await page(false)
    const [deal] = deals((d) => contractOf(d)! >= 1 && contractOf(d)! <= 6)
    await sitDown(adviser, deal)
    await tell(adviser, deal, (a) => a.live!.view?.phase === 'announcements' && a.live!.turn.kind === 'act' && a.live!.turn.seat !== 0)
    const { seat } = adviser.live!.turn as { seat: number }
    const card = Array.from({ length: 54 }, (_, c) => c).find((c) => !deal.hand.includes(c))!
    expect(await adviser.enter([{ kind: 'act', seat, slot: SLOT.play(card) }])).toBe(false)
    expect(adviser.refused!.why.kind).toBe('notNow')
  })

  it('the hand can be corrected too', async () => {
    const { adviser } = await page(false)
    const deal = realDeal(12, 3)
    await sitDown(adviser, deal)
    await tell(adviser, deal, (a) => a.live!.entries.length >= 3)
    const before = plain(adviser.live!.entries)
    await adviser.correct(-1)
    expect(adviser.live!.turn.kind).toBe('hand')
    expect(adviser.fix).toEqual({ original: 'hand', tail: before, cards: expect.any(Array) })
    expect(adviser.picked.slice().sort()).toEqual([...deal.hand].sort())
    const other = Array.from({ length: 54 }, (_, c) => c).find((c) => !deal.hand.includes(c))!
    await adviser.setHand([...deal.hand.slice(1), other])
    expect(adviser.live!.entries.length + (adviser.fix ? 1 + adviser.fix.tail.length : 0)).toBe(before.length)
  })

  it('a card that was played is refused and names the entry; nothing changes', async () => {
    const { adviser } = await page(false)
    const [deal] = deals((d) => d.review.tricks.length === 12)
    await sitDown(adviser, deal)
    await tell(adviser, deal, (a) => inPlay(1)(a) && a.live!.turn.kind === 'act' && (a.live!.turn as { seat: number }).seat !== 0)
    const entries = plain(adviser.live!.entries)
    const k = entries.findIndex((e) => e.kind === 'act' && slotGroup(e.slot) === 'play')
    const again: AdviserEntry = { ...entries[k], seat: (adviser.live!.turn as { seat: number }).seat } as AdviserEntry
    expect(await adviser.enter([again])).toBe(false)
    expect((adviser.refused!.why as { entries: number[] }).entries).toContain(k)
    expect(adviser.live!.entries).toEqual(entries)
  })
})

describe('criterion 11: the reload', () => {
  async function reload(tune?: (w: InProcessWorker) => void) {
    disposeWorkers()
    setActivePinia(createPinia())
    return page(true, tune)
  }
  const settle = async () => {
    for (let i = 0; i < 200; i++) await new Promise((r) => setTimeout(r, 0))
  }

  it(
    'with the question open and no model after the reload, nothing is entered',
    async () => {
      const { adviser } = await page()
      const [deal] = deals((d) => d.review.tricks.length === 12)
      await sitDown(adviser, deal)
      await tell(adviser, deal, (a) => a.ownTurn && a.live!.slots.length > 1)
      for (const s of plain(adviser.live!.slots)) {
        await adviser.intend([s])
        if (adviser.asked) break
        await adviser.undo()
      }
      expect(adviser.asked).not.toBeNull()
      const n = adviser.live!.entries.length
      const again = await reload((w) => (w.modelFails = true))
      await settle()
      expect(again.adviser.live!.entries).toHaveLength(n)
      expect(again.adviser.compares).toBe(false)
    },
    SLOW,
  )

  it(
    'the question put again after a reload never enters a move by itself',
    async () => {
      const { adviser, game } = await page()
      const [deal] = deals((d) => d.review.tricks.length === 12)
      await sitDown(adviser, deal)
      await tell(adviser, deal, (a) => a.ownTurn && a.live!.slots.length > 1)
      const n = adviser.live!.entries.length
      // Every answer of the model: the same move, another, and an error.
      for (const s of plain(adviser.live!.slots)) {
        await adviser.intend([s], true)
        expect(adviser.live!.entries).toHaveLength(n)
      }
      vi.spyOn(console, 'error').mockImplementation(() => {})
      const request = game.request.bind(game)
      vi.spyOn(game, 'request').mockImplementation(((b: { kind: string }) => (b.kind === 'adviserJudge' ? Promise.reject(new Error('no')) : request(b as never))) as never)
      await adviser.intend([adviser.live!.slots[0]], true)
      expect(adviser.live!.entries).toHaveLength(n)
      expect(adviser.noAdvice).toBe(true)
    },
    SLOW,
  )

  it('the discards tapped so far stay, and the open evening is in the list', async () => {
    const { adviser } = await page(false)
    const [deal] = deals((d) => d.review.result.declarer === 0 && contractOf(d)! >= 1 && contractOf(d)! <= 2)
    await sitDown(adviser, deal, ['Ana', '', ''])
    await tell(adviser, deal, (a) => a.live!.view?.phase === 'discard')
    const need = adviser.live!.view!.packetSize!
    const cards = adviser.live!.slots.map((s) => s - SLOT.discard(0))
    for (const c of cards.slice(0, need + 1)) await adviser.lay(c, need)
    expect(adviser.tray).toEqual(cards.slice(0, need))
    await adviser.lay(cards[0], need)
    const again = await reload()
    expect(again.adviser.tray).toEqual(cards.slice(1, need))
    expect(await keptEvenings()).toMatchObject([{ status: 'open', names: ['Ana', '', ''] }])
  })

  it('the cards of A-2 stay, half picked and while they are corrected', async () => {
    const { adviser } = await page(false)
    const deal = realDeal(12, 3)
    adviser.setup = { dealer: deal.dealer, names: ['Ana', '', ''], radelci: [0, 0, 0, 0] }
    await adviser.begin('')
    for (const c of deal.hand.slice(0, 7)) await adviser.pick(c)
    const half = await reload()
    expect(half.adviser.picked).toEqual(deal.hand.slice(0, 7))
    await half.adviser.setHand(deal.hand)
    await tell(half.adviser, deal, (a) => a.live!.entries.length >= 3)
    const before = plain(half.adviser.live!.entries)
    await half.adviser.correct(-1)
    const fixing = await reload()
    expect(fixing.adviser.picked.slice().sort()).toEqual([...deal.hand].sort())
    await fixing.adviser.keepOriginal()
    expect(fixing.adviser.live!.entries).toEqual(before)
    expect(fixing.adviser.fix).toBeNull()
  })

  it(
    'comes back to the same entry, with the names, the question and a correction',
    async () => {
      const first = await page()
      const [deal] = deals((d) => d.review.tricks.length === 12)
      await sitDown(first.adviser, deal, ['Ana', 'Bor', ''])
      await tell(first.adviser, deal, (a) => a.ownTurn && a.live!.slots.length > 1)
      for (const s of plain(first.adviser.live!.slots)) {
        await first.adviser.intend([s])
        if (first.adviser.asked) break
        await first.adviser.undo()
      }
      const at = plain(first.adviser.live!)
      const asked = first.adviser.asked!.slots
      const { adviser } = await reload()
      expect(plain(adviser.live!)).toEqual(at)
      expect(adviser.names).toEqual(['Ana', 'Bor', ''])
      for (let i = 0; i < 2000 && !adviser.asked; i++) await new Promise((r) => setTimeout(r, 0))
      expect(adviser.asked!.slots).toEqual(asked)

      await adviser.real([...asked])
      await adviser.correct(0)
      const fix = plain(adviser.fix!)
      const again = await reload()
      expect(plain(again.adviser.fix!)).toEqual(fix)
      expect(again.adviser.live!.entries).toEqual([])
    },
    SLOW,
  )

  it('an evening that cannot be read is kept and closed; another can start', async () => {
    const store = idbEvenings(`adviser-${++db}`)
    setEveningStore(store)
    const bad: StoredEvening = { id: 'x', status: 'open', engineVersion: '0', snapshot: '{}', names: ['', '', ''], intent: null, fix: null, savedAt: 1 }
    await store.save(bad)
    const { adviser } = await page(false)
    expect(adviser.live).toBeNull()
    expect(adviser.notice).toBe('strip.unreadable')
    expect(await keptEvenings()).toMatchObject([{ id: 'x', status: 'closed' }])
    await sitDown(adviser, realDeal(2))
    expect(adviser.live!.turn.kind).toBe('act')
    expect(adviser.notice).toBeNull()
  })
})
