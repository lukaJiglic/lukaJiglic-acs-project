// Spec 052 on the page: "Računalo" from Home and Svetovalec without a model
// (criterion 1), the form (4, 5), the result (6), the record (7) and the
// lines for what cannot be (reading 4). The engine is the real one.
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import App from '../../src/App.vue'
import { signed, t, type Key } from '../../src/i18n'
import { route } from '../../src/lib/router'
import { useCalculatorStore } from '../../src/stores/calculator'
import { useGameStore } from '../../src/stores/game'
import { useRulesStore } from '../../src/stores/rules'
import { disposeWorkers, inProcessClient, type InProcessWorker } from './engine-helper'

let app: VueWrapper
let worker: InProcessWorker

function go(hash: string): void {
  window.location.hash = hash
  window.dispatchEvent(new Event('hashchange'))
}
async function wait() {
  for (let i = 0; i < 4; i++) {
    await flushPromises()
    await new Promise((r) => setTimeout(r, 0))
  }
}
/** The app at an address; the model does not load. */
async function open(hash: string) {
  go(hash)
  const game = useGameStore()
  const made = inProcessClient()
  const { client } = made
  worker = made.worker
  worker.modelFails = true
  vi.spyOn(console, 'error').mockImplementation(() => {})
  game.connect(client)
  await game.hello()
  await game.loadModel()
  app = mount(App, { attachTo: document.body })
  await game.init()
  await wait()
}

const at = (name: string) => app.find(`[data-test="${name}"]`)
async function tap(...names: string[]) {
  for (const name of names) {
    expect(at(name).exists(), name).toBe(true)
    expect(at(name).attributes('disabled'), name).toBeUndefined()
    await at(name).trigger('click')
    await wait()
  }
}
async function type(name: string, value: string | number) {
  await at(name).setValue(String(value))
  await wait()
}
const value = (name: string) => (at(name).element as HTMLInputElement).value
const entries = () => [0, 1, 2, 3].map((s) => at(`lines-${s}`).find('[data-test=entry] .num').text())
const written = (...n: number[]) => n.map(signed)
const lines = (s: number) =>
  at(`lines-${s}`)
    .findAll('[data-test=line]')
    .map((l) => l.text())
const totals = () =>
  at('calc-totals')
    .findAll('td')
    .map((c) => c.text())

beforeEach(() => {
  localStorage.clear()
  setActivePinia(createPinia())
  document.body.innerHTML = ''
})
afterEach(() => {
  app?.unmount()
  disposeWorkers()
  go('')
  vi.restoreAllMocks()
})

it('criterion 1: opens from Home and from Svetovalec, and needs no model', async () => {
  await open('#/')
  await tap('link-calculator')
  expect(route.value).toBe('calculator')
  expect(at('calc-status').text()).toBe(t('calc.missing.contract'))
  go('#/svetovalec')
  await wait()
  await tap('open-calculator')
  expect(route.value).toBe('calculator')
  await tap('calc-contract-7', 'calc-declarer-1', 'calc-won-yes')
  expect(entries()).toEqual(written(0, 70, 0, 0))
})

it('criteria 4 to 6: a deal with a partner, line by line, with the radelci after it', async () => {
  await open('#/racunalo')
  await tap('calc-more-0', 'calc-contract-1')
  expect(at('calc-partner').exists()).toBe(false)
  expect(at('calc-klop').exists()).toBe(false)
  await tap('calc-declarer-0', 'calc-partner-2')
  expect(at('calc-status').text()).toBe(t('calc.missing.points'))
  await type('calc-own', 52)
  expect(value('calc-others')).toBe('18')
  await tap('calc-trula-declarers', 'calc-mond-1')
  // Tri 10, 52 - 35 = 17 to 15, a silent trula 10; doubled by the radelc.
  expect(entries()).toEqual(written(70, -20, 70, 0))
  expect(lines(0)).toEqual([`${t('result.game')}+20`, `${t('result.difference')}+30`, `${t('result.trula.silent')}+20`])
  expect(at('lines-0').find('[data-test=radelc]').exists()).toBe(true)
  // The one radelc is used up.
  for (const s of [0, 1, 2, 3]) expect(at(`calc-after-${s}`).text()).toBe(t('calc.afterSeat', { seat: t(`seat.${s}` as Key), n: 0 }))

  // An announced trula under kontra.
  await type('calc-by-trula', 0)
  await type('calc-kontra-trula', 1)
  expect(entries()).toEqual(written(130, -20, 130, 0))
  // The other side's field fills the first one.
  await type('calc-others', 35)
  expect(value('calc-own')).toBe('35')
  await at('calc-card').setValue(true)
  await wait()
  expect(entries()).toEqual(written(100, -20, 100, 0))
})

