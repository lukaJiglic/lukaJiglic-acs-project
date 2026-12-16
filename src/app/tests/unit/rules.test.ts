// Spec 036 part 4, criteria 22 to 25: the rules store, the rules screen
// SC-07 and the rules line of the setup sheet. Written from the criteria
// before the code.
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import {
  DEFAULT_MODEL_RULES,
  DEFAULT_RULES,
  ENGINE_TOGGLES,
  GROUPS,
  PRESETS,
  PRESET_NAMES,
  ROWS,
  presetOf,
  rulesText,
  untrained,
  valuesOfText,
  type ModelRules,
} from '../../src/lib/rules'
import { useRulesStore, RULES_KEY } from '../../src/stores/rules'
import RulesView from '../../src/views/RulesView.vue'
import PlayView from '../../src/views/PlayView.vue'
import { useGameStore } from '../../src/stores/game'
import { setSessionStore, setSleep } from '../../src/stores/game'
import { idbStore } from '../../src/lib/storage'
import { disposeWorkers, inProcessClient, loadModule, modelFile, Picker } from './engine-helper'

let db = 0
beforeEach(() => {
  setActivePinia(createPinia())
  setSessionStore(idbStore(`rules-${++db}`))
  setSleep(async () => {})
})
afterEach(async () => {
  useGameStore().stop()
  await new Promise((r) => setTimeout(r, 0))
  disposeWorkers()
})

describe('the screen follows the engine', () => {
  it('has the engine toggles with their letters and Default, and its presets', () => {
    const catalog = JSON.parse(loadModule().rulesCatalog()) as {
      toggles: { id: string; letters: string; default: string }[]
      presets: Record<string, Record<string, string>>
    }
    expect(catalog.toggles.map((t) => t.id)).toEqual([...ENGINE_TOGGLES])
    for (const t of catalog.toggles) {
      expect(DEFAULT_RULES[t.id as keyof typeof DEFAULT_RULES]).toBe(t.default)
      expect(ROWS[t.id].options.map((o) => o.letter).join('')).toBe(t.letters)
    }
    expect(Object.keys(catalog.presets).sort()).toEqual([...PRESET_NAMES].sort())
    for (const name of PRESET_NAMES) expect(PRESETS[name]).toEqual(catalog.presets[name])
  })

  it('reads the text form back as the same rules', () => {
    for (const name of PRESET_NAMES) {
      const info = JSON.parse(loadModule().rulesInfo(rulesText(PRESETS[name]))) as { preset: string }
      expect(info.preset).toBe(name)
    }
  })

  it('lists no 3-player toggle and every other toggle of rule-switches.md once', () => {
    const ids = GROUPS.flatMap((g) => g.rows.map((r) => r.id))
    expect(new Set(ids).size).toBe(ids.length)
    for (const id of ['S36', 'S37', 'S38', 'S39', 'S7']) expect(ids).not.toContain(id)
    const expected = [...Array.from({ length: 35 }, (_, i) => `S${i + 1}`).filter((id) => id !== 'S7'), 'S40', 'S41']
    expect([...ids].sort()).toEqual([...expected].sort())
    expect(GROUPS.map((g) => g.id)).toEqual(['dealing', 'bidding', 'talon', 'announcements', 'play', 'scoring', 'session'])
  })
})

describe('criterion 25: the store', () => {
  it('a preset sets every toggle', () => {
    const rules = useRulesStore()
    for (const name of PRESET_NAMES) {
      rules.setPreset(name)
      expect(rules.values).toEqual(PRESETS[name])
      expect(rules.preset).toBe(name)
    }
  })

  it('a change gives "Po meri"; going back gives the preset again', () => {
    const rules = useRulesStore()
    rules.setPreset('pagat')
    rules.set('S25', 'b')
    expect(rules.preset).toBe('custom')
    expect(rules.label).toBe('Po meri')
    rules.set('S25', 'a')
    expect(rules.preset).toBe('pagat')
    expect(rules.label).toBe('pagat.com')
  })

  it('S32 c greys S33, with the reason', () => {
    const rules = useRulesStore()
    expect(rules.greyed('S33')).toBeNull()
    rules.set('S32', 'c')
    expect(rules.greyed('S33')).toContain('radelc')
    rules.set('S33', 'b')
    expect(rules.values.S33).toBe('a')
  })

  it('only the T0 toggles change, the switch with them (spec 037, criterion 18)', () => {
    const rules = useRulesStore()
    rules.set('S24', 'a')
    expect(rules.values).toEqual(DEFAULT_RULES)
    rules.set('S6', 'a')
    expect(rules.values).toEqual({ ...DEFAULT_RULES, S6: 'a' })
    rules.set('S6', 'b')
    expect(rules.preset).toBe('default')
    rules.set('S14', 'x')
    expect(rules.values.S14).toBe('a')
  })

  it('persists between visits', () => {
    useRulesStore().setPreset('taroknet')
    expect(JSON.parse(localStorage.getItem(RULES_KEY) ?? '{}')).toEqual(PRESETS.taroknet)
    setActivePinia(createPinia())
    expect(useRulesStore().preset).toBe('taroknet')
  })

  it('a stored value of another version falls back to the Default', () => {
    localStorage.setItem(RULES_KEY, JSON.stringify({ S14: 'z', S25: 'b', S6: 'c', S99: 'a' }))
    const rules = useRulesStore()
    expect(rules.values).toEqual({ ...DEFAULT_RULES, S25: 'b' })
  })
})

