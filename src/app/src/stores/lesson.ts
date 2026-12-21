// A lesson under way (spec 028): the deal plays itself to a step, a card
// asks, the learner answers, and the deal goes on with the stored move
// (D320). One store for this concern: it shares only the worker and the
// loaded model with the other modes (reading 7).
import { defineStore } from 'pinia'
import type { RequestBody } from '../engine/protocol'
import type { LessonAnswer, LessonState } from '../engine/types'
import { verdict, type Verdict } from '../explain/judge'
import { isTarok } from '../game/cards'
import { stepsOf, useDoneLessons, type Lesson, type Step } from '../lib/lessons'
import { useGameStore, type Pause } from './game'

/** The pace between two steps: quick, but each card can be seen. */
export const MOVE_MS = 350
export const TRICK_MS = 900

/** The learner's count, and how it comes about: 22 is the sum of the four parts. */
export interface NumberAnswer {
  ask: 'taroksOut'
  own: number
  out: number
  hand: number
  played: number
  /** Seen in the talon, or laid away by the learner or in the open. */
  other: number
}

export interface MoveAnswer extends LessonAnswer {
  ask: 'move'
  slot: number
  verdict: Verdict
}

const TAROKS = 22

/** Another lesson, or none: the run under way stops at its next step. */
let run = 0
let pauses = 0
let sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms))
export function setLessonSleep(f: (ms: number) => Promise<void>): void {
  sleep = f
}

export const useLessonStore = defineStore('lesson', {
  state: () => ({
    steps: [] as Step[],
    /** The step asked now, or the one the deal plays to. */
    at: 0,
    phase: 'playing' as 'playing' | 'ask' | 'answered' | 'done' | 'failed',
    table: null as LessonState | null,
    answer: null as NumberAnswer | MoveAnswer | null,
    pause: null as Pause | null,
    /** The learner does not want to watch the deal up to the step. */
    skip: false,
    busy: false,
  }),
  getters: {
    step: (s): Step | null => s.steps[s.at] ?? null,
    canAct: (s) => s.phase === 'ask' && s.steps[s.at]?.ask === 'move' && !s.busy,
  },
  actions: {
    request<T>(body: RequestBody): Promise<T> {
      return useGameStore().request<T>(body)
    },

    /** Starts the lesson from its first step (criterion 8). */
    async start(lesson: Lesson) {
      this.$reset()
      this.steps = stepsOf(lesson)
      await this.guard((mine) => this.playTo(lesson, mine), ++run)
    },

    /** Leaves the lesson; nothing of it is kept. */
    leave() {
      run++
      this.$reset()
      this.request<null>({ kind: 'lessonClose' }).catch((err: unknown) => console.warn(err))
    },

    /** Runs a part of the lesson; an error ends it, unless it is not this one any more. */
    async guard(part: (mine: () => boolean) => Promise<void>, id = run) {
      const mine = () => id === run
      try {
        await part(mine)
      } catch (err) {
        if (!mine()) return
        console.error(err)
        this.phase = 'failed'
      }
    },

    /** The deal plays itself to the step, and the step is asked. */
    async playTo(lesson: Lesson, mine: () => boolean) {
      const step = this.steps[this.at]
      const before = this.steps[this.at - 1]
      this.phase = 'playing'
      this.answer = null
      if (step.deal !== before?.deal) {
        const opened = await this.request<LessonState>({ kind: 'lessonOpen', record: JSON.stringify(lesson.deals[step.deal].record) })
        if (!mine()) return
        this.table = opened
      }
      while (this.table!.decision < step.decision) {
        await this.wait(MOVE_MS)
        if (!mine()) return
        await this.move(this.skip ? step.decision : this.table!.decision + 1, mine)
        if (!mine()) return
      }
      this.phase = 'ask'
    },

    /** Makes the stored moves up to a decision; a finished trick stays for a moment. */
    async move(to: number, mine: () => boolean) {
      const tricks = this.table!.view.tricks.length
      const st = await this.request<LessonState>({ kind: 'lessonStep', to })
      if (!mine()) return
      this.table = st
      if (st.view.tricks.length === tricks || this.skip) return
      this.pause = { id: ++pauses, trick: st.view.tricks[st.view.tricks.length - 1], tap: false }
      await this.wait(TRICK_MS)
      if (mine()) this.pause = null
    },

    wait(ms: number): Promise<void> {
      return this.skip ? Promise.resolve() : sleep(ms)
    },

    /** The number the learner gave. The right one is counted from their own view (criterion 6a). */
    count(own: number) {
      if (this.phase !== 'ask' || this.step?.ask !== 'taroksOut') return
      const { view, facts } = this.table!
      const hand = view.hand.filter(isTarok).length
      const played = [...view.tricks.flatMap((x) => x.cards), ...view.current.map((x) => x.card)].filter(isTarok).length
      const out = facts.taroksOut
      this.answer = { ask: 'taroksOut', own, out, hand, played, other: TAROKS - out - hand - played }
      this.phase = 'answered'
    },

    /** The learner's move: the agent says what it thinks, and nothing is played yet. */
    async play(slot: number) {
      if (!this.canAct || !this.table!.legal.includes(slot)) return
      this.busy = true
      await this.guard(async (mine) => {
        const answer = await this.request<LessonAnswer>({ kind: 'lessonJudge', slots: [slot] })
        if (!mine()) return
        this.answer = { ask: 'move', slot, verdict: verdict(answer.judgement), ...answer }
        this.phase = 'answered'
      })
      this.busy = false
    },

    /** "Naprej": the stored move, then the next step or the end. */
    async next(lesson: Lesson) {
      if (this.phase !== 'answered') return
      const step = this.steps[this.at]
      this.phase = 'playing'
      this.skip = false
      await this.guard(async (mine) => {
        const after = this.steps[this.at + 1]
        // Between two deals and at the end the answered move is still seen on the table.
        if (step.ask === 'move' && after?.deal !== step.deal) {
          await this.move(step.decision + 1, mine)
          if (!mine()) return
          await this.wait(TRICK_MS)
          if (!mine()) return
        }
        if (!after) {
          this.phase = 'done'
          useDoneLessons().markDone(lesson.id)
          return
        }
        this.at += 1
        await this.playTo(lesson, mine)
      })
    },
  },
})
