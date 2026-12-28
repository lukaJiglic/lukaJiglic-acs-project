// The lessons (spec 028): their files, their texts and the done marks. The
// files hold the deals and the steps, found by `src/bots/src/bin/lessons.rs`;
// the words are in docs/lessons/028-texts.md (criterion 13).
import { useStorage } from '@vueuse/core'
import { english } from '../i18n'
import { LESSON_TEXTS } from '../i18n/lesson-texts'
import { LESSON_TEXTS as LESSON_TEXTS_EN } from '../i18n/lesson-texts-en'
import counting from '../lessons/stetje-tarokov.json'
import king from '../lessons/kje-je-kralj.json'
import calledSuit from '../lessons/klicana-barva.json'
import klop from '../lessons/klop.json'
import pagat from '../lessons/pagat-ultimo.json'
import mond from '../lessons/varovanje-monda.json'

/** What a step asks: how many taroks are out, or a move. */
export type Ask = 'taroksOut' | 'move'

export interface LessonDeal {
  /** The engine's record of the deal. */
  record: unknown
  steps: { decision: number; ask: Ask }[]
}

export interface Lesson {
  id: string
  deals: LessonDeal[]
}

/** In the order of the hub, the six of the spec. */
export const LESSONS = [counting, king, mond, pagat, calledSuit, klop] as Lesson[]

export const lessonOf = (id: string): Lesson | null => LESSONS.find((l) => l.id === id) ?? null

/** One step of a lesson, with its place in it. */
export interface Step {
  /** From 1, over all deals of the lesson: the number in the texts' keys. */
  n: number
  deal: number
  decision: number
  ask: Ask
}

export function stepsOf(lesson: Lesson): Step[] {
  return lesson.deals.flatMap((d, deal) => d.steps.map((s) => ({ ...s, deal }))).map((s, i) => ({ n: i + 1, deal: s.deal, decision: s.decision, ask: s.ask }))
}

/** A text of a lesson; `lesson-texts.mjs` checks that each one is there. */
export function lessonText(id: string, key: string): string {
  return (english() ? LESSON_TEXTS_EN : LESSON_TEXTS).Lekcije?.[id]?.[key] ?? ''
}

export const LESSONS_KEY = 'tarok.lessons'

/** The finished lessons of this device, by id (criterion 8). */
export function useDoneLessons() {
  const done = useStorage<string[]>(LESSONS_KEY, [], localStorage, { flush: 'sync' })
  const list = () => (Array.isArray(done.value) ? done.value : [])
  return {
    isDone: (id: string) => list().includes(id),
    markDone: (id: string) => {
      if (!list().includes(id)) done.value = [...list(), id]
    },
  }
}
