// The adviser's screens (spec 029, criteria 7 to 12 and 14) mounted on the
// real engine: a whole deal tapped in, the comparison, the grid's dimmed
// cards, a correction, and the names.
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import AdviserView from '../../src/views/AdviserView.vue'
import type { AdviserEntry } from '../../src/engine/types'
import { SLOT, slotCard, slotGroup } from '../../src/game/slots'
import { seatNames } from '../../src/i18n'
import { idbEvenings } from '../../src/lib/storage'
import { setEveningStore, useAdviserStore } from '../../src/stores/adviser'
import { useGameStore } from '../../src/stores/game'
import { disposeWorkers, inProcessClient } from './engine-helper'
import { realDeal, type RealDeal } from './real-table'

const SLOW = 120_000
let db = 0
let w: VueWrapper
/** The taps of a test follow at a person's pace: a quick second one does not count. */
let pace = 0

beforeEach(() => {
  setActivePinia(createPinia())
  setEveningStore(idbEvenings(`adviser-view-${++db}`))
  const real = performance.now.bind(performance)
  vi.spyOn(performance, 'now').mockImplementation(() => real() + pace)
})
afterEach(() => {
  w.unmount()
  disposeWorkers()
  vi.restoreAllMocks()
})

async function until(ok: () => boolean) {
  for (let i = 0; i < 5000 && !ok(); i++) await new Promise((r) => setTimeout(r, 0))
  if (!ok()) throw new Error('waited in vain')
  await flushPromises()
}

async function page(model = true) {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  worker.modelFails = !model
  game.connect(client)
  await game.hello()
  vi.spyOn(console, 'error').mockImplementation(() => {})
  await game.loadModel()
  w = mount(AdviserView, { attachTo: document.body })
  const adviser = useAdviserStore()
  await until(() => adviser.initialised)
  return adviser
}
type Adviser = Awaited<ReturnType<typeof page>>

const has = (sel: string) => w.find(sel).exists()
const text = (sel: string) => w.find(sel).text()
async function tap(adviser: Adviser, sel: string) {
  const el = w.find(sel)
  if (!el.exists()) throw new Error(`no ${sel} in ${w.html().slice(0, 4000)}`)
  expect(el.attributes('disabled'), sel).toBeUndefined()
  pace += 300
  await el.trigger('click')
  await until(() => !adviser.busy)
}

async function setUp(adviser: Adviser, deal: RealDeal) {
  await tap(adviser, `[data-test=dealer-${deal.dealer}]`)
  for (const [s, n] of deal.radelci.entries()) for (let i = 0; i < n; i++) await tap(adviser, `[data-test=radelc-more-${s}]`)
  await tap(adviser, '[data-test=adviser-begin]')
  for (const c of deal.hand) await tap(adviser, `[data-test=card-grid] [data-card="${c}"]`)
  expect(text('[data-test=hand-count]')).toBe('12 / 12')
  await tap(adviser, '[data-test=hand-confirm]')
}

/** Taps one step in, as a person would. Gives the taps it took. */
async function tapIn(adviser: Adviser, entries: AdviserEntry[]): Promise<number> {
  const before = adviser.live!.entries.length
  const first = entries[0]
  let taps = 1
  if (first.kind !== 'act') {
    await tap(adviser, first.kind === 'noMoreShown' ? '[data-test=no-more-shown]' : `[data-test=card-grid] [data-card="${first.card}"]`)
  } else {
    const group = slotGroup(first.slot)
    if (group === 'discard') {
      for (const e of entries) await tap(adviser, `[data-test=hand] [data-slot="${(e as { slot: number }).slot}"]`)
      await tap(adviser, '[data-test=discard-confirm]')
      taps += entries.length
    } else if (group === 'play' && first.seat !== 0) {
      await tap(adviser, `[data-test=card-grid] [data-card="${slotCard(first.slot)}"]`)
    } else await tap(adviser, `[data-test=answer] [data-slot="${first.slot}"], [data-test=hand] [data-slot="${first.slot}"], [data-test=talon] [data-slot="${first.slot}"]`)
    if (first.seat === 0 && has('[data-test=contrast]')) {
      expect(adviser.live!.entries).toHaveLength(before)
      expect(text('[data-test=contrast-text]')).toMatch(/^Agent bi .+\. (Tvoja poteza: .+\.|Poteze ».+« .+\.)/)
      await tap(adviser, '[data-test=real-own]')
      taps++
    }
  }
  expect(adviser.live!.entries, JSON.stringify([entries, adviser.refused])).toHaveLength(before + entries.length)
  return taps
}

