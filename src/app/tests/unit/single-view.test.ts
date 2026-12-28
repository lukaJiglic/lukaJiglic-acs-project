// Spec 050 on the pages: sharing a deal (criteria 4 to 6), "Igra dneva" (7 to
// 9), "Igraj od tu" (10 to 12), the code of the rules (14), the import and
// "Izbriši vse podatke" (15 and 16). The engine is the real one, in-process.
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from '../../src/App.vue'
import ResultView from '../../src/components/table/ResultView.vue'
import type { DealResult, SingleDeal, TableState } from '../../src/engine/types'
import { signed, t } from '../../src/i18n'
import { recordsFile } from '../../src/lib/records'
import { route } from '../../src/lib/router'
import { DEFAULT_RULES, PRESETS } from '../../src/lib/rules'
import { rulesCode } from '../../src/lib/rules-code'
import { useSettings } from '../../src/lib/settings'
import { dayKey, lastDays, readShare, sharedOfRecord, shareQuery } from '../../src/lib/single'
import { eraseStored, idbSingles, idbStore, type SessionStore, type SingleStore, type StoredSession } from '../../src/lib/storage'
import { useDailyStore } from '../../src/stores/daily'
import { setSessionStore, setSingleStore, setSleep, useGameStore } from '../../src/stores/game'
import { useRulesStore } from '../../src/stores/rules'
import { disposeWorkers, inProcessClient, Picker, type InProcessWorker } from './engine-helper'

let sessions: SessionStore
let singles: SingleStore
let app: VueWrapper | null = null

