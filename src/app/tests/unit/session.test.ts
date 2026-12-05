// The session in the game store, with the real engine in-process and a
// fake IndexedDB: criteria 33, 47, 49 (store part), 50, 52, 53, 54.
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { randomSeed, setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { idbStore, type SessionStore } from '../../src/lib/storage'
import { useSettings } from '../../src/lib/settings'
import { inProcessClient, Picker } from './engine-helper'

let db = 0
let sleeps: number[] = []

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`test-${++db}`))
  sleeps = []
  setSleep(async (ms) => {
    sleeps.push(ms)
  })
})

async function ready() {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  game.connect(client)
  await game.hello()
  await game.init()
  return { game, worker }
}

/** Waits until the bots have nothing more to do. */
async function settle(game: ReturnType<typeof useGameStore>) {
  for (let i = 0; i < 2000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
    if (game.pause) game.clearPause()
    await new Promise((r) => setTimeout(r, 0))
  }
}

async function playDeal(game: ReturnType<typeof useGameStore>, pick: Picker) {
  await settle(game)
  while (!game.live!.isOver) {
    const legal = game.live!.legal
    await game.act([legal[pick.index(legal.length)]])
    await settle(game)
  }
}

describe('criterion 33: a fresh seed for each session', () => {
  it('comes from crypto.getRandomValues, 64 bits', () => {
    const seeds = new Set(Array.from({ length: 50 }, randomSeed))
    expect(seeds.size).toBe(50)
    for (const s of seeds) expect(BigInt(s) < 1n << 64n).toBe(true)
  })

  it('"Začni" starts a session at the chosen level and marks the first run done', async () => {
    const { game } = await ready()
    await game.start('random')
    expect(game.live!.info.level).toBe('random')
    expect(game.live!.info.deal).toBe(1)
    expect(useSettings().everStarted.value).toBe(true)
  })
})

describe('criterion 47: bots act one at a time with the speed delay', () => {
  it('each bot step waits for the bot delay; the user cannot act out of turn', async () => {
    useSettings().speed.value = 'hitro'
    const { game, worker } = await ready()
    await game.start('rules')
    await settle(game)
    // The seed is random: when the user acts first, no bot has acted yet.
    // One user action makes the bots act, so the check below is never empty.
    if (worker.sent.every((r) => r.kind !== 'botStep') && !game.live!.isOver) {
      await game.act([game.live!.legal[0]])
      await settle(game)
    }
    const botSteps = worker.sent.filter((r) => r.kind === 'botStep').length
    expect(botSteps).toBeGreaterThan(0)
    expect(sleeps.filter((ms) => ms === 250).length).toBeGreaterThanOrEqual(botSteps)
    if (!game.live!.isOver) {
      expect(game.live!.toAct).toBe(0)
      // While a bot is to act, act() sends nothing.
      game.live = { ...game.live!, toAct: 1 }
      const before = worker.sent.length
      await game.act([0])
      expect(worker.sent.length).toBe(before)
    }
  })
})

