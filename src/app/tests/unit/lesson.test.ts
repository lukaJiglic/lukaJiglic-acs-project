// The lesson mode (spec 028, criteria 5 to 8) on the real engine: the whole
// lesson, a wrong answer, the number, the hidden cards, and the done mark.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Judgement } from '../../src/engine/types'
import { cardLabel, isTarok } from '../../src/game/cards'
import { slotCard, slotGroup } from '../../src/game/slots'
import { LESSONS, LESSONS_KEY, lessonOf, lessonText, stepsOf, type Lesson } from '../../src/lib/lessons'
import { goBack, navigate, resolveRoute, route, lessonId } from '../../src/lib/router'
import { useAdviserStore } from '../../src/stores/adviser'
import { useGameStore } from '../../src/stores/game'
import { setLessonSleep, useLessonStore } from '../../src/stores/lesson'
import LearnView from '../../src/views/LearnView.vue'
import LessonView from '../../src/views/LessonView.vue'
import { disposeWorkers, inProcessClient, type InProcessWorker } from './engine-helper'

const SLOW = 120_000
let w: VueWrapper | null = null
let worker: InProcessWorker

beforeEach(() => {
  localStorage.clear()
  setActivePinia(createPinia())
  setLessonSleep(() => Promise.resolve())
})
afterEach(() => {
  w?.unmount()
  w = null
  disposeWorkers()
  vi.restoreAllMocks()
})

async function until(ok: () => boolean) {
  for (let i = 0; i < 5000 && !ok(); i++) await new Promise((r) => setTimeout(r, 0))
  if (!ok()) throw new Error(`waited in vain: ${w?.html().slice(0, 2000)}`)
  await flushPromises()
}

async function engine(model = true) {
  const game = useGameStore()
  const made = inProcessClient()
  worker = made.worker
  worker.modelFails = !model
  game.connect(made.client)
  await game.hello()
  if (!model) vi.spyOn(console, 'error').mockImplementation(() => {})
  await game.loadModel()
  return game
}

async function open(id: string) {
  w = mount(LessonView, { props: { id }, attachTo: document.body })
  await flushPromises()
  return useLessonStore()
}

const has = (name: string) => w!.find(`[data-test=${name}]`).exists()
const text = (name: string) => w!.find(`[data-test=${name}]`).text()
const click = async (name: string) => {
  await w!.find(`[data-test=${name}]`).trigger('click')
  await flushPromises()
}
const asked = () => until(() => has('lesson-question'))
const answered = () => until(() => has('lesson-answer'))

async function typeNumber(n: number) {
  for (const d of String(n)) await click(`digit-${d}`)
  await click('digit-ok')
}
/** A card from the hand, or an announcement from the bar. */
async function playSlot(slot: number) {
  if (slotGroup(slot) === 'play') {
    await w!.find(`[data-test=hand] [data-slot="${slot}"]`).trigger('click')
    await click('play')
  } else {
    await w!.find(`[data-test=action-bar] [data-slot="${slot}"]`).trigger('click')
  }
  await answered()
}
const storedSlot = (lesson: Lesson, n: number) => {
  const s = stepsOf(lesson)[n]
  return (lesson.deals[s.deal].record as { decisions: { chosen: number }[] }).decisions[s.decision].chosen
}
const wrongSlot = (lesson: Lesson, n: number) => {
  const s = stepsOf(lesson)[n]
  return (lesson.deals[s.deal].steps.find((x) => x.decision === s.decision && x.ask === 'move') as unknown as { wrong: number }).wrong
}

