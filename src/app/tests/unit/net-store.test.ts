// Spec 022 in the game store and the setup sheet, with the real engine
// in-process and a fake IndexedDB: criteria 11 to 13 (store part), 17, 18,
// 20, 26 and 32 (the move times).
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { useTableStore } from '../../src/stores/table'
import { idbStore, type SessionStore } from '../../src/lib/storage'
import PlayView from '../../src/views/PlayView.vue'
import { strengthLine } from '../../src/game/strength'
import { t } from '../../src/i18n'
import { disposeWorkers, inProcessClient, modelFile, Picker, type InProcessWorker } from './engine-helper'

let db = 0

afterEach(async () => {
  // Bot loops of the test may still be in flight; stop them, then free.
  useGameStore().stop()
  await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
})

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`net-${++db}`))
  setSleep(async () => {})
  document.body.innerHTML = ''
})

async function ready(tune: (w: InProcessWorker) => void = () => {}) {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  tune(worker)
  game.connect(client)
  await game.hello()
  await game.init()
  return { game, worker }
}

async function settle(game: ReturnType<typeof useGameStore>) {
  for (let i = 0; i < 2000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
    if (game.pause) game.clearPause()
    await new Promise((r) => setTimeout(r, 0))
  }
}

/** A few user actions of a net session, then a fresh page on the same storage. */
async function storedNetSession(store: SessionStore) {
  setSessionStore(store)
  const { game } = await ready()
  await game.loadModel()
  await game.start('net')
  await settle(game)
  const pick = new Picker(22n)
  for (let k = 0; k < 4 && !game.live!.isOver; k++) {
    const legal = game.live!.legal
    await game.act([legal[pick.index(legal.length)]])
    await settle(game)
  }
  const cur = (await store.loadCurrent())!
  setActivePinia(createPinia())
  return { before: game.live!, cur }
}

describe('spec 022, criterion 17: the worker loads the model once', () => {
  it('loadModel ends ready with the name; the page holds no bytes', async () => {
    const { game, worker } = await ready()
    expect(game.model.state).toBe('loading')
    await game.loadModel()
    expect(game.model).toEqual({ state: 'ready', name: 'tarok-c1' })
    expect(worker.host.modelInfo()).toEqual({ name: 'tarok-c1', sha256: modelFile().sha256 })
    // Only the request crosses to the worker; the reply is the name and hash.
    expect(worker.sent.filter((r) => r.kind === 'loadModel')).toHaveLength(1)
    expect(JSON.stringify(game.$state)).not.toContain('safetensors')
  })

  it('a failed load is reported as failed; nothing else stops', async () => {
    const { game } = await ready((w) => (w.modelFails = true))
    await game.loadModel()
    expect(game.model.state).toBe('failed')
    await game.start('rules')
    await settle(game)
    expect(game.live!.info.level).toBe('rules')
  })
})

