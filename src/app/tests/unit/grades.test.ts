// Spec 026, criteria 18 and 20 to 24: the grades on the result sheet and in
// the review, the key moments, the coach's counts, and "Pregledi".
import { mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import TableView from '../../src/components/table/TableView.vue'
import GradeMark from '../../src/components/table/GradeMark.vue'
import type { Explanation } from '../../src/engine/types'
import { gradeSign, gradeWord, lossText } from '../../src/explain/grades'
import { dealGrades, GRADES, type Verdict } from '../../src/explain/judge'
import { SLOT } from '../../src/game/slots'
import { storedDeals } from '../../src/lib/deals'
import { idbStore, type StoredSession } from '../../src/lib/storage'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import ReviewsView from '../../src/views/ReviewsView.vue'
import { disposeWorkers, inProcessClient } from './engine-helper'

const SLOW = 120_000
type Game = ReturnType<typeof useGameStore>
let db = 0
let seed = 12n

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`grades-${++db}`))
  setSleep(async () => {})
  document.body.innerHTML = ''
  seed = 12n
  vi.spyOn(crypto, 'getRandomValues').mockImplementation((a) => {
    ;(a as unknown as BigUint64Array)[0] = seed
    return a
  })
})
afterEach(async () => {
  vi.restoreAllMocks()
  const game = useGameStore()
  game.leaveTable()
  for (let i = 0; i < 2000 && (i < 5 || game.busy); i++) await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
})

async function page() {
  const game = useGameStore()
  game.connect(inProcessClient().client)
  await game.hello()
  await game.init()
  await game.loadModel()
  return game
}
async function settle(game: Game) {
  for (let i = 0; i < 5000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
    if (game.pause) game.clearPause()
    await new Promise((r) => setTimeout(r, 0))
  }
}
async function until(f: () => boolean) {
  for (let i = 0; i < 3000 && !f(); i++) await new Promise((r) => setTimeout(r, 0))
  expect(f()).toBe(true)
}

/** A whole deal: the user makes the move the agent likes least (in the discard, the agent's). */
async function badDeal(game: Game, start = true) {
  if (start) {
    await game.start('rules', undefined, undefined, 'medium')
    await settle(game)
  }
  while (!game.live!.isOver) {
    const e = await game.request<Explanation>({ kind: 'explain' })
    const own = e.discardChain?.map((l) => SLOT.discard(l.card))
    await game.act(own ?? [e.actions.reduce((a, b) => (b.pi < a.pi ? b : a)).slot])
    if (game.held) await game.playHeld()
    await settle(game)
  }
}
const texts = (w: VueWrapper, test: string) => w.findAll(`[data-test=${test}]`).map((x) => x.text())

describe('criterion 20: the mark', () => {
  const v = (over: Partial<Verdict>): Verdict => ({ kind: 'other', rare: false, gap: 12.4, grade: 'mistake', points: 12, ...over })
  it('a word, a sign of its own and the points', () => {
    const w = mount(GradeMark, { props: { verdict: v({}) } })
    expect(w.find('.word').text()).toBe('napaka')
    expect(w.find('[data-test=grade-loss]').text()).toBe('−12 točk')
    const signs = GRADES.map((grade) => gradeSign(v({ grade })))
    expect(new Set(signs).size).toBe(GRADES.length)
  })
  it('a rare move says "redka poteza" instead of points; an unknown action has no grade', () => {
    expect(gradeWord(v({ rare: true, points: null }))).toBe('napaka, redka poteza')
    expect(gradeWord(v({ rare: true, points: null, grade: null }))).toBe('redka poteza')
    expect(lossText(v({ rare: true, points: null }))).toBe('')
    expect(gradeWord(v({ kind: 'unjudged', points: null, grade: null }))).toBe('ni ocene')
    expect(lossText(v({ grade: 'best', points: null }))).toBe('')
  })
})

