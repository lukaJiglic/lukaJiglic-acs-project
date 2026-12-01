// The game and session store (criterion 27). It talks to the engine worker
// by messages only (criterion 26).
import { defineStore } from 'pinia'
import type { EngineClient } from '../engine/client'
import type { Hello } from '../engine/protocol'

export interface ResumeInfo {
  mode: 'play'
  /** The deal's number in the session, from 1. */
  deal: number
  /** The user's running total. */
  score: number
}

export const useGameStore = defineStore('game', {
  state: () => ({
    engineVersion: '',
    resumable: null as ResumeInfo | null,
    client: null as EngineClient | null,
  }),
  actions: {
    connect(client: EngineClient) {
      this.client = client
    },
    async hello() {
      if (!this.client) return
      const h = await this.client.request<Hello>({ kind: 'hello' })
      this.engineVersion = h.engineVersion
    },
  },
})