it('criterion 5: the last field of a klop fills itself and can be put right', async () => {
  await open('#/racunalo')
  await tap('calc-contract-0')
  for (const name of ['calc-declarer', 'calc-bonuses', 'calc-said', 'calc-mond', 'calc-points']) expect(at(name).exists(), name).toBe(false)
  for (const [s, p] of [27, 17, 17].entries()) await type(`calc-klop-${s}`, p)
  expect(value('calc-klop-3')).toBe('9')
  expect(entries()).toEqual(written(-25, -15, -15, -10))
  await type('calc-klop-3', 8)
  expect(value('calc-klop-3')).toBe('8')
  await type('calc-klop-3', 20)
  expect(at('calc-status').text()).toBe(t('calc.refused.klopPoints'))
  expect(at('calc-add').exists()).toBe(false)
})

it('criterion 7: the record, one step back, a reload, and the end of the evening', async () => {
  await open('#/racunalo')
  await type('calc-name-1', 'Ana')
  await tap('calc-contract-7', 'calc-declarer-1', 'calc-won-yes', 'calc-add')
  // Berač gives everybody a radelc.
  expect(at('calc-radelci-0').text()).toBe('1')
  expect(at('calc-status').text()).toBe(t('calc.missing.contract'))
  await tap('calc-contract-4', 'calc-declarer-1')
  expect(at('calc-declarer-1').text()).toBe('Ana')
  await type('calc-own', 31)
  // Solo tri lost: 40 and 5, doubled.
  expect(entries()).toEqual(written(0, -90, 0, 0))
  await tap('calc-add')
  expect(app.findAll('[data-test=calc-row]')).toHaveLength(2)
  expect(totals()).toEqual(written(0, -20, 0, 0))

  // A reload: another store on the same storage.
  await tap('calc-contract-2')
  app.unmount()
  setActivePinia(createPinia())
  await open('#/racunalo')
  expect(totals()).toEqual(written(0, -20, 0, 0))
  expect(at('calc-contract-2').attributes('aria-pressed')).toBe('true')
  expect(value('calc-name-1')).toBe('Ana')

  // "Nova igra" empties the form only.
  await tap('calc-clear')
  expect(at('calc-contract-2').attributes('aria-pressed')).toBe('false')
  expect(at('calc-radelci-1').text()).toBe('1')
  expect(value('calc-name-1')).toBe('Ana')

  await tap('calc-undo')
  expect(totals()).toEqual(written(0, 70, 0, 0))
  expect(at('calc-radelci-0').text()).toBe('1')
  await tap('calc-undo')
  expect(at('calc-record').exists()).toBe(false)
  expect(at('calc-radelci-0').text()).toBe('0')

  await tap('calc-contract-0')
  for (const s of [0, 1, 2]) await type(`calc-klop-${s}`, 20)
  await tap('calc-add', 'calc-wipe', 'calc-wipe-no')
  expect(app.findAll('[data-test=calc-row]')).toHaveLength(1)
  await tap('calc-wipe', 'calc-wipe-yes')
  expect(at('calc-record').exists()).toBe(false)
  expect(useCalculatorStore().radelci).toEqual([0, 0, 0, 0])
  expect(value('calc-name-1')).toBe('Ana')
})

it('reading 4: one line for what cannot be', async () => {
  await open('#/racunalo')
  await tap('calc-contract-1', 'calc-declarer-0', 'calc-partner-2')
  await type('calc-own', 10)
  await tap('calc-kralji-declarers')
  expect(at('calc-status').text()).toBe(t('calc.refused.bonusPoints'))
  await type('calc-own', 40)
  await tap('calc-kraljUltimo-declarers', 'calc-pagatUltimo-opponents')
  expect(at('calc-status').text()).toBe(t('calc.missing.pagatPlayer'))
  await tap('calc-pagat-player-1')
  expect(at('calc-status').text()).toBe(t('calc.refused.lastTrick'))
  await tap('calc-kraljUltimo-none')
  // Tri 10, 5 and the kings 10. Only the pagat's player writes it (S41 b).
  expect(entries()).toEqual(written(25, 25, 25, 0))
})

