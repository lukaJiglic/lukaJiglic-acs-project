// Spec 051 on the real engine: the grades in the background (criteria 11 and
// 12), "Uganke" (1 to 4), "Vadba licitiranja" (5 to 8), "Napredek" (9 and 10).
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from '../../src/App.vue'
import type { Judgement, LessonState, SingleDeal, TableState } from '../../src/engine/types'
import { dealGrades } from '../../src/explain/judge'
import { GRADES_VERSION } from '../../src/explain/stored-grades'
import { SLOT } from '../../src/game/slots'
import { signed, t } from '../../src/i18n'
import { route } from '../../src/lib/router'
import { useSettings } from '../../src/lib/settings'
import { eraseStored, idbGrades, idbSingles, idbStore, type GradeStore, type SessionStore, type StoredSession } from '../../src/lib/storage'
import { setSessionStore, setSingleStore, setSleep, useGameStore } from '../../src/stores/game'
import { setGradeStore, useGradesStore } from '../../src/stores/grades'
import { disposeWorkers, inProcessClient, modelFile, Picker, type InProcessWorker } from './engine-helper'

const SLOW = { timeout: 240_000 }
let sessions: SessionStore
let kept: GradeStore
let app: VueWrapper | null = null

beforeEach(async () => {
  localStorage.clear()
  await eraseStored()
  setActivePinia(createPinia())
  sessions = idbStore()
  kept = idbGrades()
  setSessionStore(sessions)
  setSingleStore(idbSingles())
  setGradeStore(kept)
  setSleep(async () => {})
  useSettings().ruleCards.value = false
  useSettings().confirmPlay.value = false
  document.body.innerHTML = ''
})
afterEach(async () => {
  app?.unmount()
  app = null
  await useGradesStore().halt()
  useGameStore().leaveTable()
  for (let i = 0; i < 2000 && (i < 5 || useGameStore().busy); i++) await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
  go('')
  vi.restoreAllMocks()
})

function go(hash: string): void {
  window.location.hash = hash
  window.dispatchEvent(new Event('hashchange'))
}
async function wait(ms = 0) {
  for (let i = 0; i < 6; i++) {
    await flushPromises()
    await new Promise((r) => setTimeout(r, ms))
  }
}
async function until(what: () => unknown, message: string) {
  for (let i = 0; i < 4_000; i++) {
    if (what()) return wait()
    await new Promise((r) => setTimeout(r, 5))
  }
  throw new Error(`never: ${message}`)
}
const at = (name: string) => `[data-test=${name}]`

async function open(hash: string, model = true): Promise<{ page: VueWrapper; worker: InProcessWorker }> {
  go(hash)
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  game.connect(client)
  await game.hello()
  worker.modelFails = !model
  if (!model) vi.spyOn(console, 'error').mockImplementation(() => {})
  await game.loadModel()
  app = mount(App, { attachTo: document.body })
  await game.init()
  await wait()
  return { page: app, worker }
}

/** Finished deals against the rule bots; the user passes, then plays at random: mistakes enough. */
async function store(...cards: string[]): Promise<TableState[]> {
  return storeUnder(undefined, ...cards)
}
async function storeUnder(rules: string | undefined, ...cards: string[]): Promise<TableState[]> {
  const out: TableState[] = []
  for (const seed of cards) {
    const { client } = inProcessClient()
    const deal: SingleDeal = { cards: seed, dealer: 2, radelci: [0, 0, 0, 0], level: 'rules', ...(rules ? { rules } : {}) }
    let st = await client.request<TableState>({ kind: 'single', deal })
    const pick = new Picker(5n)
    while (!st.isOver) {
      st = await client.request<TableState>(st.toAct === 0 ? { kind: 'apply', slots: [st.legal[st.view.phase === 'bidding' ? 0 : pick.index(st.legal.length)]] } : { kind: 'botStep' })
    }
    const session: StoredSession = { id: seed, status: 'finished', engineVersion: '1', level: 'rules', snapshot: st.snapshot, deal: 1, score: 0, savedAt: out.length + 1 }
    await sessions.keep(session)
    out.push(st)
  }
  return out
}
const recordOf = (st: TableState) => st.result!.record!
const decisionsOf = (st: TableState) => (JSON.parse(recordOf(st)) as { decisions: { seat: number; chosen: number }[] }).decisions