beforeEach(async () => {
  localStorage.clear()
  await eraseStored()
  setActivePinia(createPinia())
  sessions = idbStore()
  singles = idbSingles()
  setSessionStore(sessions)
  setSingleStore(singles)
  setSleep(async () => {})
  useSettings().ruleCards.value = false
  useSettings().confirmPlay.value = false
  document.body.innerHTML = ''
})
afterEach(async () => {
  app?.unmount()
  app = null
  const game = useGameStore()
  game.leaveTable()
  for (let i = 0; i < 2000 && (i < 5 || game.busy); i++) await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
  go('')
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

type Game = ReturnType<typeof useGameStore>

/** As if the address were typed in. */
function go(hash: string): void {
  window.location.hash = hash
  window.dispatchEvent(new Event('hashchange'))
}

/** The app opened at an address, with the model loaded when asked for. */
async function open(hash: string, model = false): Promise<{ game: Game; worker: InProcessWorker; page: VueWrapper }> {
  go(hash)
  const game = useGameStore()
  const { client, worker } = inProcessClient()
  game.connect(client)
  await game.hello()
  if (model) await game.loadModel()
  else {
    worker.modelFails = true
    vi.spyOn(console, 'error').mockImplementation(() => {})
    await game.loadModel()
  }
  app = mount(App, { attachTo: document.body })
  await game.init()
  await wait()
  return { game, worker, page: app }
}

async function wait(ms = 0) {
  for (let i = 0; i < 6; i++) {
    await flushPromises()
    await new Promise((r) => setTimeout(r, ms))
  }
}

async function until(what: () => unknown, message: string) {
  for (let i = 0; i < 3000; i++) {
    if (what()) return
    await new Promise((r) => setTimeout(r, 5))
  }
  throw new Error(`never: ${message}`)
}

async function settle(game: Game) {
  for (let i = 0; i < 4000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
    if (game.pause) game.clearPause()
    await new Promise((r) => setTimeout(r, 0))
  }
}

async function playSome(game: Game, moves = 200, pick = new Picker(5n)) {
  await settle(game)
  for (let k = 0; k < moves && !game.live!.isOver; k++) {
    const legal = game.live!.legal
    await game.act([legal[pick.index(legal.length)]])
    await settle(game)
  }
  await wait()
}

const at = (name: string) => `[data-test=${name}]`
const DEAL: SingleDeal = { cards: '4711', dealer: 2, radelci: [0, 1, 0, 2], level: 'rules' }
const QUERY = shareQuery({ cards: '4711', dealer: 2, radelci: [0, 1, 0, 2], rules: DEFAULT_RULES })

/** A finished deal of the engine. */
async function finished(deal: SingleDeal = DEAL): Promise<TableState> {
  const { client } = inProcessClient()
  let st = await client.request<TableState>({ kind: 'single', deal })
  const pick = new Picker(5n)
  while (!st.isOver) {
    st = await client.request<TableState>(st.toAct === 0 ? { kind: 'apply', slots: [st.legal[pick.index(st.legal.length)]] } : { kind: 'botStep' })
  }
  return st
}

const sheet = (result: DealResult) => mount(ResultView, { props: { result, review: null, status: 'loading', tricksPlayed: 12 } })

describe('criterion 4: "Deli igro"', () => {
  it('copies an address that deals the same cards, and says so', async () => {
    const st = await finished()
    const written: string[] = []
    vi.stubGlobal('navigator', { clipboard: { writeText: async (s: string) => void written.push(s) } })
    const view = sheet(st.result!)
    await view.get(at('share-deal')).trigger('click')
    await wait()
    const url = new URL(written[0])
    expect(url.hash.startsWith('#/deljena-igra?')).toBe(true)
    expect(readShare(url.hash.split('?')[1])).toEqual({ cards: '4711', dealer: 2, radelci: [0, 1, 0, 2], rules: DEFAULT_RULES })
    expect(view.get(at('share-status')).text()).toBe(t('share.copied'))
  })

  it('uses the phone\'s share sheet where there is one; closing that sheet is no error', async () => {
    const st = await finished()
    const share = vi.fn<(data: ShareData) => Promise<void>>(async () => {})
    const writeText = vi.fn()
    vi.stubGlobal('navigator', { share, clipboard: { writeText } })
    const view = sheet(st.result!)
    await view.get(at('share-deal')).trigger('click')
    await wait()
    expect(share.mock.calls[0][0].url).toContain('#/deljena-igra?')
    expect(writeText).not.toHaveBeenCalled()
    share.mockRejectedValueOnce(new DOMException('closed', 'AbortError'))
    await view.get(at('share-deal')).trigger('click')
    await wait()
    expect(view.get(at('share-status')).text()).toBe('')
  })

  it('shows the address when it cannot be copied', async () => {
    const st = await finished()
    vi.stubGlobal('navigator', {})
    const view = sheet(st.result!)
    await view.get(at('share-deal')).trigger('click')
    await wait()
    expect(view.get<HTMLInputElement>(at('share-address')).element.value).toContain('#/deljena-igra?karte=4711')
  })

  it('criterion 6: a deal entered at a real table has no button', async () => {
    const st = await finished()
    const record = JSON.stringify({ ...JSON.parse(st.result!.record!), entered: { seat: 0 } })
    expect(sheet({ ...st.result!, record }).find(at('share-deal')).exists()).toBe(false)
    expect(sheet(st.result!).find(at('share-deal')).exists()).toBe(true)
  })
})

describe('criterion 5: opening the address', () => {
  it('shows the rules and the level first, then deals those cards to those seats', async () => {
    const { game, page } = await open(`#/deljena-igra?${shareQuery({ cards: '4711', dealer: 2, radelci: [0, 1, 0, 2], rules: PRESETS.pagat })}`)
    expect(game.live).toBeNull()
    expect(page.get(at('shared-rules')).text()).toContain('pagat.com')
    expect(page.findAll(at('level-rules'))).toHaveLength(1)
    await page.get(at('level-rules')).trigger('click')
    await page.get(at('start')).trigger('click')
    await wait()
    const same = await finished({ ...DEAL, rules: undefined })
    expect(game.live!.info.seed).toBe('4711')
    expect(game.live!.view.dealer).toBe(2)
    expect(game.live!.view.radelci).toEqual([0, 1, 0, 2])
    expect(game.live!.info.rules!.preset).toBe('pagat')
    const first = (JSON.parse(same.result!.record!) as { seed: string }).seed
    expect(first).toBe('4711')
    expect(page.get(at('mode-badge')).text()).toBe(t('mode.shared'))
    expect(page.find(at('score')).exists(), 'a single deal has no running total').toBe(false)
  })

  it('names the toggles that differ from the Default', async () => {
    const { page } = await open(`#/deljena-igra?${shareQuery({ cards: '4711', dealer: 2, radelci: [0, 0, 0, 0], rules: { ...DEFAULT_RULES, S29: 'b', S25: 'b' } })}`)
    expect(page.findAll(at('rule-change')).map((r) => r.attributes('data-id'))).toEqual(['S25', 'S29'])
  })

  it('a bad address shows one line and starts nothing', async () => {
    const { game, page } = await open('#/deljena-igra?karte=4711&deli=9')
    expect(page.get(at('shared-bad')).text()).toBe(t('shared.bad'))
    expect(page.find(at('start')).exists()).toBe(false)
    expect(game.live).toBeNull()
    expect(route.value).toBe('shared')
  })

  it('criterion 3: after a reload it goes on where it was; "Igraj znova" shows the sheet again', async () => {
    const first = await open(`#/deljena-igra?${QUERY}`)
    await first.page.get(at('level-rules')).trigger('click')
    await first.page.get(at('start')).trigger('click')
    await wait()
    await playSome(first.game, 3)
    const { view } = first.game.live!
    app!.unmount()
    setActivePinia(createPinia())
    const { game, page } = await open(`#/deljena-igra?${QUERY}`)
    await wait()
    expect(game.live!.view).toEqual(view)
    await playSome(game)
    await until(() => page.find(at('single-again')).exists(), 'the end sheet')
    expect(page.find(at('next-deal')).exists()).toBe(false)
    expect(page.find(at('session-table')).exists()).toBe(false)
    await page.get(at('single-again')).trigger('click')
    await wait()
    expect(page.find(at('start')).exists()).toBe(true)
    expect(game.single).toBeNull()
  })

  it('reading 4: the deal is in "Pregledi" under its own name', async () => {
    const { game, page } = await open(`#/deljena-igra?${QUERY}`)
    await page.get(at('level-rules')).trigger('click')
    await page.get(at('start')).trigger('click')
    await wait()
    await playSome(game)
    go('#/pregledi')
    await until(() => page.find(at('review-row')).exists(), 'the row')
    expect(page.get(at('review-row')).text()).toContain(t('mode.shared'))
  })
})

describe('criteria 7 to 9: "Igra dneva"', () => {
  it('Home has the entry with the local date', async () => {
    const { page } = await open('')
    const now = new Date()
    expect(page.get(at('daily')).text()).toContain(`${now.getDate()}. ${now.getMonth() + 1}. ${now.getFullYear()}`)
    await page.get(at('daily')).trigger('click')
    await wait()
    expect(route.value).toBe('daily')
  })

  it('waits for the agent, and says when it is not there', async () => {
    const { page } = await open('#/igra-dneva')
    expect(page.get(at('daily-play')).attributes('disabled')).toBeDefined()
    expect(page.get(at('daily-no-model')).text()).toBe(t('model.failed'))
  })

  it('a day is played once: then the two entries and the note stand there', { timeout: 120_000 }, async () => {
    const today = dayKey(new Date())
    const { game, page } = await open('#/igra-dneva', true)
    const deal = await useDailyStore().dealOf(today)
    await page.get(at('daily-play')).trigger('click')
    await until(() => game.live, 'the table')
    expect(game.live!.info.seed).toBe(deal.cards)
    expect(game.live!.info.level).toBe('net')
    expect(game.live!.info.temperature).toBe(0)
    expect(game.live!.info.rules!.preset).toBe('default')
    await playSome(game)
    const own = game.live!.result!.entries[0]
    await until(() => page.find(at('single-done')).exists(), 'the end sheet')
    expect(page.find(at('single-again')).exists(), 'not dealt again').toBe(false)
    await page.get(at('single-done')).trigger('click')
    await wait()
    expect(page.find(at('daily-play')).exists()).toBe(false)
    expect(page.get(at('daily-own')).text()).toContain(signed(own))
    expect(page.get(at('luck')).text()).toBe(t('single.luck'))
    const daily = useDailyStore()
    await until(() => daily.results[today].agent !== null, 'the agent\'s deal')
    await wait()
    expect(page.get(at('daily-agent')).text()).toContain(signed(daily.results[today].agent!))

    // The same after a reload.
    app!.unmount()
    setActivePinia(createPinia())
    const again = await open('#/igra-dneva')
    expect(again.page.find(at('daily-play')).exists()).toBe(false)
    expect(again.page.get(at('daily-own')).text()).toContain(signed(own))
    expect(again.game.single).toBeNull()
  })

  it('lists the last seven days; a missed one can be played', async () => {
    const days = lastDays(new Date(), 7)
    localStorage.setItem('tarok.daily', JSON.stringify({ [days[1]]: { own: -40, agent: 70 }, [days[2]]: { own: 5, agent: null }, '2020-01-01': { own: 1, agent: 1 } }))
    const { page } = await open('#/igra-dneva')
    const rows = page.findAll(at('day-row'))
    expect(rows.map((r) => r.attributes('data-day'))).toEqual(days)
    expect(rows[1].text()).toContain('−40')
    expect(rows[1].text()).toContain('+70')
    expect(rows[3].text()).toContain(t('daily.missed'))
    expect(rows[1].find(at('day-play')).exists()).toBe(false)
    await rows[3].get(at('day-play')).trigger('click')
    await wait()
    expect(window.location.hash).toBe(`#/igra-dneva?dan=${days[3]}`)
    expect(page.find(at('daily-play')).exists()).toBe(true)
  })
})

describe('criteria 7 and 9 from one day to the next', () => {
  it('the agent plays the past days that wait for it', { timeout: 120_000 }, async () => {
    const days = lastDays(new Date(), 7)
    localStorage.setItem('tarok.daily', JSON.stringify({ [days[1]]: { own: 5, agent: null }, [days[2]]: { own: 1, agent: 9 } }))
    await open('#/igra-dneva', true)
    const daily = useDailyStore()
    await until(() => daily.results[days[1]].agent !== null, 'the entry of yesterday')
    expect(daily.results[days[1]].own).toBe(5)
    expect(daily.results[days[2]].agent).toBe(9)
  })

  it('an app that is opened again the next morning shows the new day', async () => {
    vi.useFakeTimers({ now: new Date(2027, 0, 11, 22), toFake: ['Date'] })
    try {
      const { page } = await open('')
      expect(page.get(at('daily')).text()).toContain('11. 1. 2027')
      go('#/igra-dneva')
      await wait()
      expect(page.findAll(at('day-row'))[0].attributes('data-day')).toBe('2027-01-11')
      vi.setSystemTime(new Date(2027, 0, 12, 7))
      document.dispatchEvent(new Event('visibilitychange'))
      await wait()
      expect(page.findAll(at('day-row'))[0].attributes('data-day')).toBe('2027-01-12')
      go('')
      await wait()
      expect(page.get(at('daily')).text()).toContain('12. 1. 2027')
    } finally {
      vi.useRealTimers()
    }
  })

  it('criterion 3: a day that was begun goes on after a reload, and the list says so', { timeout: 120_000 }, async () => {
    const days = lastDays(new Date(), 7)
    const first = await open('#/igra-dneva', true)
    await first.page.get(at('daily-play')).trigger('click')
    await until(() => first.game.live, 'the table')
    await playSome(first.game, 2)
    const { view } = first.game.live!
    app!.unmount()
    setActivePinia(createPinia())
    const { game, page } = await open(`#/igra-dneva?dan=${days[1]}`, true)
    expect(page.findAll(at('day-row'))[0].text()).toContain(t('daily.started'))
    go('#/igra-dneva')
    await until(() => game.live, 'the table again')
    expect(game.live!.view).toEqual(view)
  })
})

describe('criteria 10 to 12: "Igraj od tu"', () => {
  async function reviewed() {
    const st = await finished({ ...DEAL, level: 'rules' })
    const kept: StoredSession = { id: '9', status: 'finished', engineVersion: '1', level: 'rules', snapshot: st.snapshot, deal: 1, score: 0, savedAt: 1 }
    await sessions.keep(kept)
    const made = JSON.parse(st.result!.record!) as { decisions: { seat: number; chosen: number }[] }
    const { game, page } = await open('#/pregledi', true)
    await until(() => page.find(at('review-row')).exists(), 'the row')
    await page.get(at('review-row')).trigger('click')
    await until(() => page.findAll(at('why')).length > 0, 'the review')
    const ask = async (seat: (s: number) => boolean) => {
      const button = page.findAll(at('why')).find((b) => seat(made.decisions[Number(b.attributes('data-decision'))].seat) && Number(b.attributes('data-decision')) > 3)!
      await button.trigger('click')
      await until(() => page.find(at('layer1')).exists(), 'the panel')
      return Number(button.attributes('data-decision'))
    }
    return { st, made, game, page, ask }
  }

  it('goes on from the decision, shows then and now, and starts again', { timeout: 60_000 }, async () => {
    const { st, made, game, page, ask } = await reviewed()
    const decision = await ask((s) => s === 0)
    await page.get(at('play-from')).trigger('click')
    await until(() => route.value === 'whatIf' && page.find(at('table')).exists(), 'the table')
    const before = made.decisions.slice(0, decision).map((d) => d.chosen)
    expect((JSON.parse(game.live!.snapshot) as { current: { actions: number[] } }).current.actions).toEqual(before)
    expect(game.live!.toAct).toBe(0)
    expect(page.get(at('mode-badge')).text()).toBe(t('mode.whatIf'))
    await playSome(game, 200, new Picker(77n))
    await until(() => page.find(at('single-again')).exists(), 'the end sheet')
    const line = page.get(at('what-if-line')).text()
    expect(line).toBe(t('whatIf.line', { before: signed(st.result!.entries[0]), after: signed(game.live!.result!.entries[0]) }))
    expect(page.get(at('luck')).text()).toBe(t('single.luck'))
    await page.get(at('single-again')).trigger('click')
    await wait()
    await settle(game)
    expect(game.live!.isOver).toBe(false)
    expect((JSON.parse(game.live!.snapshot) as { current: { actions: number[] } }).current.actions).toEqual(before)
  })

  it('from the table of a session: nothing of the session lies over it', { timeout: 60_000 }, async () => {
    const { game, page } = await open('#/igra', true)
    await page.get(at('level-rules')).trigger('click')
    await page.get(at('start')).trigger('click')
    await wait()
    await playSome(game)
    await game.nextDeal()
    await settle(game)
    const session = game.live!.snapshot
    await page.get(at('score')).trigger('click')
    await page.get(at('row-review')).trigger('click')
    const own = '[data-test=trick-play][data-seat="0"] [data-test=why]'
    await until(() => page.find(own).exists(), 'the review')
    await page.get(own).trigger('click')
    await until(() => page.find(at('play-from')).exists(), 'the panel')
    await page.get(at('play-from')).trigger('click')
    await until(() => route.value === 'whatIf' && page.find(at('table')).exists(), 'the table')
    expect(page.find(at('sheet')).exists()).toBe(false)
    await page.get(at('back')).trigger('click')
    await wait()
    expect(game.live!.snapshot).toBe(session)
  })

  it('is not there at another seat\'s decision', { timeout: 60_000 }, async () => {
    const { page, ask } = await reviewed()
    await ask((s) => s !== 0)
    expect(page.find(at('play-from')).exists()).toBe(false)
  })

  it('after a reload there is one line and the way back', async () => {
    const { page } = await open('#/kaj-ce')
    expect(page.get(at('what-if-gone')).text()).toBe(t('whatIf.gone'))
    await page.get(at('to-reviews')).trigger('click')
    await wait()
    expect(route.value).toBe('reviews')
  })
})

describe('criterion 14: a code on "Pravila igre"', () => {
  it('an opened code shows what would change, and changes nothing before "Uporabi"', async () => {
    const { page } = await open(`#/pravila?koda=${rulesCode(PRESETS.pagat)}`)
    const rules = useRulesStore()
    expect(page.findAll(at('rule-change')).map((r) => r.attributes('data-id'))).toEqual(['S6', 'S41', 'S40', 'S28'])
    expect(rules.preset).toBe('default')
    await page.get(at('code-apply')).trigger('click')
    await wait()
    expect(rules.preset).toBe('pagat')
    expect(page.get(at('rules-code')).text()).toBe(rulesCode(PRESETS.pagat))
    expect(window.location.hash).toBe('#/pravila')
  })

  it('a typed code, the same rules, a wrong and a newer code', async () => {
    const { page } = await open('#/pravila')
    const type = async (text: string) => {
      await page.get(at('code-input')).setValue(text)
      await page.get(at('code-check')).trigger('click')
      return page.get(at('code-status')).text()
    }
    expect(await type(rulesCode(DEFAULT_RULES))).toBe(t('code.same'))
    expect(await type('1abc')).toBe(t('code.unreadable'))
    expect(await type('2' + rulesCode(DEFAULT_RULES).slice(1))).toBe(t('code.newer'))
    expect(page.find(at('code-apply')).exists()).toBe(false)
    expect(await type(rulesCode(PRESETS.taroknet))).toBe(t('code.changes'))
    expect(page.find(at('code-apply')).exists()).toBe(true)
  })
})

describe('criteria 15 and 16: the data in the settings', () => {
  const pick = async (page: VueWrapper, text: string) => {
    const input = page.get<HTMLInputElement>(at('import-file'))
    Object.defineProperty(input.element, 'files', { value: [new File([text], 'x.json')], configurable: true })
    await input.trigger('change')
    await wait()
    return page.get(at('import-status')).text()
  }

  it('an import adds only what is new, twice adds nothing, a foreign file changes nothing', async () => {
    const st = await finished()
    const session = (id: string): StoredSession => ({ id, status: 'finished', engineVersion: '1', level: 'rules', snapshot: st.snapshot, deal: 1, score: 0, savedAt: 1 })
    await sessions.keep(session('1'))
    const { page } = await open('#/nastavitve')
    const file = JSON.stringify(recordsFile([session('1'), session('2')], undefined, { appVersion: '1', engineVersion: '1', at: new Date() }))
    expect(await pick(page, file)).toBe(t('settings.importDone', { n: 1, all: 2 }))
    expect((await sessions.kept()).map((s) => s.id)).toEqual(['1', '2'])
    expect(await pick(page, file)).toBe(t('settings.importDone', { n: 0, all: 2 }))
    expect(await pick(page, '{"format":"drugo"}')).toBe(t('settings.importFailed'))
    expect(await sessions.kept()).toHaveLength(2)
  })

  it('"Izbriši vse podatke" asks, names what goes, and leaves the app as on the first start', async () => {
    const reload = vi.spyOn(window.location, 'reload').mockImplementation(() => {})
    const { game, page } = await open('#/nastavitve')
    await game.start('rules')
    await settle(game)
    await sessions.keep((await sessions.loadCurrent())!)
    useSettings().speed.value = 'pocasi'
    localStorage.setItem('tarok.lessons', '["x"]')
    localStorage.setItem('drugo', '1')
    await page.get(at('erase')).trigger('click')
    const text = page.get(at('erase-confirm')).text()
    for (const word of ['seje', 'večeri', 'oznake', 'nastavitve']) expect(text).toContain(word)
    await page.get(at('erase-no')).trigger('click')
    expect(await sessions.loadCurrent()).toBeDefined()
    await page.get(at('erase')).trigger('click')
    await page.get(at('erase-yes')).trigger('click')
    await wait(5)
    expect(await sessions.loadCurrent()).toBeUndefined()
    expect(await sessions.kept()).toEqual([])
    expect(Object.keys(localStorage).filter((k) => k.startsWith('tarok.'))).toEqual([])
    expect(localStorage.getItem('drugo'), 'not ours').toBe('1')
    expect(reload).toHaveBeenCalledOnce()
  })

  it('without a storage that works the settings and marks go all the same', async () => {
    const reload = vi.spyOn(window.location, 'reload').mockImplementation(() => {})
    const no = () => Promise.reject(new Error('private window'))
    setSessionStore({ probe: no, saveCurrent: no, loadCurrent: no, clearCurrent: no, keep: no, kept: no })
    const { game, page } = await open('#/nastavitve')
    expect(game.storage).toBe('off')
    localStorage.setItem('tarok.lessons', '["x"]')
    vi.stubGlobal('indexedDB', { open: () => { throw new Error('private window') } })
    await page.get(at('erase')).trigger('click')
    await page.get(at('erase-yes')).trigger('click')
    await wait(5)
    expect(localStorage.getItem('tarok.lessons')).toBeNull()
    expect(reload).toHaveBeenCalledOnce()
  })
})

it('the record of a finished deal gives the address it came from', async () => {
  expect(shareQuery(sharedOfRecord((await finished()).result!.record!)!)).toBe(QUERY)
})