function find(ok: (d: RealDeal) => boolean): RealDeal {
  for (let seed = 1; seed < 3000; seed++) {
    const d = realDeal(seed, seed % 4)
    if (ok(d)) return d
  }
  throw new Error('no such deal')
}
const full = (d: RealDeal) => d.review.tricks.length === 12

describe('criteria 7, 12 and 14: whole deals, tapped in', () => {
  it.each([
    ['the learner is the declarer', (d: RealDeal) => full(d) && d.review.result.declarer === 0 && d.review.result.contract! <= 3],
    ['another seat is, with a shown tarok', (d: RealDeal) => full(d) && d.review.result.declarer !== 0 && d.review.events.some((e) => e.kind === 'discardShown')],
    ['klop', (d: RealDeal) => full(d) && d.review.result.contract === 0],
  ])(
    '%s',
    async (_, ok) => {
      const adviser = await page()
      const deal = find(ok)
      await setUp(adviser, deal)
      let taps = 13
      while (adviser.live!.turn.kind !== 'over') {
        const turn = adviser.live!.turn
        const phase = adviser.live!.view!.phase
        expect(text('[data-test=question]').length).toBeGreaterThan(5)
        const entries = deal.next(turn)
        const one = await tapIn(adviser, entries)
        taps += one
        // Criterion 12: silence of another seat is one tap on the first button.
        if (phase === 'announcements' && turn.kind === 'act' && turn.seat !== 0) expect(one).toBe(1)
      }
      // The estimate of the screen spec is about 90.
      expect(taps).toBeLessThan(125)
      await until(() => has('[data-test=grades-mistakes]'))
      expect(text('[data-test=result-contract]')).toBeTruthy()
      for (const s of [0, 1, 2, 3]) expect(text(`[data-test=lines-${s}]`)).toContain('Vpis')
      expect(w.findAll('[data-test=review] [data-test=grade]').length).toBeGreaterThan(5)
      expect(w.findAll('[data-test=trick-play]').length).toBe(48)
      await tap(adviser, '[data-test=next-deal]')
      expect(has('[data-test=hand-confirm]')).toBe(true)
      expect(text('[data-test=hand-count]')).toBe('0 / 12')
    },
    SLOW,
  )
})

describe('criteria 8 and 9: the grid', () => {
  it('holds 54 cards in rows of eight; a card of another suit is dimmed and says why', async () => {
    const adviser = await page(false)
    const deal = find((d) => full(d) && d.review.result.contract! >= 1 && d.review.result.contract! <= 6)
    await setUp(adviser, deal)
    expect(w.find('[data-test=no-advice]').exists()).toBe(true)
    while (!(adviser.live!.view!.phase === 'play' && adviser.live!.view!.tricks.length >= 1 && adviser.live!.view!.current.length && !adviser.ownTurn)) {
      await tapIn(adviser, deal.next(adviser.live!.turn))
    }
    const cells = w.findAll('[data-test=card-grid] .cell')
    expect(cells).toHaveLength(54)
    expect(w.findAll('[data-test=card-grid] .row').map((r) => r.findAll('.cell').length)).toEqual([8, 8, 6, 8, 8, 8, 8])
    const on = cells.filter((c) => c.attributes('data-on') === 'true').map((c) => Number(c.attributes('data-card')))
    expect(on.sort((a, b) => a - b)).toEqual(adviser.live!.slots.map((s) => s - SLOT.play(0)))
    // None that was played and none of the learner's.
    const played = adviser.live!.view!.tricks.flatMap((t) => t.cards)
    for (const c of [...played, ...adviser.live!.view!.hand]) expect(on).not.toContain(c)
    expect(w.findAll('[data-test=card-grid] .row.led').length).toBeGreaterThan(0)

    const n = adviser.live!.entries.length
    await tap(adviser, `[data-test=card-grid] [data-card="${played[0]}"]`)
    expect(adviser.live!.entries).toHaveLength(n)
    expect(w.findAll('[data-test=refusal-entry]').length).toBeGreaterThan(0)
    expect(text('[data-test=refusal-entry]')).toContain('štih')
    await tap(adviser, `[data-test=card-grid] [data-card="${adviser.live!.view!.hand[0]}"]`)
    expect(has('[data-test=refusal-own]')).toBe(true)
    // The right card clears it.
    await tapIn(adviser, deal.next(adviser.live!.turn))
    expect(has('[data-test=refusal]')).toBe(false)
  }, SLOW)
})

