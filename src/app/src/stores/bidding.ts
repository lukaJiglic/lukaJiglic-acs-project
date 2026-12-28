// "Vadba licitiranja" (spec 051, criteria 5 to 8): a round of ten hands, one
// bid each, against the agent's. Only the round's number is kept.
import { useStorage } from '@vueuse/core'
import { defineStore } from 'pinia'
import type { RequestBody } from '../engine/protocol'
import type { Judgement, LessonAnswer, LessonState, Why } from '../engine/types'
import { verdict, type Verdict } from '../explain/judge'
import { useGameStore } from './game'
import { isGood } from './puzzle'

export const HANDS = 10
export const ROUNDS_KEY = 'tarok.bidding'
/** How many rounds are kept. */
const ROUNDS = 20

export interface Round {
  good: number
  of: number
}
export const useRounds = () => useStorage<Round[]>(ROUNDS_KEY, [], localStorage, { flush: 'sync' })

export interface BidAnswer {
  table: LessonState
  judgement: Judgement
  verdict: Verdict
}

let run = 0

/** A seed for the round's hands: 64 bits. */
function freshSeed(): string {
  return crypto.getRandomValues(new BigUint64Array(1))[0].toString()
}

export const useBiddingStore = defineStore('bidding', {
  state: () => ({
    seed: '',
    /** The hand on the table, from 0. */
    at: 0,
    phase: 'loading' as 'loading' | 'ask' | 'answered' | 'end' | 'look' | 'failed',
    table: null as LessonState | null,
    answers: [] as BidAnswer[],
    /** The answer shown: the one just given, or one looked at again. */
    shown: null as BidAnswer | null,
    busy: false,
    /** "Zakaj?" of an earlier hand: which hand lies in the worker. */
    lies: 0,
    /** The hand looked at again, from 0. */
    lookedAt: 0,
  }),
  getters: {
    canAct: (s) => s.phase === 'ask' && !s.busy,
    good: (s) => s.answers.filter((a) => isGood(a.verdict)).length,
    /** The hands with another bid than the agent's. */
    others: (s) => s.answers.flatMap((a, k) => (a.verdict.kind === 'same' ? [] : [{ hand: k + 1, answer: a }])),
  },
  actions: {
    request<T>(body: RequestBody): Promise<T> {
      return useGameStore().request<T>(body)
    },

    async start(): Promise<void> {
      run++
      this.$reset()
      this.seed = freshSeed()
      await this.deal()
    },

    /** A part of the round; its error ends the round, unless it was left. */
    async guard(part: (mine: () => boolean) => Promise<void>): Promise<void> {
      const id = run
      const mine = () => id === run
      try {
        await part(mine)
      } catch (err) {
        if (!mine()) return
        console.warn(err)
        this.phase = 'failed'
      }
    },

    deal(): Promise<void> {
      this.phase = 'loading'
      this.shown = null
      return this.guard(async (mine) => {
        const st = await this.request<LessonState>({ kind: 'bidHand', seed: this.seed, n: this.at })
        if (!mine()) return
        this.table = st
        this.lies = this.at
        this.phase = 'ask'
      })
    },

    async bid(slot: number): Promise<void> {
      if (!this.canAct || !this.table!.legal.includes(slot)) return
      this.busy = true
      const id = run
      await this.guard(async (mine) => {
        const { judgement } = await this.request<LessonAnswer>({ kind: 'lessonJudge', slots: [slot] })
        if (!mine()) return
        this.shown = { table: this.table!, judgement, verdict: verdict(judgement) }
        this.answers.push(this.shown)
        this.phase = 'answered'
      })
      if (id === run) this.busy = false
    },

    /** "Naprej": the next hand, or the end of the round; from a look back, the end again. */
    async next(): Promise<void> {
      if (this.phase === 'look') {
        this.phase = 'end'
        this.shown = null
      }
      if (this.phase !== 'answered') return
      if (this.at + 1 < HANDS) {
        this.at++
        return this.deal()
      }
      this.phase = 'end'
      this.shown = null
      const rounds = useRounds()
      rounds.value = [...rounds.value, { good: this.good, of: HANDS }].slice(-ROUNDS)
    },

    look(hand: number): void {
      this.shown = this.answers[hand]
      this.lookedAt = hand
      this.phase = 'look'
    },

    /** The numbers of spec 027 for the hand shown. An earlier hand is laid again first. */
    async why(choice: number, wanted?: number): Promise<Why> {
      const hand = this.phase === 'look' ? this.lookedAt : this.at
      if (hand !== this.lies) {
        await this.request<LessonState>({ kind: 'bidHand', seed: this.seed, n: hand })
        this.lies = hand
      }
      return useGameStore().counted(this.request<Why>({ kind: 'lessonWhy', choice, wanted }))
    },

    leave(): void {
      run++
      this.$reset()
      this.request<null>({ kind: 'lessonClose' }).catch((err: unknown) => console.warn(err))
    },
  },
})