describe('spec 022, criteria 11 and 32: a net session in the store', () => {
  it('plays at the level net, stores version 2 with the model, and times the bot steps', async () => {
    const store = idbStore(`net-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.loadModel()
    await game.start('net')
    await settle(game)
    expect(game.live!.info.level).toBe('net')
    expect(game.live!.info.model).toEqual({ name: 'tarok-c1', sha256: modelFile().sha256 })
    const snap = JSON.parse((await store.loadCurrent())!.snapshot)
    expect(snap.snapshot_version).toBe(2)
    expect(snap.model).toEqual({ name: 'tarok-c1', sha256: modelFile().sha256 })
    // The bots before the user's first turn were timed.
    const bots = snap.current.actions.length
    expect(game.moveTimes.length).toBe(bots)
  })

  it('a session at another level keeps version 1 and is not timed', async () => {
    const store = idbStore(`net-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.loadModel()
    await game.start('rules')
    await settle(game)
    const snap = JSON.parse((await store.loadCurrent())!.snapshot)
    expect(snap.snapshot_version).toBe(1)
    expect(snap.model).toBeUndefined()
    expect(game.moveTimes).toEqual([])
  })
})

describe('spec 022, criteria 12 and 13: "Nadaljuj" at the level net', () => {
  it('waits for the model, then resumes to the same table', async () => {
    const store = idbStore(`net-${++db}`)
    const { before } = await storedNetSession(store)
    const { game } = await ready()
    const resumed = game.resume()
    await flushPromises()
    expect(game.waitingModel).toBe(true)
    expect(game.live).toBeNull()
    await game.loadModel()
    expect(await resumed).toBe(true)
    expect(game.waitingModel).toBe(false)
    expect(game.live!.view).toEqual(before.view)
  })

  it('a failed load keeps the session open with one line', async () => {
    const store = idbStore(`net-${++db}`)
    const { cur } = await storedNetSession(store)
    const { game } = await ready((w) => (w.modelFails = true))
    await game.loadModel()
    expect(await game.resume()).toBe(false)
    expect(game.notice).toBe('model.unavailable')
    expect(t('model.unavailable').split('. ').length).toBeLessThanOrEqual(2)
    expect(await store.loadCurrent()).toEqual(cur)
    expect(await store.kept()).toEqual([])
    expect(game.resumable).not.toBeNull()
  })

  it('another model closes the session with one line and keeps it', async () => {
    const store = idbStore(`net-${++db}`)
    await storedNetSession(store)
    const { game } = await ready((w) => (w.modelSha = '0'.repeat(64)))
    await game.loadModel()
    expect(await game.resume()).toBe(false)
    expect(game.notice).toBe('strip.otherModel')
    expect(await store.loadCurrent()).toBeUndefined()
    expect((await store.kept()).map((k) => k.status)).toEqual(['closed'])
  })
})

describe('review of spec 022: the wait, the retry and the move times', () => {
  it('leaving the page cancels a "Nadaljuj" that waits for the model', async () => {
    const store = idbStore(`net-${++db}`)
    const { cur } = await storedNetSession(store)
    const { game, worker } = await ready()
    const resumed = game.resume()
    await flushPromises()
    expect(game.waitingModel).toBe(true)
    game.stop()
    expect(game.waitingModel).toBe(false)
    await game.loadModel()
    expect(await resumed).toBe(false)
    expect(game.live).toBeNull()
    expect(worker.sent.filter((r) => r.kind === 'restore')).toHaveLength(0)
    expect(await store.loadCurrent()).toEqual(cur)
  })

  it('a second "Nadaljuj" while the first waits takes over; one restore', async () => {
    const store = idbStore(`net-${++db}`)
    await storedNetSession(store)
    const { game, worker } = await ready()
    const until = async (ok: () => boolean) => {
      for (let i = 0; i < 200 && !ok(); i++) await new Promise((r) => setTimeout(r, 5))
    }
    const first = game.resume()
    await until(() => game.waitingModel)
    const second = game.resume()
    // The second call reads the storage, then takes over the wait.
    await new Promise((r) => setTimeout(r, 100))
    expect(game.waitingModel).toBe(true)
    await game.loadModel()
    expect(await first).toBe(false)
    expect(await second).toBe(true)
    expect(worker.sent.filter((r) => r.kind === 'restore')).toHaveLength(1)
    expect(game.live).not.toBeNull()
  })

  it('"Nadaljuj" after a failed load tries the load once more', async () => {
    const store = idbStore(`net-${++db}`)
    await storedNetSession(store)
    const { game, worker } = await ready((w) => (w.modelFails = true))
    await game.loadModel()
    expect(game.model.state).toBe('failed')
    worker.modelFails = false
    expect(await game.resume()).toBe(true)
    expect(game.model.state).toBe('ready')
  })

  it('the move times are those of the session: a new session starts with none', async () => {
    const store = idbStore(`net-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.loadModel()
    await game.start('net')
    await settle(game)
    game.moveTimes.push(1, 2, 3)
    await game.start('net')
    await settle(game)
    expect(game.moveTimes).not.toContain(1)
  })
})

describe('spec 022, criterion 26: a stored session of spec 019 resumes after the update', () => {
  it('version 1 at Pravila, with the model loaded or not', async () => {
    for (const load of [true, false]) {
      const store = idbStore(`net-${++db}`)
      setSessionStore(store)
      const first = await ready()
      await first.game.start('rules')
      await settle(first.game)
      const before = first.game.live!
      expect(JSON.parse((await store.loadCurrent())!.snapshot).snapshot_version).toBe(1)
      setActivePinia(createPinia())
      const { game } = await ready()
      if (load) await game.loadModel()
      expect(await game.resume()).toBe(true)
      expect(game.live!.view).toEqual(before.view)
    }
  })
})

describe('spec 022, criteria 18 and 20: the setup sheet', () => {
  function mountPlay() {
    return mount(PlayView, { attachTo: document.body })
  }

  it('lists the three levels; the agent waits for the model and Pravila is preselected', async () => {
    const { game } = await ready()
    const w = mountPlay()
    await flushPromises()
    expect(w.findAll('[data-test^=level-]').filter((x) => x.element.tagName === 'BUTTON').map((x) => x.attributes('data-test'))).toEqual([
      'level-random',
      'level-rules',
      'level-net',
    ])
    const net = w.find('[data-test=level-net]')
    expect(net.attributes('disabled')).toBeDefined()
    expect(w.find('[data-test=level-net-state]').text()).toBe('nalaganje modela')
    expect(w.find('[data-test=level-rules]').attributes('aria-pressed')).toBe('true')
    // "Začni" does not wait for the model (D64).
    expect(w.find('[data-test=start]').attributes('disabled')).toBeUndefined()
    await net.trigger('click')
    expect(useTableStore().level).toBe('rules')

    await game.loadModel()
    await flushPromises()
    expect(net.attributes('disabled')).toBeUndefined()
    expect(w.find('[data-test=level-net-line]').text()).toBe(strengthLine())
    expect(net.attributes('aria-pressed')).toBe('true')
    expect(net.text()).toContain('Agent')
  })

  it('a level the user picked before the load is kept', async () => {
    const { game } = await ready()
    const w = mountPlay()
    await flushPromises()
    await w.find('[data-test=level-random]').trigger('click')
    await game.loadModel()
    await flushPromises()
    expect(w.find('[data-test=level-random]').attributes('aria-pressed')).toBe('true')
    expect(w.find('[data-test=level-net]').attributes('aria-pressed')).toBe('false')
  })

  it('a failed load says the model is not available; the other levels work', async () => {
    const { game } = await ready((w) => (w.modelFails = true))
    const w = mountPlay()
    await game.loadModel()
    await flushPromises()
    expect(w.find('[data-test=level-net-state]').text()).toBe('model ni na voljo')
    expect(w.find('[data-test=level-net]').attributes('disabled')).toBeDefined()
    expect(w.find('[data-test=level-rules]').attributes('aria-pressed')).toBe('true')
  })

  it('"Nadaljuj" on a net session shows "nalaganje modela" instead of the sheet while it waits', async () => {
    const store = idbStore(`net-${++db}`)
    await storedNetSession(store)
    const { game } = await ready()
    const resumed = game.resume()
    const w = mountPlay()
    await flushPromises()
    expect(w.find('[data-test=model-wait]').text()).toBe('nalaganje modela')
    expect(w.find('[data-test=setup]').exists()).toBe(false)
    await game.loadModel()
    expect(await resumed).toBe(true)
    await flushPromises()
    expect(w.find('[data-test=model-wait]').exists()).toBe(false)
  })
})
