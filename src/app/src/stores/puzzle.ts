// "Uganke" (spec 051, criteria 1 to 4): one decision of a stored deal asked
// again. The deal lies in the worker's place of a lesson (spec 028), which
// tells the learner's own view only.
import { useStorage } from '@vueuse/core'
import { defineStore } from 'pinia'
import type { RequestBody } from '../engine/protocol'
import type { Judgement, LessonAnswer, LessonState } from '../engine/types'
import { verdict, type Verdict } from '../explain/judge'
import type { Puzzle, PuzzleMarks } from '../lib/study'
import { useGameStore } from './game'

export const PUZZLES_KEY = 'tarok.puzzles'

/** The marks of this device. */
export function usePuzzleMarks() {
  const stored = useStorage<PuzzleMarks>(PUZZLES_KEY, { solved: [], later: [] }, localStorage, { flush: 'sync' })
  /** A solved puzzle leaves the list; another goes to its end. */
  function mark(key: string, solved: boolean): void {
    const without = (list: readonly string[]) => list.filter((k) => k !== key)
    const old = stored.value
    stored.value = solved ? { solved: [...without(old.solved), key], later: without(old.later) } : { solved: old.solved, later: [...without(old.later), key] }
  }
  return { marks: stored, mark }
}

export interface PuzzleAnswer {
  judgement: Judgement
  verdict: Verdict
  solved: boolean
}

/** Reading 2: the agent's move, or one graded "najboljša" or "dobra". */
export const isGood = (v: Verdict): boolean => v.kind === 'same' || v.grade === 'best' || v.grade === 'good'

/** Another puzzle, or none: late answers are for the one before. */
let run = 0

export const usePuzzleStore = defineStore('puzzle', {
  state: () => ({
    puzzle: null as Puzzle | null,
    table: null as LessonState | null,
    answer: null as PuzzleAnswer | null,
    busy: false,
    failed: false,
  }),
  getters: {
    canAct: (s) => !!s.table && !s.answer && !s.busy,
  },
  actions: {
    request<T>(body: RequestBody): Promise<T> {
      return useGameStore().request<T>(body)
    },

    async open(puzzle: Puzzle): Promise<void> {
      const mine = ++run
      this.$reset()
      this.puzzle = puzzle
      try {
        // One request: another page may lay its own deal meanwhile.
        const st = await this.request<LessonState>({ kind: 'lessonOpen', record: puzzle.deal.record, to: puzzle.grade.decision })
        if (mine === run) this.table = st
      } catch (err) {
        if (mine !== run) return
        console.warn(err)
        // One that cannot be laid must not stand first again.
        usePuzzleMarks().mark(puzzle.key, false)
        this.failed = true
      }
    },

    async play(slots: number[]): Promise<void> {
      if (!this.canAct || !this.puzzle) return
      const mine = run
      this.busy = true
      try {
        const { judgement } = await this.request<LessonAnswer>({ kind: 'lessonJudge', slots })
        if (mine !== run) return
        const v = verdict(judgement)
        this.answer = { judgement, verdict: v, solved: isGood(v) }
        usePuzzleMarks().mark(this.puzzle.key, this.answer.solved)
      } catch (err) {
        if (mine !== run) return
        console.warn(err)
        usePuzzleMarks().mark(this.puzzle.key, false)
        this.failed = true
      } finally {
        if (mine === run) this.busy = false
      }
    },

    /** Off the table; the next one may come. */
    clear(): void {
      run++
      this.$reset()
    },

    leave(): void {
      this.clear()
      this.request<null>({ kind: 'lessonClose' }).catch((err: unknown) => console.warn(err))
    },
  },
})