/** The grades of a record as the review computes them. */
async function graded(st: TableState) {
  const { client } = inProcessClient()
  await client.request({ kind: 'loadModel' })
  return dealGrades(await client.request<Judgement[]>({ kind: 'judgeRecord', record: recordOf(st), seat: 0 }))
}

describe('criteria 11 and 12: the grades in the background', () => {
  it('one decision at a time, stored with the model; the next visit computes nothing', SLOW, async () => {
    const [a, b] = await store('4711', '4712')
    const { worker } = await open('#/napredek')
    const grades = useGradesStore()
    await until(() => Object.keys(grades.byId).length === 2, 'both deals')
    // The newest first, and never a whole deal in one request.
    expect(worker.sent.filter((r) => r.kind === 'gradeOpen').map((r) => (r as { record: string }).record)).toEqual([recordOf(b), recordOf(a)])
    expect(worker.sent.some((r) => r.kind === 'judgeRecord')).toBe(false)
    for (const st of [a, b]) {
      const want = await graded(st)
      const got = grades.byId[`${st === a ? 4711 : 4712}-1`]!
      expect(got.list.map((x) => [x.decision, x.grade, x.gap])).toEqual(want.list.map((x) => [x.decision, x.verdict.grade, x.verdict.gap]))
    }
    expect((await kept.load(['4711-1']))[0]!.model).toBe(useGameStore().modelSha)

    app!.unmount()
    setActivePinia(createPinia())
    const again = await open('#/napredek')
    await until(() => Object.keys(useGradesStore().byId).length === 2, 'the stored grades')
    expect(again.worker.sent.some((r) => r.kind === 'gradeOpen')).toBe(false)

    // Another model computes them again.
    app!.unmount()
    await kept.save('4711-1', { ...(await kept.load(['4711-1']))[0]!, model: 'another' })
    setActivePinia(createPinia())
    const other = await open('#/napredek')
    await until(() => Object.keys(useGradesStore().byId).length === 2, 'the new grades')
    expect(other.worker.sent.filter((r) => r.kind === 'gradeOpen')).toHaveLength(1)
  })

  it('a deal that starts stops it, and a later visit goes on', SLOW, async () => {
    const cards = ['4711', '4712', '4713', '4714']
    await store(...cards)
    const { worker } = await open('#/')
    worker.later = true
    go('#/napredek')
    const grades = useGradesStore()
    await until(() => worker.sent.some((r) => r.kind === 'gradeStep'), 'the first step')
    const game = useGameStore()
    go('#/igra')
    await wait()
    await game.start('rules')
    await grades.settled()
    const steps = () => worker.sent.filter((r) => r.kind === 'gradeStep').length
    const n = steps()
    await wait(5)
    expect(steps()).toBe(n)
    expect(Object.keys(grades.byId).length).toBeLessThan(cards.length)
    go('#/napredek')
    await until(() => Object.keys(grades.byId).length === cards.length, 'the rest')
  })
})