describe('criteria 18 and 20 to 22: the result sheet', () => {
  it(
    'grades every decision with a choice, counts them in the head, and a key moment opens its section and the panel',
    async () => {
      const game = await page()
      await badDeal(game)
      const record = game.live!.result!.record
      const grades = dealGrades(await game.judgeRecord(record))
      expect(grades.mistakes + grades.blunders).toBeGreaterThan(0)
      const w = mount(TableView, { attachTo: document.body })
      await until(() => w.find('[data-test=grades-mistakes]').exists())
      expect(w.find('[data-test=grades-mistakes]').text()).toBe(`Napake: ${grades.mistakes} · grobe napake: ${grades.blunders}`)
      // The sum holds the moves before the first card only (D318).
      const points = w.find('[data-test=grades-points]')
      expect(points.exists()).toBe(grades.points > 0 || !grades.rare)
      if (points.exists()) expect(points.text()).toMatch(new RegExp(`^Ocenjena izguba pred prvo karto: ${grades.points} točk`))
      expect(w.find('[data-test=grades-rare]').text()).toContain(String(grades.rare))
      // One mark per decision with a choice, in the review's sections.
      const marks = w.findAll('[data-test=review] [data-test=grade]')
      expect(marks).toHaveLength(grades.list.length)
      const words = [...marks.map((m) => m.attributes('data-grade'))].sort()
      expect(words).toEqual([...grades.list.map((g) => g.verdict.grade ?? '')].sort())

      const { stops, takenBack } = game.live!.info
      expect(stops).toBeGreaterThan(0)
      expect(w.find('[data-test=coached]').text()).toBe(`vodena igra · ustavljen: ${stops} · vzeto nazaj: ${takenBack}`)
      expect(w.find('[data-test=row-coached]').text()).toBe(`vodena igra · ustavljen: ${stops} · vzeto nazaj: ${takenBack}`)

      const moments = w.findAll('[data-test=moment]')
      expect(moments).toHaveLength(Math.min(3, grades.key.length))
      for (const [i, g] of grades.key.entries()) {
        await moments[i].trigger('click')
        await until(() => w.find('[data-test=layer1]').exists())
        const at = w.find(`[data-test=why][data-decision="${g.decision}"]`).element
        expect((at.closest('details') as HTMLDetailsElement).open).toBe(true)
        // The user's own move carries its word next to the agent's.
        expect(w.findAll('[data-test=own-tag]').length).toBe(g.judgement.steps.length)
        await w.find('[data-test=explain-close]').trigger('click')
      }
      w.unmount()
    },
    SLOW,
  )

  it(
    'every graded decision has a mark, also a "naprej" after an own announcement; a discarded card marks the own set',
    async () => {
      const game = await page()
      let later = 0
      for (seed = 100n; later === 0 && seed < 160n; seed++) {
        await game.start('rules')
        await settle(game)
        while (!game.live!.isOver) {
          const { view, legal } = game.live!
          const e = await game.request<Explanation>({ kind: 'explain' })
          const said = legal.find((s) => s >= 77 && s <= 81)
          const bid = view.phase === 'bidding' && legal.includes(SLOT.bid(1)) ? SLOT.bid(1) : undefined
          const own = e.discardChain?.map((l) => SLOT.discard(l.card))
          await game.act(own ?? [(view.phase === 'announcements' ? said : bid) ?? e.choice])
          await settle(game)
        }
        const grades = dealGrades(await game.judgeRecord(game.live!.result!.record))
        const w = mount(TableView, { attachTo: document.body })
        await until(() => w.find('[data-test=grades-mistakes]').exists())
        const marks = w.findAll('[data-test=review] [data-test=grade]')
        expect(marks, `seed ${seed}`).toHaveLength(grades.list.length)
        later += w.findAll('[data-test=later-row]').length
        const laid = w.findAll('[data-test=discards] [data-test=why]')
        if (grades.list.some((g) => g.phase === 'discard') && laid.length > 1) {
          await laid[1].trigger('click')
          await until(() => w.find('[data-test=layer1]').exists())
          expect(w.findAll('[data-test=own-tag]').length).toBeGreaterThan(0)
        }
        w.unmount()
      }
      expect(later).toBeGreaterThan(0)
    },
    SLOW,
  )

  it(
    'a deal of plain Play has the grades and no mark of the coach',
    async () => {
      const game = await page()
      await game.start('rules')
      await settle(game)
      await badDeal(game, false)
      const w = mount(TableView)
      await until(() => w.find('[data-test=grades-mistakes]').exists())
      expect(w.find('[data-test=coached]').exists()).toBe(false)
      expect(w.find('[data-test=row-coached]').exists()).toBe(false)
      w.unmount()
    },
    SLOW,
  )
})

describe('criterion 23: "Pregledi"', () => {
  const session = (id: string, savedAt: number, deals: number[], status: StoredSession['status'] = 'finished'): StoredSession => ({
    id, status, savedAt, engineVersion: '0.6.0', level: 'rules', deal: 1, score: 0,
    snapshot: JSON.stringify({
      coach: id === 'b' ? 'medium' : undefined,
      rows: deals.map((deal) => ({ deal, entries: [deal * 10, 0, 0, 0], contract: 1, record: deal === 9 ? '' : `r${id}${deal}`, stops: [3, 7], taken_back: [7] })),
    }),
  })

  it('lists the deals newest first, the open session before the kept ones', () => {
    const deals = storedDeals([session('b', 20, [1, 2]), session('a', 10, [1, 9])], session('c', 30, [1], 'open'))
    expect(deals.map((d) => d.record)).toEqual(['rc1', 'rb2', 'rb1', 'ra1'])
    expect(deals.map((d) => d.session)).toEqual([0, 2, 2, 1])
    expect(deals[1].coached).toEqual({ stops: 2, takenBack: 1 })
    expect(deals[0].coached).toBeNull()
    // A session is listed once, and one that cannot be read is left out.
    expect(storedDeals([session('a', 1, [1])], session('a', 2, [1]))).toHaveLength(1)
    expect(storedDeals([{ ...session('a', 1, [1]), snapshot: '{' }], undefined)).toEqual([])
  })

  it(
    'shows the mistakes of a stored deal and opens its review; the session stays as it is',
    async () => {
      const store = idbStore(`grades-${++db}`)
      setSessionStore(store)
      const game = await page()
      await badDeal(game)
      await game.nextDeal()
      // As when the table's page closes: a deal on it holds the grading back (spec 051).
      game.leaveTable()
      const before = JSON.stringify(await store.loadCurrent())
      const w = mount(ReviewsView, { attachTo: document.body })
      await until(() => w.findAll('[data-test=review-row]').length === 1)
      await until(() => /^Napake: \d+ · grobe napake: \d+$/.test(texts(w, 'review-mistakes')[0]))
      await w.find('[data-test=review-row]').trigger('click')
      await until(() => w.find('[data-test=review-sheet] [data-test=grades-mistakes]').exists())
      expect(w.find('[data-test=review-sheet] [data-test=grades-mistakes]').text()).toBe(texts(w, 'review-mistakes')[0])
      expect(w.find('[data-test=coached]').exists()).toBe(true)
      await w.find('[data-test=moment]').trigger('click')
      await until(() => w.find('[data-test=layer1]').exists())
      expect(JSON.stringify(await store.loadCurrent())).toBe(before)
      w.unmount()
    },
    SLOW,
  )

  it('says when there is none', async () => {
    await page()
    const w = mount(ReviewsView)
    await until(() => w.find('[data-test=reviews-none]').exists())
    w.unmount()
  })
})
