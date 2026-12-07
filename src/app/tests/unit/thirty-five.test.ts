// Spec 031, criterion 7: the result sheet names a win with 35 points plus a
// card (D197) and nothing else. The deals come from the real engine
// in-process (the WASM module under Node). The declarer's pile in thirds is
// counted here from the review's pile, on its own: each card is worth
// 3 × value − 2 thirds. 106 thirds is 35 1/3 (won), 105 is 35 and 104 is
// 34 2/3 (both lost).
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import ResultView from '../../src/components/table/ResultView.vue'
import type { DealReview } from '../../src/engine/types'
import { SLOT } from '../../src/game/slots'
import { t } from '../../src/i18n'
import { disposeWorkers, loadModule, Picker } from './engine-helper'

beforeEach(() => {
  setActivePinia(createPinia())
  document.body.innerHTML = ''
})

afterEach(() => disposeWorkers())

/** Card points: the trula cards and the kings 5, dama 4, kaval 3, fant 2, the rest 1. */
function value(card: number): number {
  if (card === 0 || card === 20 || card === 21) return 5
  if (card <= 21) return 1
  return [1, 1, 1, 1, 2, 3, 4, 5][(card - 22) % 8]
}

const thirds = (pile: number[]) => pile.reduce((sum, card) => sum + 3 * value(card) - 2, 0)

/** A raw deal with no announcements; bidding passes often, so the normal contracts vary. */
function quietReview(seed: number): DealReview {
  const m = loadModule()
  const g = new m.RawGame(BigInt(seed), seed % 4, [0, 0, 0, 0])
  const pick = new Picker(BigInt(seed) ^ 0x31n)
  while (!g.isOver()) {
    const legal = Array.from(g.legal()) as number[]
    const phase = g.phase()
    let slot = legal[pick.index(legal.length)]
    if (phase === 'bidding' && legal.includes(SLOT.pass) && pick.index(10) < 7) slot = SLOT.pass
    if (phase === 'announcements' && legal.includes(SLOT.done)) slot = SLOT.done
    g.apply(slot)
  }
  const record = g.record()
  g.free()
  return JSON.parse(m.review(record))
}

/** The first normal-contract deal from seed 31000 whose declarer's side holds `want` thirds, no valat. */
function deal(want: number): DealReview {
  for (let seed = 31_000; seed < 41_000; seed++) {
    const r = quietReview(seed)
    const res = r.result
    if (res.contract === null || res.contract < 1 || res.contract > 6 || res.declarer === null) continue
    if (res.parts[res.declarer][6] !== 0) continue
    if (thirds(r.declarerPile) === want) return r
  }
  throw new Error(`no deal with ${want} thirds`)
}

function mountResult(review: DealReview) {
  return mount(ResultView, {
    attachTo: document.body,
    props: { result: review.result, review, status: 'ready', tricksPlayed: review.tricks.length },
  })
}

describe('spec 031, criterion 7: 35 points plus a card on the result sheet', () => {
  it('106 thirds: won, and the line "35 točk in ena karta → dobljeno"', () => {
    const r = deal(106)
    expect(r.result.declarerPoints).toBe(35)
    expect(r.result.declarerWon).toBe(true)
    expect(r.result.wonOnACard).toBe(true)
    const w = mountResult(r)
    const line = w.find('[data-test="result-on-a-card"]')
    expect(line.exists()).toBe(true)
    expect(line.text()).toBe(t('result.onACard'))
    expect(w.find('[data-test="result-declarer"]').text()).toContain(t('result.won'))
    w.unmount()
  })

  for (const want of [105, 104]) {
    it(`${want} thirds: lost, and no such line`, () => {
      const r = deal(want)
      expect(r.result.declarerPoints).toBe(35)
      expect(r.result.declarerWon).toBe(false)
      expect(r.result.wonOnACard).toBe(false)
      const w = mountResult(r)
      expect(w.find('[data-test="result-on-a-card"]').exists()).toBe(false)
      expect(w.find('[data-test="result-declarer"]').text()).toContain(t('result.lost'))
      w.unmount()
    })
  }

  it('a win with 36 or more has no such line', () => {
    const r = deal(108)
    expect(r.result.declarerWon).toBe(true)
    expect(r.result.wonOnACard).toBe(false)
    const w = mountResult(r)
    expect(w.find('[data-test="result-on-a-card"]').exists()).toBe(false)
    w.unmount()
  })
})