describe('criterion 5: the flow', () => {
  it.each(LESSONS.map((l) => l.id))('%s: every step with the taught answer, to the point', async (id) => {
    await engine()
    const store = await open(id)
    const lesson = lessonOf(id)!
    const steps = stepsOf(lesson)
    for (const step of steps) {
      await asked()
      expect(text('lesson-question')).toContain(lessonText(id, `vprašanje ${step.n}`))
      expect(w!.findAll('.dot')).toHaveLength(steps.length)
      expect(w!.findAll('.dot.full')).toHaveLength(step.n - 1)
      expect(store.table!.decision).toBe(step.decision)
      if (step.ask === 'taroksOut') {
        await typeNumber(store.table!.facts.taroksOut)
        await answered()
        expect(text('lesson-count')).toMatch(/^Prav/)
      } else {
        await playSlot(storedSlot(lesson, step.n - 1))
        expect(text('lesson-agent')).toContain('Enako kot ti.')
        expect(has('lesson-stored')).toBe(false)
      }
      expect(text('lesson-sentence')).toBe(lessonText(id, `odgovor ${step.n}`))
      await click('lesson-next')
    }
    await until(() => has('lesson-point'))
    expect(text('lesson-point')).toContain(lessonText(id, 'poanta'))
    expect(w!.findAll('.dot.full')).toHaveLength(steps.length)
  }, SLOW)

  it('another answer: the agent\'s move without a number, and the deal goes on with the stored one', async () => {
    await engine()
    const store = await open('varovanje-monda')
    const lesson = lessonOf('varovanje-monda')!
    await asked()
    await playSlot(wrongSlot(lesson, 0))
    const stored = cardLabel(slotCard(storedSlot(lesson, 0)))
    expect(text('lesson-agent')).toMatch(/^Agent bi .*\. Tvoja poteza: .*\./)
    // D318: no points in card play.
    expect(text('lesson-agent')).not.toMatch(/točk/)
    expect(text('lesson-stored')).toBe(`Igra gre naprej s potezo lekcije: ${stored}.`)
    expect(w!.findAll('[data-test=hand] .agent')).toHaveLength(1)
    await click('lesson-next')
    await asked()
    const own = store.table!.view.tricks.flatMap((x) => x.cards)
    expect(own).toContain(slotCard(storedSlot(lesson, 0)))
    expect(own).not.toContain(slotCard(wrongSlot(lesson, 0)))
  }, SLOW)

  it('"Preskoči" goes to the question at once', async () => {
    let release: () => void = () => {}
    setLessonSleep(() => new Promise((r) => (release = r)))
    await engine()
    const store = await open('varovanje-monda')
    await until(() => has('lesson-skip'))
    expect(store.table!.decision).toBe(0)
    await click('lesson-skip')
    release()
    await asked()
    expect(worker.sent.filter((m) => m.kind === 'lessonStep')).toHaveLength(1)
  }, SLOW)

  it('"Preskoči" pressed between two deals holds for the next deal', async () => {
    await engine()
    const store = await open('varovanje-monda')
    const lesson = lessonOf('varovanje-monda')!
    for (let n = 0; n < 3; n++) {
      await asked()
      await playSlot(storedSlot(lesson, n))
      if (n < 2) await click('lesson-next')
    }
    // The pause after the last trick of the first deal: here the learner presses.
    let release: () => void = () => {}
    setLessonSleep(() => new Promise((r) => (release = r)))
    await click('lesson-next')
    await until(() => has('lesson-skip'))
    await click('lesson-skip')
    setLessonSleep(() => Promise.resolve())
    const before = worker.sent.filter((m) => m.kind === 'lessonStep').length
    release()
    await asked()
    expect(store.at).toBe(3)
    // At most the answered move, and one step to the question.
    expect(worker.sent.filter((m) => m.kind === 'lessonStep').length - before).toBeLessThanOrEqual(2)
  }, SLOW)
})

describe('criterion 6a: the number', () => {
  it('a wrong number gives the right one, counted from what the learner sees', async () => {
    await engine()
    const store = await open('stetje-tarokov')
    await asked()
    const out = store.table!.facts.taroksOut
    await typeNumber(out + 10)
    await answered()
    expect(text('lesson-count')).toBe(`Ni prav. Zunaj: ${out}, tvoj odgovor: ${out + 10}.`)
    const a = store.answer!
    if (a.ask !== 'taroksOut') throw new Error('a number')
    expect(a.hand + a.played + a.other + a.out).toBe(22)
    expect(a.other).toBeGreaterThanOrEqual(0)
    // The file asks, and never tells the number.
    expect(JSON.stringify(lessonOf('stetje-tarokov')!.deals[0].steps[0])).toBe(`{"decision":${store.step!.decision},"ask":"taroksOut"}`)
  }, SLOW)
})

describe('criterion 6a: what the count is made of', () => {
  it('the cards seen so far are open to the learner, also after "Preskoči", and give the number', async () => {
    await engine()
    const store = await open('stetje-tarokov')
    const lesson = lessonOf('stetje-tarokov')!
    for (const step of stepsOf(lesson)) {
      await asked()
      if (step.ask === 'move') {
        expect(has('lesson-seen')).toBe(false)
        await playSlot(storedSlot(lesson, step.n - 1))
      } else {
        await click('lesson-seen')
        const cards = w!.findAll('[data-test=seen-sheet] [data-card]').map((c) => Number(c.attributes('data-card')))
        expect(new Set(cards).size).toBe(cards.length)
        const hand = store.table!.view.hand
        expect(cards.some((c) => hand.includes(c))).toBe(false)
        const taroks = [...cards, ...hand].filter(isTarok).length
        expect(22 - taroks).toBe(store.table!.facts.taroksOut)
        await click('seen-close')
        expect(has('seen-sheet')).toBe(false)
        await typeNumber(22 - taroks)
        await answered()
        expect(text('lesson-count')).toMatch(/^Prav/)
      }
      await click('lesson-next')
    }
  }, SLOW)
})

