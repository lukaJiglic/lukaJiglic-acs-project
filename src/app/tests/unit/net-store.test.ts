// Spec 022 in the game store and the setup sheet, with the real engine
// in-process and a fake IndexedDB: criteria 11 to 13 (store part), 17, 18,
// 20, 26 and 32 (the move times).
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { useTableStore } from '../../src/stores/table'
import { idbStore, type SessionStore } from '../../src/lib/storage'
import PlayView from '../../src/views/PlayView.vue'
import { shownTemperature, stepLine, stepOf, STEPS } from '../../src/game/strength'
import { DEFAULT_TEMPERATURE } from '../../src/engine/protocol'
import { SHIPPED_SIGNALS } from '../../src/model/shipped'
import { useSettings } from '../../src/lib/settings'
import { sl } from '../../src/i18n/sl'
import { t } from '../../src/i18n'
import { disposeWorkers, inProcessClient, modelFile, Picker, type InProcessWorker } from './engine-helper'

let db = 0

afterEach(async () => {
  // Bot loops of the test may still be in flight; stop them, then free.
  const game = useGameStore()
  game.leaveTable()
  // A step under way still ends with a save; it belongs to this test's storage.
  for (let i = 0; i < 2000 && (i < 5 || game.busy); i++) await new Promise((r) => setTimeout(r, 0))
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
async function storedNetSession(store: SessionStore, temperature?: number) {
  setSessionStore(store)
  const { game } = await ready()
  await game.loadModel()
  await game.start('net', temperature)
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
    expect(game.model).toEqual({ state: 'ready', name: 'tarok-c6', rules: { trained: expect.any(Object), measured: expect.any(Object) } })
    expect(worker.host.modelInfo()).toEqual({ name: 'tarok-c6', sha256: modelFile().sha256, rules: game.model.rules, signals: SHIPPED_SIGNALS })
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
  it('plays at the level net, stores version 5 with the model, T and the rules, and times the bot steps', async () => {
    const store = idbStore(`net-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.loadModel()
    await game.start('net')
    await settle(game)
    expect(game.live!.info.level).toBe('net')
    expect(game.live!.info.model).toEqual({ name: 'tarok-c6', sha256: modelFile().sha256 })
    const snap = JSON.parse((await store.loadCurrent())!.snapshot)
    // The formats without rules hold the Default of before S41 (spec 041).
    expect(snap.snapshot_version).toBe(5)
    expect(snap.rules).toContain('S41=b')
    expect(snap.model).toEqual({ name: 'tarok-c6', sha256: modelFile().sha256 })
    // Spec 032, criterion 29: without a step the strongest, T = 0 (D219).
    expect(snap.temperature).toBe(0)
    expect(game.live!.info.temperature).toBe(0)
    // The bots before the user's first turn were timed.
    const bots = snap.current.actions.length
    expect(game.moveTimes.length).toBe(bots)
  })

  it('a session at another level stores version 4 and is not timed', async () => {
    const store = idbStore(`net-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.loadModel()
    await game.start('rules')
    await settle(game)
    const snap = JSON.parse((await store.loadCurrent())!.snapshot)
    expect(snap.snapshot_version).toBe(4)
    expect(snap.model).toBeUndefined()
    expect(snap.temperature).toBeUndefined()
    expect(game.live!.info.temperature).toBeNull()
    expect(game.moveTimes).toEqual([])
  })
})

describe('spec 032, criteria 29 and 30: the temperature of the level net', () => {
  it('the chosen T goes to the worker, the session and its snapshot', async () => {
    const store = idbStore(`net-${++db}`)
    setSessionStore(store)
    const { game, worker } = await ready()
    await game.loadModel()
    await game.start('net', 150)
    await settle(game)
    const sent = worker.sent.filter((r) => r.kind === 'start')
    expect(sent).toHaveLength(1)
    expect(sent[0]).toMatchObject({ kind: 'start', level: 'net', temperature: 150 })
    expect(game.live!.info.temperature).toBe(150)
    expect(JSON.parse((await store.loadCurrent())!.snapshot).temperature).toBe(150)
  })

  it('"Nadaljuj" takes T from the snapshot, not from a new choice (reading 6)', async () => {
    const store = idbStore(`net-${++db}`)
    const { before } = await storedNetSession(store, 150)
    // The step chosen on the sheet since then does not change the stored session.
    useSettings().netTemperature.value = 300
    const { game } = await ready()
    await game.loadModel()
    expect(await game.resume()).toBe(true)
    expect(game.live!.info.temperature).toBe(150)
    expect(game.live!.view).toEqual(before.view)
  })

  it('a T above 10 is refused', async () => {
    const { game } = await ready()
    await game.loadModel()
    await expect(game.start('net', 1001)).rejects.toThrow()
  })

  it('the host refuses a T that is not a whole number of hundredths from 0 to 1000 (review of part 1b)', async () => {
    const { game } = await ready()
    await game.loadModel()
    // A JS number would be cut to a u16 on the way into WASM: 1.5 to 1, 65536 to 0.
    for (const bad of [1.5, 65536, -1, Number.NaN]) await expect(game.start('net', bad)).rejects.toThrow(/temperature/)
    await game.start('net', 1000)
    expect(game.live!.info.temperature).toBe(1000)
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

  it('spec 054: a session of the agent with its belief network stays open while that network is missing', async () => {
    const store = idbStore(`net-${++db}`)
    setSessionStore(store)
    const { cur } = await storedNetSession(store)
    const both = `${modelFile().sha256}+${'0'.repeat(64)}`
    const snapshot = JSON.stringify({ ...JSON.parse(cur.snapshot), model: { name: 'tarok-c6', sha256: both } })
    await store.saveCurrent({ ...cur, snapshot })
    const { game } = await ready()
    await game.loadModel()
    expect(await game.resume()).toBe(false)
    expect(game.notice).toBe('model.unavailable')
    expect((await store.loadCurrent())!.snapshot).toBe(snapshot)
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
      // The rules of that time: the side's pagat ultimo (spec 041, criterion 5).
      await first.game.start('rules', undefined, 'S41=a')
      await settle(first.game)
      const before = first.game.live!
      expect(JSON.parse((await store.loadCurrent())!.snapshot).snapshot_version).toBe(1)
      setActivePinia(createPinia())
      const { game } = await ready()
      if (load) await game.loadModel()
      expect(await game.resume()).toBe(true)
      expect(game.live!.view).toEqual(before.view)
      expect(game.live!.info.rules?.values.S41).toBe('a')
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
    // The steps stand there, so that nothing moves when the model comes.
    const steps = () => w.findAll('[data-test=net-steps] button').map((b) => b.attributes('disabled') === undefined)
    expect(steps()).toEqual([false, false, false])
    expect(w.find('[data-test=level-rules]').attributes('aria-pressed')).toBe('true')
    // "Začni" does not wait for the model (D64).
    expect(w.find('[data-test=start]').attributes('disabled')).toBeUndefined()
    await net.trigger('click')
    expect(useTableStore().level).toBe('rules')

    await game.loadModel()
    await flushPromises()
    expect(net.attributes('disabled')).toBeUndefined()
    expect(steps()).toEqual([true, true, true])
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
    // The opened page asks too (criterion 49), and the later "Nadaljuj" goes on.
    await resumed
    await flushPromises()
    await vi.waitFor(() => expect(game.live?.info.level).toBe('net'))
    await flushPromises()
    expect(w.find('[data-test=model-wait]').exists()).toBe(false)
  })
})

describe('spec 032, criteria 28 and 29: the temperature steps', () => {
  function mountPlay() {
    return mount(PlayView, { attachTo: document.body })
  }

  async function sheet() {
    const { game, worker } = await ready()
    const w = mountPlay()
    await game.loadModel()
    await flushPromises()
    return { game, worker, w }
  }

  it('three steps, strongest first, shown as 0, 0,5 and 1; each name key is in sl.ts (D222, D223)', () => {
    expect(STEPS.map((s) => s.temperature_hundredths)).toEqual([0, 150, 300])
    expect(STEPS.map((s) => shownTemperature(s))).toEqual(['0', '0,5', '1'])
    for (const s of STEPS) expect(s.name in sl).toBe(true)
    expect(STEPS.map((s) => sl[s.name as keyof typeof sl])).toEqual(['Težko', 'Srednje', 'Lažje'])
  })

  it('the default step is the strongest, T = 0 (D219); an unknown stored T falls back to it', () => {
    expect(DEFAULT_TEMPERATURE).toBe(0)
    expect(stepOf(DEFAULT_TEMPERATURE)).toBe(STEPS[0])
    expect(stepOf(150)).toBe(STEPS[1])
    expect(stepOf(100)).toBe(STEPS[0])
    expect(stepOf(Number.NaN)).toBe(STEPS[0])
  })

  it('the sheet lists the steps under Agent, each with its shown T and its own line; Težko is preselected', async () => {
    const { w } = await sheet()
    const buttons = w.findAll('[data-test^=step-]').filter((x) => x.element.tagName === 'BUTTON')
    expect(buttons.map((b) => b.attributes('data-test'))).toEqual(['step-0', 'step-150', 'step-300'])
    STEPS.forEach((s, i) => {
      const b = buttons[i]
      expect(b.find('[data-test=step-name]').text()).toBe(sl[s.name as keyof typeof sl])
      expect(b.find('[data-test=step-shown]').text()).toBe(`T = ${shownTemperature(s)}`)
      expect(b.find('[data-test=step-line]').text()).toBe(stepLine(s))
    })
    expect(buttons.map((b) => b.attributes('aria-pressed'))).toEqual(['true', 'false', 'false'])
    // The steps follow the Agent button in the list of levels.
    const order = [...w.find('.levels').element.children].map((e) => e.getAttribute('data-test'))
    expect(order.indexOf('net-steps')).toBe(order.indexOf('level-net') + 1)
  })

  it('a step picked is kept in local storage and picks the level Agent', async () => {
    const first = await sheet()
    await first.w.find('[data-test=level-rules]').trigger('click')
    await first.w.find('[data-test=step-300]').trigger('click')
    expect(useTableStore().level).toBe('net')
    expect(JSON.parse(localStorage.getItem('tarok.settings') ?? '{}').netTemperature).toBe(300)
    first.w.unmount()
    setActivePinia(createPinia())
    const { w } = await sheet()
    const pressed = w.findAll('[data-test^=step-]').filter((x) => x.element.tagName === 'BUTTON').map((b) => b.attributes('aria-pressed'))
    expect(pressed).toEqual(['false', 'false', 'true'])
  })

  it('"Začni" sends the chosen step to the worker', async () => {
    const { game, worker, w } = await sheet()
    await w.find('[data-test=step-150]').trigger('click')
    await w.find('[data-test=start]').trigger('click')
    await flushPromises()
    await settle(game)
    const sent = worker.sent.filter((r) => r.kind === 'start')
    expect(sent).toHaveLength(1)
    expect(sent[0]).toMatchObject({ kind: 'start', level: 'net', temperature: 150 })
    expect(game.live!.info.temperature).toBe(150)
  })

  it('a step is not shown as chosen while another level is', async () => {
    const { w } = await sheet()
    await w.find('[data-test=level-rules]').trigger('click')
    const pressed = w.findAll('[data-test^=step-]').filter((x) => x.element.tagName === 'BUTTON').map((b) => b.attributes('aria-pressed'))
    expect(pressed).toEqual(['false', 'false', 'false'])
  })
})

// The page can be left while the store waits for the engine or the storage.
// The bots must not start then: nobody is at the table. And they must never
// stay silent while the user sits there.
describe('leaving the table and coming back while a step is under way', () => {
  type Game = ReturnType<typeof useGameStore>
  const botSteps = (w: InProcessWorker) => w.sent.filter((r) => r.kind === 'botStep').length
  const quiet = async (n = 50) => {
    for (let i = 0; i < n; i++) await new Promise((r) => setTimeout(r, 0))
  }
  /** It is the user's turn or the deal is over, at the latest after a while. */
  async function goesOn(game: Game) {
    const done = () => !game.busy && !game.pause && !!game.live && (game.live.isOver || game.live.toAct === 0)
    for (let i = 0; i < 400 && !done(); i++) {
      if (game.pause) game.clearPause()
      await new Promise((r) => setTimeout(r, 0))
    }
    return done()
  }

  it('a move, then away at once: no bot answers; back again, they do', async () => {
    const { game, worker } = await ready()
    await game.start('rules')
    await settle(game)
    for (let i = 0; i < 40 && !game.live!.isOver; i++) {
      worker.sent.length = 0
      const acted = game.act([game.live!.legal[0]])
      game.leaveTable()
      await acted
      await quiet()
      expect(botSteps(worker)).toBe(0)
      const bots = game.live!.toAct !== 0
      game.sit()
      await game.resume()
      expect(await goesOn(game)).toBe(true)
      if (bots) {
        expect(botSteps(worker)).toBeGreaterThan(0)
        return
      }
    }
    throw new Error('the user always stayed to act')
  }, 20_000)

  it('"Začni", then Home before the table is there: no bot plays', async () => {
    const { game, worker } = await ready()
    let botsFirst = 0
    for (let i = 0; i < 12; i++) {
      worker.sent.length = 0
      game.resumable = null // the setup sheet, not the session before
      const w = mount(PlayView)
      await flushPromises()
      await w.find('[data-test=start]').trigger('click')
      expect(game.live).toBe(null)
      w.unmount()
      await quiet()
      if (game.live!.toAct !== 0) botsFirst++
      expect(botSteps(worker)).toBe(0)
      game.close()
    }
    expect(botsFirst).toBeGreaterThan(0)
  }, 20_000)

  it('"Začni", Home and back before the table is there: the bots play', async () => {
    const { game } = await ready()
    for (let i = 0; i < 12; i++) {
      game.resumable = null // the setup sheet, not the session before
      const w = mount(PlayView)
      await flushPromises()
      await w.find('[data-test=start]').trigger('click')
      expect(game.live).toBe(null)
      w.unmount()
      const back = mount(PlayView)
      expect(await goesOn(game)).toBe(true)
      back.unmount()
      game.close()
    }
  }, 20_000)

  it('"Končaj sejo" while a move is under way: no bot step follows', async () => {
    const { game, worker } = await ready()
    for (let i = 0; i < 5; i++) {
      await game.start('rules')
      await settle(game)
      const acted = game.act([game.live!.legal[0]])
      const ended = game.endSession()
      worker.sent.length = 0
      await Promise.all([acted, ended])
      await quiet()
      expect(botSteps(worker)).toBe(0)
      game.close()
    }
  }, 20_000)

  it('back from Settings, a move before the engine has answered: the bots go on', async () => {
    const { game } = await ready()
    await game.start('rules')
    await settle(game)
    let w: ReturnType<typeof mount> | null = null
    for (let i = 0; i < 12 && !game.live!.isOver; i++) {
      w?.unmount()
      w = mount(PlayView)
      await game.act([game.live!.legal[0]])
      expect(await goesOn(game)).toBe(true)
    }
    w?.unmount()
  }, 20_000)

  it('a first bid while "Začni" still saves: the bots go on', async () => {
    const store = idbStore(`net-slow-${db}`)
    const slow = Object.create(store) as SessionStore
    slow.saveCurrent = async (r) => {
      await new Promise((f) => setTimeout(f, 30))
      await store.saveCurrent(r)
    }
    setSessionStore(slow)
    const { game, worker } = await ready()
    const post = worker.postMessage.bind(worker)
    worker.postMessage = (req) => void (req.kind === 'apply' ? setTimeout(() => post(req), 80) : post(req))
    let first = 0
    // The deals are random and the user bids first in about every fourth: eight deals
    // held none in one run of ten. So it deals until there are two such deals.
    for (let i = 0; i < 60 && first < 2; i++) {
      const started = game.start('rules')
      while (!game.live) await new Promise((r) => setTimeout(r, 0))
      if (game.live.toAct === 0) {
        first++
        await game.act([game.live.legal[0]])
      }
      await started
      expect(await goesOn(game)).toBe(true)
      game.close()
    }
    expect(first).toBeGreaterThan(0)
  }, 40_000)
})
