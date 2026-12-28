// The grades of the stored deals (spec 051, criterion 12): computed once per
// model in the background, one decision at a time, and kept. A deal on the
// table comes first: the work stops, and goes on at the next visit.
import { defineStore } from 'pinia'
import type { Judgement } from '../engine/types'
import { dealGrades } from '../explain/judge'
import { isCurrent, toStored, type StoredGrades } from '../explain/stored-grades'
import type { StoredDeal } from '../lib/deals'
import { idbGrades, type GradeStore } from '../lib/storage'
import { route } from '../lib/router'
import { useGameStore } from './game'

let store: GradeStore = idbGrades()
export function setGradeStore(s: GradeStore): void {
  store = s
}

let run: Promise<void> | null = null
/** Grades on their way into the store. */
let saving: Promise<void> = Promise.resolve()

export const useGradesStore = defineStore('grades', {
  state: () => ({
    /** By the deal's id; null where the deal could not be graded. */
    byId: {} as Record<string, StoredGrades | null>,
    /** What was asked for last, in that order. */
    queue: [] as StoredDeal[],
    halted: false,
  }),
  actions: {
    /** Grades for these deals, in this order: the stored ones at once, the others one after another. */
    async want(deals: readonly StoredDeal[]): Promise<void> {
      this.halted = false
      const game = useGameStore()
      await game.modelSettled()
      // The model may have come after the grades of another one were shown.
      const held = Object.fromEntries(Object.entries(this.byId).filter(([, g]) => !g || isCurrent(g, game.modelSha)))
      const missing = deals.filter((d) => !(d.id in held))
      const found = await Promise.resolve()
        .then(() => store.load(missing.map((d) => d.id)))
        .catch(() => [])
      const known: Record<string, StoredGrades> = {}
      found.forEach((g, k) => {
        if (g && isCurrent(g, game.modelSha)) known[missing[k].id] = g
      })
      // What was graded meanwhile stands.
      const now = Object.fromEntries(Object.entries(this.byId).filter(([, g]) => !g || isCurrent(g, game.modelSha)))
      this.byId = { ...known, ...now }
      this.queue = [...deals]
      this.work()
    },

    /** The table, or an evening at a real one, is in use: it has the worker for itself. */
    waits(): boolean {
      const game = useGameStore()
      return this.halted || game.model.state !== 'ready' || route.value === 'adviser' || (game.seated && !!game.live && !game.live.isOver)
    },

    work(): void {
      if (run) return
      const mine = this.grade()
        .catch((err: unknown) => console.warn(err))
        .finally(() => {
          run = null
          // Asked for again while the last step was ending.
          if (this.next() && !this.waits()) this.work()
        })
      run = mine
    },

    /** The first deal asked for that has no grades. */
    next(): StoredDeal | undefined {
      return this.queue.find((d) => !(d.id in this.byId))
    },

    async grade(): Promise<void> {
      for (;;) {
        const next = this.next()
        if (!next || this.waits()) return
        const grades = await this.gradesOf(next.record)
        if (grades === 'stopped') return
        this.byId = { ...this.byId, [next.id]: grades }
        // Not kept (a private window): it is there until the page goes.
        if (grades && !this.halted) {
          saving = Promise.resolve()
            .then(() => store.save(next.id, grades))
            .catch(() => {})
          await saving
        }
      }
    },

    async gradesOf(record: string): Promise<StoredGrades | null | 'stopped'> {
      const game = useGameStore()
      const judgements: Judgement[] = []
      try {
        await game.request<null>({ kind: 'gradeOpen', record })
        for (;;) {
          if (this.waits()) return 'stopped'
          const j = await game.request<Judgement | null>({ kind: 'gradeStep' })
          if (!j) return toStored(game.modelSha!, dealGrades(judgements))
          judgements.push(j)
        }
      } catch (err) {
        console.warn(err)
        return null
      }
    },

    /** Resolves once nothing is under way. */
    async settled(): Promise<void> {
      await run
    },

    /** Stops for good, before the data are deleted. The engine's answer is not waited for: it is not kept. */
    async halt(): Promise<void> {
      this.halted = true
      this.queue = []
      await saving
    },
  },
})