describe('criterion 7: nothing hidden is shown', () => {
  it('a lesson with other hidden cards looks the same up to the first difference', async () => {
    const twin = JSON.parse(readFileSync(join(__dirname, 'lesson-twin.json'), 'utf8')) as unknown
    const lesson = lessonOf('varovanje-monda')!
    const seen: string[][] = []
    const records = [lesson.deals[0].record, twin]
    try {
      for (const record of records) {
        lesson.deals[0].record = record
        setActivePinia(createPinia())
        await engine()
        const shots: string[] = []
        // Without the moment of a card's flight: that is the clock, not the deal.
        const shot = () => shots.push(w!.html().replace(/ style="(?:opacity|transform)[^"]*"/g, ''))
        setLessonSleep(async () => {
          await flushPromises()
          shot()
        })
        await open('varovanje-monda')
        await asked()
        shot()
        await playSlot(wrongSlot(lesson, 0))
        shot()
        seen.push(shots)
        w!.unmount()
        w = null
      }
    } finally {
      lesson.deals[0].record = records[0]
    }
    expect(seen[0].length).toBeGreaterThan(20)
    expect(seen[1]).toEqual(seen[0])
  }, SLOW)
})

describe('criterion 8 and reading 7', () => {
  it('leaving starts the lesson again; only a finished one is marked in the hub', async () => {
    await engine()
    let store = await open('varovanje-monda')
    const lesson = lessonOf('varovanje-monda')!
    await asked()
    await playSlot(storedSlot(lesson, 0))
    await click('lesson-next')
    await asked()
    expect(store.at).toBe(1)
    w!.unmount()
    w = mount(LearnView)
    expect(has('lesson-done')).toBe(false)
    w.unmount()

    store = await open('varovanje-monda')
    await asked()
    expect(store.at).toBe(0)
    for (let n = 0; n < store.steps.length; n++) {
      await asked()
      await playSlot(storedSlot(lesson, n))
      await click('lesson-next')
    }
    await until(() => has('lesson-point'))
    w!.unmount()
    expect(JSON.parse(localStorage.getItem(LESSONS_KEY)!)).toEqual(['varovanje-monda'])
    w = mount(LearnView)
    expect(w.findAll('[data-test=lesson-done]')).toHaveLength(1)
    expect(w.find('[data-test=lesson-varovanje-monda] [data-test=lesson-done]').exists()).toBe(true)
  }, SLOW)

  it('changes no session, no coached game and no evening', async () => {
    const game = await engine()
    await game.start('rules', 0, undefined, 'medium')
    await until(() => game.canAct || !!game.live?.isOver)
    game.stop()
    const adviser = useAdviserStore()
    const before = [JSON.stringify(game.live), JSON.stringify(adviser.$state)]
    await open('varovanje-monda')
    await asked()
    await playSlot(wrongSlot(lessonOf('varovanje-monda')!, 0))
    await click('lesson-next')
    w!.unmount()
    w = null
    await flushPromises()
    expect([JSON.stringify(game.live), JSON.stringify(adviser.$state)]).toEqual(before)
    const live = JSON.parse(before[0]) as Record<string, unknown>
    delete live.botMove
    expect(await game.request({ kind: 'state' })).toEqual(live)
  }, SLOW)
})

describe('the edges', () => {
  it('without the model the lesson says so', async () => {
    await engine(false)
    await open('varovanje-monda')
    expect(text('lesson-wait')).toBe('Model ni na voljo. Lekcija brez njega ne gre.')
    // The model is there after all: the lesson starts.
    worker.modelFails = false
    await click('lesson-retry')
    await asked()
  }, SLOW)

  it('a lesson that is not there', async () => {
    await engine()
    await open('kje-je-mond')
    expect(text('lesson-wait')).toBe('Te lekcije ni.')
  }, SLOW)

  it('a failure in the worker is said, and the lesson can start again', async () => {
    await engine()
    vi.spyOn(console, 'error').mockImplementation(() => {})
    const store = await open('varovanje-monda')
    await asked()
    const host = worker.host as unknown as { handle: (r: { kind: string }) => unknown }
    const real = host.handle.bind(worker.host)
    const spy = vi.spyOn(host, 'handle').mockImplementation((r) => {
      if (r.kind === 'lessonJudge') throw new Error('broken')
      return real(r) as Judgement
    })
    await w!.find(`[data-test=hand] [data-slot="${storedSlot(lessonOf('varovanje-monda')!, 0)}"]`).trigger('click')
    await click('play')
    await until(() => has('lesson-failed'))
    spy.mockRestore()
    await w!.find('.foot button').trigger('click')
    await asked()
    expect(store.at).toBe(0)
  }, SLOW)

  it('the route holds the lesson', () => {
    expect(resolveRoute('#/lekcija/varovanje-monda')).toBe('lesson')
    navigate('lesson', 'stetje-tarokov')
    expect([route.value, lessonId.value, window.location.hash]).toEqual(['lesson', 'stetje-tarokov', '#/lekcija/stetje-tarokov'])
    navigate('learn')
    expect([route.value, lessonId.value]).toEqual(['learn', ''])
    // Opened by a link: "Nazaj na Učenje" goes there, not to Home.
    goBack()
    goBack()
    goBack('learn')
    expect(route.value).toBe('learn')
  })
})
