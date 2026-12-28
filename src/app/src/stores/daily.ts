// "Igra dneva" (spec 050, criteria 7 to 9): one deal for each day, the same
// on every device, with the user's entry and the agent's on the same cards.
import { useStorage } from '@vueuse/core'
import { defineStore } from 'pinia'
import { DEFAULT_TEMPERATURE, type DailyDeal } from '../engine/protocol'
import type { AgentDealState, SingleDeal } from '../engine/types'
import { dayNumber } from '../lib/single'
import { useGameStore } from './game'

export const DAILY_KEY = 'tarok.daily'

export interface DayResult {
  /** The user's entry. */
  own: number
  /** The agent's entry in the user's seat; null until its deal is played. */
  agent: number | null
}

// One deal of the agent at a time: the worker holds one.
let queue: Promise<unknown> = Promise.resolve()

export const useDailyStore = defineStore('daily', () => {
  const results = useStorage<Record<string, DayResult>>(DAILY_KEY, {}, localStorage, { flush: 'sync' })
  const game = useGameStore()

  /** The deal of a day: its cards and dealer, the Default's rules, the agent at its strongest step. */
  async function dealOf(day: string): Promise<SingleDeal> {
    const { cards, dealer } = await game.request<DailyDeal>({ kind: 'dailyDeal', date: dayNumber(day) })
    return { cards, dealer, radelci: [0, 0, 0, 0], level: 'net', temperature: DEFAULT_TEMPERATURE }
  }

  /** The user's deal of the day is over. A day counts once. */
  function finish(day: string, own: number): void {
    if (!results.value[day]) results.value = { ...results.value, [day]: { own, agent: null } }
  }

  /** Lets the agent play the day, unless it has. One move at a time, so the worker answers in between. */
  function agentFor(day: string): Promise<void> {
    const turn = queue.then(async () => {
      await game.modelSettled()
      if (game.model.state !== 'ready' || results.value[day]?.agent !== null) return
      let st = await game.request<AgentDealState>({ kind: 'agentDeal', deal: await dealOf(day) })
      while (!st.over) st = await game.request<AgentDealState>({ kind: 'agentDealStep' })
      // The data may have been deleted meanwhile.
      const own = results.value[day]?.own
      if (own !== undefined) results.value = { ...results.value, [day]: { own, agent: st.entries![0] } }
    })
    queue = turn.catch(() => {})
    return turn
  }

  return { results, dealOf, finish, agentFor }
})
