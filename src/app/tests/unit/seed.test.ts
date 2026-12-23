// Spec 030, criterion 4: `#/igra?seme=N` starts a session with seed N, so the
// demo repeats (D83). Written from the criterion.
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { idbStore } from '../../src/lib/storage'
import { resolveRoute, route, seed, seedIn } from '../../src/lib/router'
import PlayView from '../../src/views/PlayView.vue'
import { disposeWorkers, inProcessClient, type InProcessWorker } from './engine-helper'

let db = 0

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`seed-${++db}`))
  setSleep(async () => {})
  document.body.innerHTML = ''
})

afterEach(async () => {
  const game = useGameStore()
  game.leaveTable()
  for (let i = 0; i < 2000 && (i < 5 || game.busy); i++) await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
  at('')
})

/** As if the address were typed in. */
function at(hash: string): void {
  window.location.hash = hash
  window.dispatchEvent(new Event('hashchange'))
}

async function ready() {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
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

const starts = (worker: InProcessWorker) => worker.sent.filter((r) => r.kind === 'start')

/** The hand and all that was said up to the user's first turn, at the seeded address. */
async function deal(n: string, level: 'rules' | 'net') {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`seed-${++db}`))
  const { game } = await ready()
  if (level === 'net') await game.loadModel()
  await game.start(level, 0, undefined, undefined, n)
  await settle(game)
  const seen = JSON.stringify({ hand: game.live!.view.hand, events: game.live!.view.events, dealer: game.live!.view.dealer })
  game.leaveTable()
  return seen
}

describe('criterion 4: the router', () => {
  it('learns this one parameter', () => {
    expect(resolveRoute('#/igra?seme=1234')).toBe('play')
    expect(seedIn('#/igra?seme=1234')).toBe('1234')
    expect(seedIn('#/igra?seme=0')).toBe('0')
  })

  it.each(['#/igra', '#/igra?seme=', '#/igra?seme=abc', '#/igra?seme=-1', '#/igra?seme=1.5', '#/igra?seme=12345678901234567890', '#/igra?x=1'])(
    'a bad or missing value is ignored: %s',
    (hash) => {
      expect(resolveRoute(hash)).toBe('play')
      expect(seedIn(hash)).toBeNull()
    },
  )

  // The demo's coached part repeats too (criterion 5: the address of each part).
  it('"Vodena igra" reads it as well', () => {
    expect(seedIn('#/vodena-igra?seme=3')).toBe('3')
    expect(resolveRoute('#/vodena-igra?seme=3')).toBe('coached')
    expect(resolveRoute('#/vodena-igra?seme=abc')).toBe('coached')
  })

  it('no other page reads it', () => {
    expect(resolveRoute('#/nastavitve?seme=3')).toBe('home')
  })

  it('follows the address', () => {
    at('#/igra?seme=77')
    expect(route.value).toBe('play')
    expect(seed.value).toBe('77')
    at('#/igra')
    expect(seed.value).toBeNull()
  })
})

describe('criterion 4: two starts with one seed', () => {
  it.each(['rules', 'net'] as const)('give the same hand and the same bids at %s', async (level) => {
    const first = await deal('830', level)
    expect(await deal('830', level)).toBe(first)
    expect(await deal('831', level)).not.toBe(first)
  }, 60_000)
})

