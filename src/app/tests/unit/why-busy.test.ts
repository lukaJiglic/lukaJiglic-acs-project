// Spec 027: the numbers of the panel are computed in the one worker, so a move
// tapped meanwhile waits. The store counts them, and the table says "računam"
// while one is under way and no panel shows it.
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import type { EngineClient } from '../../src/engine/client'
import { useAdviserStore } from '../../src/stores/adviser'
import { useGameStore } from '../../src/stores/game'

interface Waiting {
  done: (x: unknown) => void
  failed: (e: Error) => void
}

describe('how many numbers of the panel are being computed', () => {
  let asked: Waiting[]
  const client = { request: () => new Promise((done, failed) => asked.push({ done, failed })) } as unknown as EngineClient
  beforeEach(() => {
    asked = []
    setActivePinia(createPinia())
  })

  it('counts each until it is answered or fails', async () => {
    const game = useGameStore()
    game.connect(client)
    expect(game.computing).toBe(0)
    const a = game.why(135)
    const b = game.why(135, 134)
    expect(game.computing).toBe(2)
    asked[0].done({})
    await a
    expect(game.computing).toBe(1)
    asked[1].failed(new Error('x'))
    await expect(b).rejects.toThrow('x')
    expect(game.computing).toBe(0)
  })

  it('counts the adviser’s too: it is the same worker', async () => {
    const game = useGameStore()
    game.connect(client)
    const a = useAdviserStore().why(135)
    expect(game.computing).toBe(1)
    asked[0].done({})
    await a
    expect(game.computing).toBe(0)
  })
})