describe('the grades and the rest of the app', () => {
  it('grades of another model give way when the model comes after all', SLOW, async () => {
    const [st] = await store('4711')
    await kept.save('4711-1', { version: GRADES_VERSION, model: 'another', list: [] })
    await open('#/napredek', false)
    const grades = useGradesStore()
    // Without the model the last ones stand.
    expect(grades.byId['4711-1']!.model).toBe('another')
    app!.unmount()
    setActivePinia(createPinia())
    await open('#/')
    const now = useGradesStore()
    now.byId = { '4711-1': { version: GRADES_VERSION, model: 'another', list: [] } }
    go('#/napredek')
    await until(() => now.byId['4711-1']?.model === useGameStore().modelSha, 'its own grades')
    expect(now.byId['4711-1']!.list).toHaveLength((await graded(st)).list.length)
  })

  it('a store that throws costs only the keeping', SLOW, async () => {
    await store('4711')
    setGradeStore({
      load: () => {
        throw new Error('no storage')
      },
      save: () => {
        throw new Error('no storage')
      },
    })
    await open('#/napredek')
    await until(() => useGradesStore().byId['4711-1'], 'the grades')
  })

  it('an evening at a real table stops them too; deleting everything does not wait for the engine', SLOW, async () => {
    await store('4711', '4712', '4713')
    const { worker } = await open('#/')
    worker.later = true
    go('#/napredek')
    const grades = useGradesStore()
    await until(() => worker.sent.some((r) => r.kind === 'gradeStep'), 'the first step')
    go('#/svetovalec')
    await grades.settled()
    const n = Object.keys(grades.byId).length
    expect(n).toBeLessThan(3)
    // The engine's answers do not come for now.
    go('#/napredek')
    const steps = worker.sent.length
    await until(() => worker.sent.slice(steps).some((r) => r.kind === 'gradeStep'), 'it goes on')
    const deliver = worker.onmessage!
    const late: MessageEvent[] = []
    worker.onmessage = (e) => late.push(e)
    await grades.halt()
    await eraseStored()
    expect(await kept.load(['4711-1', '4712-1', '4713-1'])).toEqual([undefined, undefined, undefined])
    await until(() => late.length, 'the late answer')
    worker.onmessage = deliver
    late.forEach((e) => deliver(e))
    await grades.settled()
    expect(await kept.load(['4711-1', '4712-1', '4713-1'])).toEqual([undefined, undefined, undefined])
  })
})