describe('criterion 52: the unfinished session is written after every action', () => {
  it('each action leaves the store holding the latest snapshot', async () => {
    const store = idbStore(`test-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.start('rules')
    await settle(game)
    const pick = new Picker(3n)
    for (let k = 0; k < 5 && !game.live!.isOver; k++) {
      const legal = game.live!.legal
      const n = JSON.parse(game.live!.snapshot).current.actions.length
      await game.act([legal[pick.index(legal.length)]])
      // The write of the user's action is done when act() returns.
      expect(JSON.parse((await store.loadCurrent())!.snapshot).current.actions.length).toBeGreaterThan(n)
      await settle(game)
      expect((await store.loadCurrent())!.snapshot).toBe(game.live!.snapshot)
    }
    const stored = (await store.loadCurrent())!
    expect(stored.status).toBe('open')
    expect(stored.snapshot).toBe(game.live!.snapshot)
  })
})

describe('criterion 49 (store part): a restore gives the same table and the same bot actions', () => {
  it('two stores, one restored from the other\'s storage', async () => {
    const store = idbStore(`test-${++db}`)
    setSessionStore(store)
    const a = await ready()
    await a.game.start('random')
    await settle(a.game)
    const pick = new Picker(9n)
    for (let k = 0; k < 3 && !a.game.live!.isOver; k++) {
      const legal = a.game.live!.legal
      await a.game.act([legal[pick.index(legal.length)]])
      await settle(a.game)
    }
    const snapshot = a.game.live!.snapshot
    setActivePinia(createPinia())
    const b = await ready()
    expect(b.game.resumable).not.toBeNull()
    expect(await b.game.resume()).toBe(true)
    await settle(b.game)
    expect(b.game.live!.view).toEqual(a.game.live!.view)
    expect(b.game.live!.legal).toEqual(a.game.live!.legal)
    expect(b.game.live!.info.totals).toEqual(a.game.live!.info.totals)
    expect(JSON.parse(b.game.live!.snapshot).current.actions).toEqual(JSON.parse(snapshot).current.actions)
  })
})

describe('criterion 50: next deal and the end of the session', () => {
  it('"Naslednja igra" deals on; "Končaj sejo" settles and keeps the session as finished', async () => {
    const store = idbStore(`test-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.start('rules')
    const pick = new Picker(5n)
    await playDeal(game, pick)
    expect(game.live!.info.rows).toHaveLength(1)
    await game.nextDeal()
    expect(game.live!.info.deal).toBe(2)
    await playDeal(game, pick)
    await game.endSession()
    const ended = game.live!.info.ended!
    for (let s = 0; s < 4; s++) {
      expect(ended.penalty[s]).toBe(-70 * game.live!.info.radelci[s])
      expect(ended.totals[s]).toBe(game.live!.info.totals[s] + ended.penalty[s])
    }
    expect(await store.loadCurrent()).toBeUndefined()
    const kept = await store.kept()
    expect(kept.map((k) => k.status)).toEqual(['finished'])
    expect(game.resumable).toBeNull()
  })
})

describe('criterion 53: a session of another engine version', () => {
  async function storeWith(mutate: (snap: { engine_version: string; current: { actions: number[] } }) => void) {
    const store = idbStore(`test-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.start('rules')
    await settle(game)
    const pick = new Picker(1n)
    for (let k = 0; k < 4 && !game.live!.isOver; k++) {
      const legal = game.live!.legal
      await game.act([legal[pick.index(legal.length)]])
      await settle(game)
    }
    const cur = (await store.loadCurrent())!
    const snap = JSON.parse(cur.snapshot)
    mutate(snap)
    await store.saveCurrent({ ...cur, engineVersion: snap.engine_version, snapshot: JSON.stringify(snap) })
    setActivePinia(createPinia())
    const fresh = await ready()
    return { store, game: fresh.game }
  }

  it('resumes when its record still replays (D135)', async () => {
    const { game } = await storeWith((s) => {
      s.engine_version = '0.0.1-made-up'
    })
    expect(await game.resume()).toBe(true)
    expect(game.notice).toBeNull()
  })

  it('otherwise it is closed with a one-line notice and kept; the app does not fail', async () => {
    const { game, store } = await storeWith((s) => {
      s.engine_version = '0.0.1-made-up'
      const a = s.current.actions
      a[a.length - 1] = a[a.length - 1] ^ 1
    })
    expect(await game.resume()).toBe(false)
    expect(game.notice).toBe('strip.otherEngine')
    expect(game.resumable).toBeNull()
    expect(await store.loadCurrent()).toBeUndefined()
    expect((await store.kept()).map((k) => k.status)).toEqual(['closed'])
  })
})

describe('criterion 54: no storage', () => {
  it('the app plays without saving and says so', async () => {
    const broken: SessionStore = {
      probe: () => Promise.reject(new Error('quota')),
      saveCurrent: () => Promise.reject(new Error('quota')),
      loadCurrent: () => Promise.reject(new Error('quota')),
      clearCurrent: () => Promise.reject(new Error('quota')),
      keep: () => Promise.reject(new Error('quota')),
      kept: () => Promise.reject(new Error('quota')),
    }
    setSessionStore(broken)
    const { game } = await ready()
    expect(game.storage).toBe('off')
    await game.start('rules')
    await settle(game)
    expect(game.live).not.toBeNull()
    expect(game.storage).toBe('off')
  })
})

describe('criterion 44: the pause at the end of a trick', () => {
  it('ends by itself after the speed\'s pause, or waits for a tap at "počasi"', async () => {
    for (const speed of ['normalno', 'pocasi'] as const) {
      setActivePinia(createPinia())
      useSettings().speed.value = speed
      const timers: (() => void)[] = []
      setSleep((ms) => (ms === 900 ? new Promise<void>((r) => timers.push(r)) : Promise.resolve()))
      const { game } = await ready()
      await game.start('rules')
      const pick = new Picker(2n)
      // Play until the first trick is complete.
      for (let i = 0; i < 400 && !game.pause && !game.live!.isOver; i++) {
        if (game.canAct) {
          const legal = game.live!.legal
          await game.act([legal[pick.index(legal.length)]])
        }
        await new Promise((r) => setTimeout(r, 0))
      }
      expect(game.pause, speed).not.toBeNull()
      expect(game.pause!.tap).toBe(speed === 'pocasi')
      if (speed === 'normalno') {
        timers.forEach((r) => r())
        await new Promise((r) => setTimeout(r, 0))
        expect(game.pause).toBeNull()
      } else {
        expect(timers).toHaveLength(0)
        game.clearPause()
        expect(game.pause).toBeNull()
      }
      game.stop()
    }
  })
})

describe('the bot driver against a stop in flight (review of stage e)', () => {
  it("a reply that arrives after stop() is still taken in; resume goes on from the worker's state", async () => {
    const { game, worker } = await ready()
    // Hold the replies of botStep until released.
    const held: (() => void)[] = []
    const post = worker.postMessage.bind(worker)
    worker.postMessage = (req) => {
      if (req.kind === 'botStep') held.push(() => post(req))
      else post(req)
    }
    await game.start('rules')
    // Act for the user until a bot's step is on its way.
    for (let i = 0; i < 200 && held.length === 0; i++) {
      if (game.canAct) await game.act([game.live!.legal[0]])
      await new Promise((r) => setTimeout(r, 0))
    }
    expect(held).toHaveLength(1)
    const before = game.live!.snapshot
    game.stop()
    worker.postMessage = post
    held.shift()!()
    // Wait for the reply only: no driver runs after stop().
    for (let i = 0; i < 100 && game.busy; i++) await new Promise((r) => setTimeout(r, 0))
    // The step the worker applied reached the page and the storage.
    expect(game.live!.snapshot).not.toBe(before)
    await game.resume()
    await settle(game)
    expect(game.live!.isOver || game.live!.toAct === 0).toBe(true)
  })

  it("a failing bot step leaves the page on the worker's state, with no unhandled error", async () => {
    const { game, worker } = await ready()
    await game.start('rules')
    await settle(game)
    // Make the page think a bot is to act while the user is.
    if (game.live!.isOver) return
    game.live = { ...game.live!, toAct: 2 }
    await game.drive()
    expect(game.live!.toAct).toBe(0)
    expect(worker.sent.some((r) => r.kind === 'state')).toBe(true)
  })
})