it('reading 3: the rules of "Pravila igre" decide', async () => {
  await open('#/racunalo')
  expect(at('calc-contract-9').exists()).toBe(false)
  useRulesStore().setPreset('taroknet')
  await wait()
  await tap('calc-contract-1', 'calc-declarer-0', 'calc-partner-2')
  await type('calc-own', 52)
  // Tarok.net: the difference is not rounded and the partner writes half.
  expect(entries()).toEqual(written(27, 0, 14, 0))
  expect(at('calc-kontra').findAll('option')).toHaveLength(3)
  await tap('rules-open')
  expect(route.value).toBe('rules')
})

it('a valat, made or announced, leaves only the mond', async () => {
  await open('#/racunalo')
  await tap('calc-contract-4', 'calc-declarer-3')
  await type('calc-by-valat', 3)
  expect(at('calc-points').exists()).toBe(false)
  expect(at('calc-trula').exists()).toBe(false)
  expect(entries()).toEqual(written(0, 0, 0, -500))
  await tap('calc-valat-declarers', 'calc-mond-1')
  expect(entries()).toEqual(written(0, -20, 0, 500))
})

it('a klop of three piles of 23 asks for the fourth', async () => {
  await open('#/racunalo')
  await tap('calc-contract-0')
  for (const s of [0, 1, 2]) await type(`calc-klop-${s}`, 23)
  expect(value('calc-klop-3')).toBe('')
  expect(at('calc-status').text()).toBe(t('calc.missing.klopLast'))
  await type('calc-klop-3', 0)
  expect(entries()).toEqual(written(0, 0, 0, 70))
})

it('a field under the fingers does not fill itself', async () => {
  await open('#/racunalo')
  await tap('calc-contract-0')
  for (const [s, p] of [27, 17, 17].entries()) await type(`calc-klop-${s}`, p)
  await at('calc-klop-3').trigger('focus')
  expect(value('calc-klop-3')).toBe('9')
  await type('calc-klop-3', '')
  expect(value('calc-klop-3')).toBe('')
  await at('calc-klop-3').trigger('blur')
  expect(value('calc-klop-3')).toBe('9')
})

it('the deal that is added is the one on the form, also while the engine still counts', { timeout: 60_000 }, async () => {
  await open('#/racunalo')
  await tap('calc-contract-4', 'calc-declarer-1')
  await type('calc-own', 45)
  const wrong = entries()
  worker.later = true
  await at('calc-own').setValue('54')
  // The lines of 45 may still stand; the row is that of 54.
  void at('calc-add').trigger('click')
  void at('calc-add').trigger('click')
  while (!app.find('[data-test=calc-row]').exists()) await wait()
  await wait()
  expect(app.findAll('[data-test=calc-row]')).toHaveLength(1)
  // Solo tri 40, 54 - 35 = 19 to 20.
  expect(totals()).toEqual(written(0, 60, 0, 0))
  expect(totals()).not.toEqual(wrong)
  expect(document.activeElement?.getAttribute('data-test')).toBe('calc-contract-0')
})

it('what was announced stands in words, also after another contract and back', async () => {
  await open('#/racunalo')
  await tap('calc-contract-1', 'calc-declarer-0', 'calc-partner-2')
  expect(at('calc-said-set').exists()).toBe(false)
  await type('calc-kontra', 2)
  await type('calc-by-trula', 1)
  await tap('calc-contract-0', 'calc-contract-1')
  expect(at('calc-said-set').text()).toBe('Re · igra, Trula: Levi')
  expect((at('calc-said').element as HTMLDetailsElement).open).toBe(true)
})

it('the note on the mond follows the contract, the valat and the rules', async () => {
  await open('#/racunalo')
  const note = () => at('calc-mond').find('small').text()
  await tap('calc-contract-4', 'calc-declarer-3')
  expect(note()).toBe(`${t('calc.mondHint')} ${t('calc.mondHint.talon')}`)
  await tap('calc-valat-declarers')
  expect(note()).toBe(t('calc.mondHint'))
  await tap('calc-contract-8')
  expect(note()).toBe(`${t('calc.mondHint')} ${t('calc.mondHint.brez')}`)
})

it('damaged content of the device is not read', async () => {
  localStorage.setItem('tarok.calculator', '{"v":1}')
  await open('#/racunalo')
  expect(at('calc-status').text()).toBe(t('calc.missing.contract'))
})