describe('"Uganke"', () => {
  it('criterion 1: without any, one sentence says where they come from', async () => {
    const { page } = await open('#/ucenje')
    expect(page.get(at('learn-puzzles')).text()).toContain(t('puzzles.none'))
    await page.get(at('learn-puzzles')).trigger('click')
    await wait()
    expect(route.value).toBe('puzzles')
    expect(page.get(at('puzzles-none')).text()).toBe(t('puzzles.none'))
  })

  it('without the model it says so', async () => {
    await store('4711')
    const { page } = await open('#/uganke', false)
    await wait()
    expect(page.get(at('puzzles-wait')).text()).toBe(t('puzzles.noModel'))
  })

  it('criteria 1 to 4: the largest loss first; an answer, the comparison, the end of the list; a solved one is gone', SLOW, async () => {
    const [st] = await store('4715')
    const want = await graded(st)
    const { page } = await open('#/ucenje')
    const open_ = want.list
      .filter((x) => x.verdict.rare || x.verdict.grade === 'mistake' || x.verdict.grade === 'blunder')
      .sort((a, b) => b.verdict.gap - a.verdict.gap)
    expect(open_.length).toBeGreaterThan(1)
    await until(() => page.get(at('learn-puzzles')).text().includes(t('puzzles.open', { n: open_.length })), 'the number of open ones')
    await page.get(at('learn-puzzles')).trigger('click')
    await until(() => page.find(at('lesson-question')).exists(), 'the question')
    const first = open_[0]

    // Criterion 2: the table of that moment, and nothing of what came later.
    const { usePuzzleStore } = await import('../../src/stores/puzzle')
    const table = usePuzzleStore().table!
    const before = decisionsOf(st).slice(0, first.decision)
    expect(table.decision).toBe(first.decision)
    expect(table.view.tricks.length * 4 + table.view.current.length).toBe(before.filter((d) => d.chosen >= SLOT.play(0)).length)
    const own = first.judgement.steps.map((s) => s.slot)
    const sent = page.html()
    expect(sent).not.toContain('data-test="agent-tag"')
    expect(page.find(at('puzzle-then')).exists()).toBe(false)
    expect(page.text()).not.toContain(signed(st.result!.entries[0]))

    const answer = async (slots: number[]) => {
      await usePuzzleStore().play(slots)
      await wait()
    }
    // The same mistake again: not solved, and the comparison with that day.
    await answer(own)
    expect(page.get(at('puzzle-verdict')).text()).toBe(t('puzzles.notYet'))
    expect(page.find(at('puzzle-then')).exists()).toBe(true)
    await page.get(at('puzzle-why')).trigger('click')
    await wait()
    expect(page.find(at('layer1')).exists()).toBe(true)
    await page.get(at('explain-close')).trigger('click')
    const marks = () => JSON.parse(localStorage.getItem('tarok.puzzles')!) as { solved: string[]; later: string[] }
    expect(marks()).toEqual({ solved: [], later: [`4715-1#${first.decision}`] })
    await page.get(at('puzzle-next')).trigger('click')
    await until(() => page.find(at('lesson-question')).exists(), 'the second one')

    // The agent's move solves the second.
    const second = open_[1].judgement
    await answer(second.ownSet ? second.ownSet.map(SLOT.discard) : [second.explanation.choice])
    expect(page.get(at('puzzle-verdict')).text()).toBe(t('puzzles.solved'))
    expect(marks().solved).toEqual([`4715-1#${second.explanation.decision}`])
  })

  it('criterion 4: one not solved stands last after a reload; one that cannot be judged as well', SLOW, async () => {
    const [st] = await store('4715')
    const order = (await graded(st)).list
      .filter((x) => x.verdict.rare || x.verdict.grade === 'mistake' || x.verdict.grade === 'blunder')
      .sort((a, b) => b.verdict.gap - a.verdict.gap)
      .map((x) => `4715-1#${x.decision}`)
    const { usePuzzleStore } = await import('../../src/stores/puzzle')
    localStorage.setItem('tarok.puzzles', JSON.stringify({ solved: [], later: [order[0]] }))
    const { page, worker } = await open('#/uganke')
    await until(() => page.find(at('lesson-question')).exists(), 'the question')
    expect(usePuzzleStore().puzzle!.key).toBe(order[1])
    // The sheet with the cards so far is of one question only.
    await page.get(at('puzzle-seen')).trigger('click')
    expect(page.find(at('seen-close')).exists()).toBe(true)
    vi.spyOn(console, 'warn').mockImplementation(() => {})
    const handle = worker.host.handle.bind(worker.host)
    vi.spyOn(worker.host, 'handle').mockImplementation((r) => {
      if (r.kind === 'lessonJudge') throw new Error('no judgement')
      return handle(r)
    })
    await usePuzzleStore().play([usePuzzleStore().table!.legal[0]])
    await wait()
    expect(page.find(at('puzzle-failed')).exists()).toBe(true)
    await page.get(at('puzzle-next')).trigger('click')
    await until(() => page.find(at('lesson-question')).exists(), 'the next one')
    expect(usePuzzleStore().puzzle!.key).toBe(order[2])
    expect(page.find(at('seen-close')).exists()).toBe(false)
  })

  it('a deal under S6 a offers its two contracts', SLOW, async () => {
    // The user passed and the bid counts as a rare one here.
    const [st] = await storeUnder('S6=a', '4715')
    await kept.save('4715-1', {
      version: GRADES_VERSION,
      model: modelFile().sha256,
      list: [{ decision: decisionsOf(st).findIndex((d) => d.seat === 0), phase: 'bidding', slots: [0], grade: 'blunder', rare: true, gap: 99 }],
    })
    const { page } = await open('#/uganke')
    await until(() => page.find(at('lesson-question')).exists(), 'the question')
    expect(page.find(`${at('ladder')} button[data-slot="10"]`).exists()).toBe(true)
  })

  it('criterion 4: "Igraj od tu" opens the moment as a deal', SLOW, async () => {
    const [st] = await store('4711')
    const { page } = await open('#/uganke')
    await until(() => page.find(at('lesson-question')).exists(), 'the question')
    const { usePuzzleStore } = await import('../../src/stores/puzzle')
    const puzzle = usePuzzleStore()
    const { decision } = puzzle.puzzle!.grade
    const { phase, packetSize } = puzzle.table!.view
    await puzzle.play(puzzle.table!.legal.slice(0, phase === 'discard' ? packetSize! : 1))
    await wait()
    await page.get(at('play-from')).trigger('click')
    await until(() => route.value === 'whatIf' && page.find(at('table')).exists(), 'the table')
    const made = (JSON.parse(useGameStore().live!.snapshot) as { current: { actions: number[] } }).current.actions
    expect(made).toEqual(decisionsOf(st).slice(0, decision).map((d) => d.chosen))
  })
})