describe('criterion 22: the D98 note, read from the model', () => {
  it('a model trained on the Default only, as tarok-c1', () => {
    // Trained before spec 041: pagat ultimo was the side's, not the player's.
    expect(untrained(PRESETS.default, DEFAULT_MODEL_RULES)).toEqual(['S41'])
    // pagat.com: S28 a is a scoring value not trained, S40 b a play value
    // and S6 a the switch, both not measured.
    expect(untrained(PRESETS.pagat, DEFAULT_MODEL_RULES)).toEqual(['S6', 'S28', 'S40'])
  })

  it('tarok-c4 was trained with the rule inputs of spec 036', () => {
    const mod = loadModule()
    const net = new mod.NetModel(modelFile().bytes)
    const lists = JSON.parse(net.rules()) as ModelRules
    net.free()
    // Two rules stay new to it: the switch (S6 a) and the player's pagat ultimo (S41 b).
    const all = Object.fromEntries(Object.keys(DEFAULT_RULES).map((id) => [id, 'ab']))
    expect(lists.trained).toEqual({ ...all, S6: 'b', S32: 'abc', S41: 'a' })
    expect(lists.measured).toEqual({ ...DEFAULT_RULES, S14: 'ab', S18: 'ab', S40: 'ab', S41: 'a' })
    expect(untrained(PRESETS.default, lists)).toEqual(['S41'])
    expect(untrained(PRESETS.pagat, lists)).toEqual(['S6'])
    expect(untrained(PRESETS.majority, lists)).toEqual(['S6'])
    expect(untrained(PRESETS.taroknet, lists)).toEqual([])
  })

  it('a model trained on a value has no note for it', () => {
    const lists: ModelRules = {
      trained: { ...DEFAULT_RULES, S28: 'ab', S41: 'ab' },
      measured: { ...DEFAULT_RULES, S6: 'ab', S40: 'ab' },
    }
    expect(untrained(PRESETS.pagat, lists)).toEqual([])
    // A play value is read from "measured", not "trained".
    expect(untrained(PRESETS.pagat, { ...lists, measured: { ...DEFAULT_RULES } })).toEqual(['S6', 'S40'])
  })
})