describe('criteria 5 and 10: "Razveljavi" and "Popravi"', () => {
  it('goes back to a bid, keeps or drops what followed', async () => {
    const adviser = await page(false)
    const deal = find((d) => full(d) && d.dealer === 3 && d.review.result.contract! >= 1)
    await setUp(adviser, deal)
    while (adviser.live!.view!.phase !== 'play') await tapIn(adviser, deal.next(adviser.live!.turn))
    const entries = JSON.stringify(adviser.live!.entries)
    await tap(adviser, '[data-test=undo]')
    expect(adviser.live!.entries.length).toBe(JSON.parse(entries).length - 1)
    await adviser.correct(0)
    await flushPromises()
    expect(text('[data-test=fixing]')).toMatch(/^Popravljaš: .+\.$/)
    expect(text('[data-test=fixing-rest]')).toMatch(/\d+\.$/)
    await tap(adviser, '[data-test=fix-keep]')
    expect(adviser.live!.entries).toEqual(JSON.parse(entries).slice(0, -1))
    expect(has('[data-test=refusal]')).toBe(false)
    await tap(adviser, '[data-test=menu]')
    await tap(adviser, '[data-test=menu-drop]')
    await tap(adviser, '[data-test=confirm-yes]')
    expect(adviser.live!.deal).toBe(2)
  }, SLOW)
})

describe('criterion 7: two quick taps', () => {
  it('speak for one seat, not for the next one too', async () => {
    const adviser = await page(false)
    const deal = find((d) => full(d) && d.dealer === 3 && d.review.result.contract! >= 1)
    await setUp(adviser, deal)
    while (!(adviser.live!.view!.phase === 'announcements' && adviser.live!.turn.kind === 'act' && !adviser.ownTurn)) await tapIn(adviser, deal.next(adviser.live!.turn))
    const n = adviser.live!.entries.length
    const done = `[data-test=answer] [data-slot="${SLOT.done}"]`
    await tap(adviser, done)
    expect(adviser.live!.entries).toHaveLength(n + 1)
    if (has(done)) {
      await w.find(done).trigger('click')
      await until(() => !adviser.busy)
      expect(adviser.live!.entries).toHaveLength(n + 1)
    }
  }, SLOW)
})

describe('a card of the learner that does not fit', () => {
  it('can be tapped, says why, and offers the hand to correct', async () => {
    const adviser = await page(false)
    const deal = find((d) => full(d) && d.review.result.contract! >= 1 && d.review.result.contract! <= 6)
    await setUp(adviser, deal)
    const illegal = () => adviser.live!.view!.hand.find((c) => !adviser.live!.slots.includes(SLOT.play(c)))
    while (!(adviser.ownTurn && adviser.live!.view!.phase === 'play' && illegal() !== undefined)) await tapIn(adviser, deal.next(adviser.live!.turn))
    const n = adviser.live!.entries.length
    await tap(adviser, `[data-test=hand] [data-slot="${SLOT.play(illegal()!)}"]`)
    expect(adviser.live!.entries).toHaveLength(n)
    expect(text('[data-test=refusal-text]').length).toBeGreaterThan(5)
    await tap(adviser, '[data-test=refusal-hand]')
    expect(adviser.live!.turn.kind).toBe('hand')
    expect(text('[data-test=hand-count]')).toBe('12 / 12')
    await tap(adviser, '[data-test=fix-keep]')
    expect(adviser.live!.entries).toHaveLength(n)
  }, SLOW)
})

describe('the end of an evening', () => {
  it('takes the answers away', async () => {
    const adviser = await page(false)
    await setUp(adviser, find(full))
    expect(has('[data-test=answer]')).toBe(true)
    await adviser.end()
    await flushPromises()
    expect(has('[data-test=answer]')).toBe(false)
  }, SLOW)
})

describe('A-1: the names', () => {
  it('stand in every sentence while the page is open, and nowhere after', async () => {
    const adviser = await page(false)
    await w.find('[data-test=name-1]').setValue('Ana')
    const deal = realDeal(4, 3)
    await setUp(adviser, deal)
    expect(text('[data-test=seat-1]')).toContain('Ana')
    expect(text('[data-test=seat-2]')).toContain('Zgornji')
    w.unmount()
    expect(seatNames.value).toEqual([])
    w = mount(AdviserView, { attachTo: document.body })
    await flushPromises()
    expect(text('[data-test=seat-1]')).toContain('Ana')
  })
})