describe('"Vadba licitiranja"', () => {
  it('criteria 5 to 8: ten hands, one bid each, the agent\'s word, the end and a look back', SLOW, async () => {
    const { page, worker } = await open('#/vadba-licitiranja')
    let good = 0
    let other = 0
    const { useBiddingStore } = await import('../../src/stores/bidding')
    const bidding = useBiddingStore()
    for (let n = 0; n < 10; n++) {
      await until(() => page.find(at('lesson-question')).exists(), `hand ${n + 1}`)
      const st: LessonState = bidding.table!
      expect(st.view.phase).toBe('bidding')
      expect(page.findAll('[data-test=hand] button[data-card]')).toHaveLength(12)
      // Always the lowest legal bid.
      await page.get(`[data-test=table] button[data-slot="${st.legal[0]}"], [data-test=ladder] button[data-slot="${st.legal[0]}"]`).trigger('click')
      await until(() => page.find(at('lesson-answer')).exists(), 'the answer')
      const last = bidding.answers[n]
      if (last.verdict.grade === 'best' || last.verdict.grade === 'good') good++
      if (last.verdict.kind !== 'same') other++
      const shares = page.findAll(at('bid-share'))
      expect(shares.length).toBeGreaterThan(0)
      expect(shares[0].text()).toContain('%')
      expect(page.find(at('bid-grade')).exists()).toBe(true)
      if (n === 0) {
        await page.get(at('bid-why')).trigger('click')
        await wait()
        expect(page.find(at('layer2')).exists()).toBe(true)
        await page.get(at('explain-close')).trigger('click')
      }
      await page.get(at('bid-next')).trigger('click')
      await wait()
    }
    expect(page.get(at('bid-result')).text()).toBe(t('bidding.result', { n: good, all: 10 }))
    const rows = page.findAll(at('bid-other'))
    expect(rows).toHaveLength(other)
    expect(JSON.parse(localStorage.getItem('tarok.bidding')!)).toEqual([{ good, of: 10 }])
    if (other) {
      const asked = worker.sent.filter((r) => r.kind === 'lessonJudge').length
      await rows[0].trigger('click')
      await wait()
      expect(page.find(at('lesson-answer')).exists()).toBe(true)
      await page.get(at('bid-next')).trigger('click')
      await wait()
      expect(page.find(at('bid-result')).exists()).toBe(true)
      expect(worker.sent.filter((r) => r.kind === 'lessonJudge')).toHaveLength(asked)
    }
    // Criterion 8: in no list of deals.
    expect(await sessions.kept()).toEqual([])
    expect(await sessions.loadCurrent()).toBeUndefined()
  })
})

describe('"Napredek"', () => {
  it('criteria 9 to 11: every number is the sum over the grades of the deals', SLOW, async () => {
    const all = await store('4711', '4712')
    const { page } = await open('#/ucenje')
    await page.get(at('learn-progress')).trigger('click')
    await until(() => Object.keys(useGradesStore().byId).length === 2, 'the grades')
    const want = await Promise.all(all.map(graded))
    const sum = (f: (g: (typeof want)[number]) => number) => want.reduce((n, g) => n + f(g), 0)
    const decimal = (x: number) => x.toFixed(1).replace('.', ',')
    expect(page.get(at('progress-deals')).text()).toContain('2')
    expect(page.get(at('progress-mistakes')).text()).toContain(decimal(sum((g) => g.mistakes) / 2))
    expect(page.get(at('progress-blunders')).text()).toContain(decimal(sum((g) => g.blunders) / 2))
    const mean = all.reduce((n, st) => n + st.result!.entries[0], 0) / 2
    expect(page.get(at('progress-mean')).text()).toContain(decimal(Math.abs(mean)))
    expect(page.get(at('progress-few')).text()).toBe(t('progress.few'))
    // The chart has its table, for a screen reader and for the eye.
    expect(page.get(at('progress-chart')).attributes('aria-hidden')).toBe('true')
    expect(page.findAll(`${at('progress-table')} tbody tr`)).toHaveLength(1)
    expect(page.findAll(at('progress-phase'))).toHaveLength(4)
  })

  it('without deals it says so', async () => {
    const { page } = await open('#/napredek')
    expect(page.get(at('progress-none')).text()).toBe(t('progress.none'))
  })
})