describe('criterion 22: the screen', () => {
  it('has the preset picker, the groups, the T0 rows and the later ones', async () => {
    const w = mount(RulesView)
    expect(w.find('h1, [data-test=page-title]').exists() || w.text().includes('Pravila igre')).toBe(true)
    expect(w.findAll('[data-test^=preset-]').map((b) => b.text())).toEqual(['Default', 'pagat.com', 'Večina virov', 'Tarok.net'])
    await w.find('[data-test=preset-pagat]').trigger('click')
    expect(useRulesStore().preset).toBe('pagat')
    expect(w.find('[data-test=preset-pagat]').attributes('aria-pressed')).toBe('true')
    // A T0 row: its values can be picked.
    await w.find('[data-test=opt-S25-b]').trigger('click')
    expect(useRulesStore().values.S25).toBe('b')
    expect(w.find('[data-test=rules-preset]').text()).toContain('Po meri')
    // A later row: the value the app plays, and the tag.
    const s24 = w.find('[data-test=row-S24]')
    expect(s24.text()).toContain('še ni na voljo')
    expect(s24.text()).toContain('35 točk in ena karta')
    expect(s24.find('button').exists()).toBe(false)
    // The switch row (spec 037, criterion 18): on in pagat.com, it can be changed.
    const s6 = w.find('[data-test=row-S6]')
    expect(s6.text()).not.toContain('pride kmalu')
    expect(w.find('[data-test=opt-S6-a]').attributes('aria-pressed')).toBe('true')
    await w.find('[data-test=opt-S6-b]').trigger('click')
    expect(useRulesStore().values.S6).toBe('b')
    for (const [name, on] of [['default', 'false'], ['pagat', 'true'], ['majority', 'true'], ['taroknet', 'false']]) {
      await w.find(`[data-test=preset-${name}]`).trigger('click')
      expect(w.find('[data-test=opt-S6-a]').attributes('aria-pressed'), name).toBe(on)
    }
    for (const id of ['S36', 'S37', 'S38', 'S39']) expect(w.find(`[data-test=row-${id}]`).exists()).toBe(false)
    // The rule cards' slot (D101), filled by spec 028.
    expect(w.find('[data-test=rule-cards]').exists()).toBe(true)
  })

  it('greys S33 with its reason when S32 is c', async () => {
    const w = mount(RulesView)
    await w.find('[data-test=opt-S32-c]').trigger('click')
    const s33 = w.find('[data-test=row-S33]')
    expect(s33.text()).toContain('Brez radelcev')
    expect(s33.findAll('button').every((b) => b.attributes('disabled') !== undefined)).toBe(true)
  })

  it('shows the D98 note by the loaded model and each preset warning', async () => {
    const game = useGameStore()
    // Before the model loads there is no list to read, so no note.
    useRulesStore().setPreset('pagat')
    expect(mount(RulesView).findAll('[data-test=untrained]').length).toBe(0)
    useRulesStore().setPreset('default')
    game.model = { state: 'ready', name: 'tarok-c1', rules: DEFAULT_MODEL_RULES }
    const w = mount(RulesView)
    // The Default's pagat ultimo (S41 b, spec 041) came after tarok-c1.
    expect(w.findAll('[data-test=untrained]').length).toBe(1)
    expect(w.find('[data-test=row-S41] [data-test=untrained]').exists()).toBe(true)
    await w.find('[data-test=preset-pagat]').trigger('click')
    const notes = w.findAll('[data-test=untrained]')
    expect(notes.length).toBe(3)
    expect(notes[0].text()).toBe('agent ni učen s tem pravilom')
    expect(w.find('[data-test=row-S28] [data-test=untrained]').exists()).toBe(true)
    expect(w.find('[data-test=row-S6] [data-test=untrained]').exists()).toBe(true)
    // pagat.com's warning names what is not in the app; the switch is there.
    const warn = w.find('[data-test=rules-warning]')
    expect(warn.text()).toContain('prag za zmago')
    expect(warn.text()).not.toContain('barvni valat')
    // Majority's source is silent on S7, but S6 and S7 are one switch, on.
    await w.find('[data-test=preset-majority]').trigger('click')
    expect(w.find('[data-test=rules-warning]').text()).not.toContain('odprti berač')
    await w.find('[data-test=preset-default]').trigger('click')
    expect(w.find('[data-test=rules-warning]').exists()).toBe(false)
  })

  it('is read-only during a session and shows the session rules', () => {
    useRulesStore().setPreset('taroknet')
    const w = mount(RulesView, { props: { session: PRESETS.pagat } })
    expect(w.find('[data-test=rules-preset]').text()).toContain('pagat.com')
    expect(w.findAll('[data-test^=preset-]').length).toBe(0)
    expect(w.findAll('[data-test^=opt-]').every((b) => b.attributes('disabled') !== undefined)).toBe(true)
    expect(w.find('[data-test=read-only]').exists()).toBe(true)
    // The D98 note only for a session the agent plays.
    useGameStore().model = { state: 'ready', name: 'tarok-c1', rules: DEFAULT_MODEL_RULES }
    expect(mount(RulesView, { props: { session: PRESETS.pagat } }).findAll('[data-test=untrained]').length).toBe(0)
    expect(mount(RulesView, { props: { session: PRESETS.pagat, agent: true } }).findAll('[data-test=untrained]').length).toBe(3)
  })

  it('a greyed toggle carries no D98 note', async () => {
    useGameStore().model = { state: 'ready', name: 'tarok-c1', rules: DEFAULT_MODEL_RULES }
    const rules = useRulesStore()
    rules.set('S33', 'b')
    rules.set('S32', 'c')
    const w = mount(RulesView)
    expect(w.find('[data-test=row-S32] [data-test=untrained]').exists()).toBe(true)
    expect(w.find('[data-test=row-S33] [data-test=untrained]').exists()).toBe(false)
  })
})

describe('criteria 23 and 24: the setup sheet', () => {
  it('names the rules, says a change applies to the next session, and warns of the level lines', async () => {
    const w = mount(PlayView)
    expect(w.find('[data-test=rules-line]').text()).toBe('Default')
    expect(w.find('[data-test=rules-note]').text()).toContain('naslednj')
    expect(w.find('[data-test=levels-default]').exists()).toBe(false)
    useRulesStore().setPreset('pagat')
    await w.vm.$nextTick()
    expect(w.find('[data-test=rules-line]').text()).toBe('pagat.com')
    expect(w.find('[data-test=levels-default]').exists()).toBe(true)
    useRulesStore().set('S29', 'b')
    await w.vm.$nextTick()
    expect(w.find('[data-test=rules-line]').text()).toBe('Po meri')
  })
})

