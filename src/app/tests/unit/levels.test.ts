// Spec 030, criteria 1 to 3: the levels screen (SC-08). Written from the
// criteria.
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { setSessionStore, setSleep, useGameStore } from '../../src/stores/game'
import { useTableStore } from '../../src/stores/table'
import { idbStore } from '../../src/lib/storage'
import { resolveRoute } from '../../src/lib/router'
import { useSettings } from '../../src/lib/settings'
import { stepLine, STEPS } from '../../src/game/strength'
import { sl } from '../../src/i18n/sl'
import HomeView from '../../src/views/HomeView.vue'
import LevelsView from '../../src/views/LevelsView.vue'
import PlayView from '../../src/views/PlayView.vue'
import { disposeWorkers, inProcessClient } from './engine-helper'

let db = 0

beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`levels-${++db}`))
  setSleep(async () => {})
  document.body.innerHTML = ''
})

afterEach(async () => {
  const game = useGameStore()
  game.leaveTable()
  for (let i = 0; i < 2000 && (i < 5 || game.busy); i++) await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
})

async function ready() {
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  game.connect(client)
  await game.hello()
  await game.init()
  return { game, worker }
}

const rows = (w: ReturnType<typeof mount>) => w.findAll('[data-test=level-row]')
const row = (w: ReturnType<typeof mount>, id: string) => w.get(`[data-test=level-row][data-level="${id}"]`)
const pressed = (w: ReturnType<typeof mount>) =>
  rows(w)
    .filter((r) => r.get('[data-test=level-pick]').attributes('aria-pressed') === 'true')
    .map((r) => r.attributes('data-level'))

describe('criterion 1: the five levels', () => {
  it('has its own address', () => {
    expect(resolveRoute('#/stopnje')).toBe('levels')
  })

  it('lists Naključni, Pravila, Lažje, Srednje and Težko, each with one sentence', () => {
    const w = mount(LevelsView)
    expect(rows(w).map((r) => r.attributes('data-level'))).toEqual(['random', 'rules', 'net-300', 'net-150', 'net-0'])
    expect(rows(w).map((r) => r.get('[data-test=level-name]').text())).toEqual(['Naključni', 'Pravila', 'Lažje', 'Srednje', 'Težko'])
    const said = rows(w).map((r) => r.get('[data-test=level-about]').text())
    for (const s of said) expect(s).toMatch(/^[^.]+\.$/)
    expect(new Set(said).size).toBe(5)
  })

  it('a step of the network has its measured line; the other two have none', () => {
    const w = mount(LevelsView)
    for (const s of STEPS)
      expect(row(w, `net-${s.temperature_hundredths}`).get('[data-test=level-measure]').text()).toBe(stepLine(s))
    for (const id of ['random', 'rules']) expect(row(w, id).find('[data-test=level-measure]').exists()).toBe(false)
  })

  it('no number is typed by hand in its texts', () => {
    const own = Object.entries(sl).filter(([key]) => key.startsWith('levels.'))
    expect(own.length).toBeGreaterThan(0)
    for (const [key, text] of own) expect(text, key).not.toMatch(/\d/)
  })
})

describe('criterion 2: "Izberi" sets the default of the next setup sheet', () => {
  it('before any choice the agent at its strongest step is marked (D188 B, D219)', () => {
    const w = mount(LevelsView)
    expect(pressed(w)).toEqual(['net-0'])
  })

  it.each([
    ['random', 'level-random'],
    ['rules', 'level-rules'],
  ])('%s stays chosen on the sheet, also after the model loads', async (id, button) => {
    const levels = mount(LevelsView)
    await row(levels, id).get('[data-test=level-pick]').trigger('click')
    expect(pressed(levels)).toEqual([id])
    levels.unmount()
    // A new page: nothing but the stored settings is left.
    setActivePinia(createPinia())
    const { game } = await ready()
    const w = mount(PlayView)
    await game.loadModel()
    await flushPromises()
    expect(w.get(`[data-test=${button}]`).attributes('aria-pressed')).toBe('true')
    w.unmount()
  })

  it('a step picks the agent at that step, once the model is there', async () => {
    const levels = mount(LevelsView)
    await row(levels, 'net-300').get('[data-test=level-pick]').trigger('click')
    expect(useSettings().netTemperature.value).toBe(300)
    levels.unmount()
    const { game } = await ready()
    const w = mount(PlayView)
    await flushPromises()
    // Nothing waits for the model (D64): Pravila until it is there.
    expect(w.get('[data-test=level-rules]').attributes('aria-pressed')).toBe('true')
    await game.loadModel()
    await flushPromises()
    expect(w.get('[data-test=level-net]').attributes('aria-pressed')).toBe('true')
    expect(w.get('[data-test=step-300]').attributes('aria-pressed')).toBe('true')
    w.unmount()
  })

  it('it overrides what was tapped on the sheet before', async () => {
    useTableStore().level = 'random'
    useTableStore().levelPicked = true
    const levels = mount(LevelsView)
    await row(levels, 'rules').get('[data-test=level-pick]').trigger('click')
    levels.unmount()
    const w = mount(PlayView)
    await flushPromises()
    expect(w.get('[data-test=level-rules]').attributes('aria-pressed')).toBe('true')
    w.unmount()
  })

  it('a running session is not changed', async () => {
    const { game } = await ready()
    await game.start('rules')
    const before = game.live!
    const levels = mount(LevelsView)
    await row(levels, 'random').get('[data-test=level-pick]').trigger('click')
    expect(game.live).toBe(before)
    expect(game.live!.info.level).toBe('rules')
    levels.unmount()
  })
})

describe('criterion 3: the two ways in', () => {
  it('the link on Home is live', async () => {
    const w = mount(HomeView)
    const link = w.get('[data-test=link-levels]')
    expect(link.attributes('aria-disabled')).toBeUndefined()
    expect(link.text()).toBe('Stopnje')
    await link.trigger('click')
    expect(window.location.hash).toBe('#/stopnje')
  })

  it('the setup sheet links to it', async () => {
    await ready()
    const w = mount(PlayView)
    await flushPromises()
    await w.get('[data-test=levels-open]').trigger('click')
    expect(window.location.hash).toBe('#/stopnje')
    w.unmount()
  })
})

describe('the mark follows the next sheet', () => {
  it('a level tapped on the sheet is the marked one', async () => {
    const table = useTableStore()
    table.level = 'random'
    table.levelPicked = true
    const w = mount(LevelsView)
    await flushPromises()
    expect(w.findAll('[data-test=level-pick][aria-pressed=true]').map((b) => b.element.closest('[data-level]')!.getAttribute('data-level'))).toEqual(['random'])
    w.unmount()
  })
})