describe('criterion 4: at the table', () => {
  it('the address opens the setup sheet, names the seed, and "Začni" deals it', async () => {
    at('#/igra?seme=1234')
    const { game, worker } = await ready()
    const w = mount(PlayView, { attachTo: document.body })
    await flushPromises()
    expect(w.get('[data-test=seed-line]').text()).toBe('Seme: 1234')
    await w.get('[data-test=start]').trigger('click')
    await flushPromises()
    await settle(game)
    expect(starts(worker).map((r) => (r as { seed: string }).seed)).toEqual(['1234'])
    expect(w.find('[data-test=table]').exists()).toBe(true)
    // A reload now resumes the session and does not ask for a new one.
    expect(window.location.hash).toBe('#/igra')
    expect(seed.value).toBeNull()
    w.unmount()
  })

  it('a session that was under way does not come back over the seeded sheet; it is kept', async () => {
    const store = idbStore(`seed-${++db}`)
    setSessionStore(store)
    const before = await ready()
    await before.game.start('rules')
    await settle(before.game)
    before.game.leaveTable()
    setActivePinia(createPinia())
    at('#/igra?seme=5')
    const { game, worker } = await ready()
    const w = mount(PlayView, { attachTo: document.body })
    await flushPromises()
    expect(w.find('[data-test=table]').exists()).toBe(false)
    expect(worker.sent.some((r) => r.kind === 'restore')).toBe(false)
    await w.get('[data-test=start]').trigger('click')
    await flushPromises()
    await settle(game)
    expect((await store.kept()).map((s) => s.status)).toEqual(['closed'])
    w.unmount()
  })

  it('a seeded "Vodena igra" deals the seed, coached, and keeps its address', async () => {
    at('#/vodena-igra?seme=4321')
    const { game, worker } = await ready()
    await game.loadModel()
    const w = mount(PlayView, { props: { coached: true }, attachTo: document.body })
    await flushPromises()
    expect(w.get('[data-test=seed-line]').text()).toBe('Seme: 4321')
    await w.get('[data-test=start]').trigger('click')
    await flushPromises()
    await settle(game)
    const sent = starts(worker)[0] as { seed: string; coach?: string }
    expect([sent.seed, !!sent.coach]).toEqual(['4321', true])
    expect(window.location.hash).toBe('#/vodena-igra')
    expect(w.find('[data-test=table]').exists()).toBe(true)
    w.unmount()
  })

  it('without a seed nothing changes', async () => {
    at('#/igra')
    const { game, worker } = await ready()
    const w = mount(PlayView, { attachTo: document.body })
    await flushPromises()
    expect(w.find('[data-test=seed-line]').exists()).toBe(false)
    await w.get('[data-test=start]').trigger('click')
    await flushPromises()
    await settle(game)
    expect((starts(worker)[0] as { seed: string }).seed).toMatch(/^\d+$/)
    w.unmount()
  })
})

describe('the seeded address beside a session', () => {
  // The demo is rehearsed and then shown with the same address.
  it('two sessions of one seed are both kept, and a reload keeps the id', async () => {
    const store = idbStore(`seed-${++db}`)
    setSessionStore(store)
    const { game } = await ready()
    await game.start('rules', 0, undefined, undefined, '830')
    await settle(game)
    const first = (await store.loadCurrent())!.id
    await game.start('rules', 0, undefined, undefined, '830')
    await settle(game)
    const second = (await store.loadCurrent())!.id
    expect(second).not.toBe(first)

    game.leaveTable()
    setActivePinia(createPinia())
    const after = await ready()
    after.game.sit()
    await after.game.resume()
    await settle(after.game)
    await after.game.endSession()
    expect((await store.kept()).map((s) => [s.id, s.status])).toEqual([
      [first, 'closed'],
      [second, 'finished'],
    ])
  })

  it('a seed typed in and taken back leaves the session going', async () => {
    const { game } = await ready()
    // A seed with which a bot opens: the table waits for it.
    setSleep(() => new Promise(() => {}))
    let n = 0
    do {
      await game.start('rules', 0, undefined, undefined, String(++n))
    } while (game.live!.toAct === 0 && n < 20)
    expect(game.live!.toAct).not.toBe(0)

    at('#/igra')
    const w = mount(PlayView, { attachTo: document.body })
    await flushPromises()
    at('#/igra?seme=830')
    await flushPromises()
    expect(w.find('[data-test=seed-line]').exists()).toBe(true)

    setSleep(async () => {})
    at('#/igra')
    await flushPromises()
    await settle(game)
    expect(game.live!.toAct).toBe(0)
    w.unmount()
  })
})