describe('presetOf and rulesText', () => {
  it('names a preset or "custom", and writes every toggle', () => {
    expect(presetOf({ ...DEFAULT_RULES })).toBe('default')
    expect(presetOf({ ...DEFAULT_RULES, S25: 'b' })).toBe('custom')
    expect(rulesText(DEFAULT_RULES)).toBe('S6=b,S14=a,S15=a,S18=a,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=a,S41=b')
    for (const name of PRESET_NAMES) expect(valuesOfText(rulesText(PRESETS[name]))).toEqual(PRESETS[name])
    // A session from before S41 keeps the side's pagat ultimo (spec 041,
    // criterion 5): an empty text and one without the switch.
    expect(valuesOfText('')).toEqual({ ...DEFAULT_RULES, S41: 'a' })
    expect(valuesOfText(rulesText(PRESETS.pagat).replace(',S41=a', ''))).toEqual(PRESETS.pagat)
    expect(valuesOfText(rulesText(DEFAULT_RULES).replace(',S41=b', ''))).toEqual({ ...DEFAULT_RULES, S41: 'a' })
  })
})

describe('spec 041: who writes pagat ultimo', () => {
  it('a choice stored before S41 keeps its preset; a set of the user’s own takes the Default’s rule', () => {
    const before = (values: Record<string, string>) => Object.fromEntries(Object.entries(values).filter(([id]) => id !== 'S41'))
    for (const name of PRESET_NAMES) {
      localStorage.setItem(RULES_KEY, JSON.stringify(before(PRESETS[name])))
      setActivePinia(createPinia())
      expect(useRulesStore().preset).toBe(name)
    }
    localStorage.setItem(RULES_KEY, JSON.stringify(before({ ...DEFAULT_RULES, S25: 'b' })))
    setActivePinia(createPinia())
    expect(useRulesStore().values).toEqual({ ...DEFAULT_RULES, S25: 'b' })
  })

  it('the screen says who writes it, and the row of S16 follows', async () => {
    const w = mount(RulesView)
    const row = w.find('[data-test=row-S41]')
    expect(row.text()).toContain('pagat ultimo')
    expect(w.find('[data-test=opt-S41-b]').attributes('aria-pressed')).toBe('true')
    expect(w.find('[data-test=opt-S41-b]').text()).toBe('samo, kdor ga je igral')
    expect(w.find('[data-test=row-S16]').text()).toContain('V aplikaciji velja: samo imetnik pagata.')
    await w.find('[data-test=opt-S41-a]').trigger('click')
    expect(useRulesStore().values.S41).toBe('a')
    expect(w.find('[data-test=row-S16]').text()).toContain('V aplikaciji velja: vsa stran')
  })
})

describe('criteria 21 and 23: a session in the app keeps its rules', () => {
  async function settle(game: ReturnType<typeof useGameStore>) {
    for (let i = 0; i < 4000 && (game.busy || (game.live && !game.live.isOver && game.live.toAct !== 0) || game.pause); i++) {
      if (game.pause) game.clearPause()
      await new Promise((r) => setTimeout(r, 0))
    }
  }

  it('the setup starts the session under the chosen rules; the record of the deal holds them', async () => {
    const game = useGameStore()
    const { client, worker } = inProcessClient()
    game.connect(client)
    await game.hello()
    await game.init()
    useRulesStore().setPreset('pagat')
    const w = mount(PlayView)
    await w.find('[data-test=start]').trigger('click')
    for (let i = 0; i < 2000 && !game.live; i++) await new Promise((r) => setTimeout(r, 0))
    await settle(game)
    expect(worker.sent.find((r) => r.kind === 'start')).toMatchObject({ rules: rulesText(PRESETS.pagat) })
    expect(game.live!.info.rules?.preset).toBe('pagat')
    expect(JSON.parse(game.live!.snapshot).rules).toBe(rulesText(PRESETS.pagat))
    // A change now applies to the next session only.
    useRulesStore().setPreset('taroknet')
    const pick = new Picker(36n)
    for (let k = 0; k < 200 && !game.live!.isOver; k++) {
      const legal = game.live!.legal
      await game.act([legal[pick.index(legal.length)]])
      await settle(game)
    }
    expect(game.live!.isOver).toBe(true)
    expect(game.live!.info.rules?.preset).toBe('pagat')
    const record = JSON.parse(game.live!.result!.record) as { preset: string; toggles: Record<string, string> }
    expect(record.preset).toBe('pagat')
    expect(record.toggles.S40).toBe('b')
    // A fresh page reads the stored session's rules for the read-only SC-07.
    await game.save()
    setActivePinia(createPinia())
    const again = useGameStore()
    again.connect(client)
    await again.init()
    expect(valuesOfText(again.resumable?.rules ?? '')).toEqual(PRESETS.pagat)
  })
})
