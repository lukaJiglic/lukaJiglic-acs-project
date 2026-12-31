// Spec 053, criteria 1, 2, 4 and 7: the English texts stand beside the
// Slovenian ones, the number forms, the switch and "Slovar".
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import { inPoints, percent } from '../../src/explain/clauses'
import { cardLabel } from '../../src/game/cards'
import { RULE_CARDS, ruleCard } from '../../src/game/rule-cards'
import { decimal, shownDate, thousands } from '../../src/game/strength'
import { countForm, language, t, tn, type Key } from '../../src/i18n'
import { en } from '../../src/i18n/en'
import { groupTitle, greyedText, optionText, presetLabel, rowLine, rowName } from '../../src/i18n/rules'
import { GROUPS_EN, PRESETS_EN, ROWS_EN } from '../../src/i18n/rules-en'
import { sl } from '../../src/i18n/sl'
import { GLOSSARY } from '../../src/lib/glossary'
import { followLanguage, languageIn, takeLanguage } from '../../src/lib/language'
import { LESSONS, lessonText, stepsOf } from '../../src/lib/lessons'
import { DEFAULT_RULES, GROUPS, PRESET_LABELS, ROWS } from '../../src/lib/rules'
import { useSettings } from '../../src/lib/settings'
import GlossaryView from '../../src/views/GlossaryView.vue'
import SettingsView from '../../src/views/SettingsView.vue'
import { slovenianIn } from './slovenian'

const keys = Object.keys(sl) as Key[]
/** Terms, and the words that both languages share. */
const SHARED = new Set('tarok trener solo tri dve ena klop berač brez odprti barvni valat trula kralji kralj ultimo pagat škis mond kontra re sub mort radelc radelci talon agent partner model'.split(' '))
const params = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort()

beforeEach(() => {
  localStorage.clear()
  setActivePinia(createPinia())
})
afterEach(() => (language.value = 'sl'))

describe('the English texts (criterion 1)', () => {
  it('hold every key, with the same parameters, and nothing else', () => {
    expect(Object.keys(en).sort()).toEqual([...keys].sort())
    const other = keys.filter((k) => [...new Set(params(en[k]))].join() !== [...new Set(params(sl[k]))].join())
    expect(other).toEqual([])
    expect(keys.filter((k) => !en[k].trim())).toEqual([])
  })

  it('have no Slovenian word but the terms', () => {
    const own = new Set<string>(GLOSSARY.flatMap((g) => g.terms.map((id) => `term.${id}`)))
    const texts = keys.filter((k) => !own.has(k) && k !== 'language.sl').map((k) => [k, slovenianIn(en[k])])
    expect(texts.filter(([, words]) => words.length)).toEqual([])
  })

  it('are not the Slovenian ones, but for terms, names and signs', () => {
    // A text without č, š or ž that was left as it is would pass the test above.
    const words = (text: string) => text.replace(/\{\w+\}/g, '').toLowerCase().match(/\p{L}{2,}/gu) ?? []
    const same = keys.filter((k) => en[k] === sl[k] && !/^(term|language)\./.test(k) && words(en[k]).some((w) => !SHARED.has(w)))
    expect(same).toEqual([])
  })

  it('the clauses of the search and of the points rule are sentences', () => {
    language.value = 'en'
    for (const k of ['explain.T10', 'explain.T10.likely', 'explain.T10.guess', 'explain.T11.mate', 'explain.T11.opponent'] as const) {
      expect(t(k, { action: cardLabel(29), n: 100, pool: 400, better: 60, worse: 20 })).toMatch(/^The network alone would play king of hearts\. /)
    }
    expect(t('explain.T12', { action: 'packet 2', n: 256, better: 60, worse: 20 })).toMatch(/^The network alone would choose packet 2\. /)
  })

  it('a text of the rules screen for every group, row and option', () => {
    expect(Object.keys(GROUPS_EN).sort()).toEqual(GROUPS.map((g) => g.id).sort())
    expect(Object.keys(PRESETS_EN).sort()).toEqual(Object.keys(PRESET_LABELS).sort())
    expect(Object.keys(ROWS_EN).sort()).toEqual(Object.keys(ROWS).sort())
    for (const row of Object.values(ROWS)) {
      expect(Object.keys(ROWS_EN[row.id].options), row.id).toEqual(row.options.map((o) => o.letter))
    }
    const all = [...Object.values(GROUPS_EN), ...Object.values(PRESETS_EN), ...Object.values(ROWS_EN).flatMap((r) => [r.name, r.line, ...Object.values(r.options)])]
    expect(all.flatMap(slovenianIn)).toEqual([])
  })

  it('the rules screen, the rule cards and the lessons speak the chosen language', () => {
    const [group, row] = [GROUPS[0], ROWS.S18]
    const said = () => [groupTitle(group), rowName(row), rowLine(row), optionText('S18', 'b'), presetLabel('custom'), greyedText('S33', { ...DEFAULT_RULES, S32: 'c' })]
    const slovenian = said()
    language.value = 'en'
    expect(said()).toEqual([GROUPS_EN[group.id], ROWS_EN.S18.name, ROWS_EN.S18.line, ROWS_EN.S18.options.b, PRESETS_EN.custom, 'Without radelci this rule does not apply.'])
    expect(said().filter((x, i) => x === slovenian[i])).toEqual([])
    expect(greyedText('S33', DEFAULT_RULES)).toBeNull()
    for (const id of RULE_CARDS) {
      const { title, sentences } = ruleCard(id, DEFAULT_RULES)
      expect([title, ...sentences].flatMap(slovenianIn), id).toEqual([])
      expect(sentences.length).toBeGreaterThanOrEqual(2)
    }
    for (const l of LESSONS) {
      const all = ['naslov', 'opis', 'poanta', ...stepsOf(l).flatMap((s) => [`vprašanje ${s.n}`, `odgovor ${s.n}`])].map((k) => lessonText(l.id, k))
      expect(all.every(Boolean), l.id).toBe(true)
      expect(all.flatMap(slovenianIn), l.id).toEqual([])
    }
  })
})

describe('the number forms (criterion 2)', () => {
  it('Slovenian: 1, 2, 3 and 4, then the rest, by the last two digits', () => {
    expect([1, 2, 3, 4, 5, 11, 101, 102].map(countForm)).toEqual(['one', 'two', 'few', 'few', 'many', 'many', 'one', 'two'])
    expect([1, 2, 3, 5].map(inPoints)).toEqual(['+1 točka', '+2 točki', '+3 točke', '+5 točk'])
  })

  it('English: one, and more', () => {
    language.value = 'en'
    expect([1, -1, 0, 2, 5, 11, 101].map(countForm)).toEqual(['one', 'one', 'many', 'many', 'many', 'many', 'many'])
    expect([1, 2, 3, 101].map(inPoints)).toEqual(['+1 point', '+2 points', '+3 points', '+101 points'])
    expect(tn('table.tricksTaken', 1)).toBe('1 trick')
    expect(tn('table.discard', 3)).toBe('Discard 3 cards.')
  })

  it('numbers, dates and shares are written as in the language', () => {
    const said = () => [decimal(-3.5), decimal(2, true), thousands(10000), shownDate('2026-12-05'), shownDate('2027-01-11'), percent(0.72), percent(0.999), percent(0.001)]
    expect(said()).toEqual(['−3,5', '+2,0', '10.000', '5. 12. 2026', '11. 1. 2027', '72 %', '> 99 %', '< 1 %'])
    language.value = 'en'
    expect(said()).toEqual(['−3.5', '+2.0', '10,000', '5 Dec 2026', '11 Jan 2027', '72%', '> 99%', '< 1%'])
  })

  it('the cards', () => {
    language.value = 'en'
    expect([0, 21, 29].map(cardLabel)).toEqual(['tarok I', 'škis', 'king of hearts'])
  })
})

describe('the switch (criterion 4)', () => {
  const at = (rest: string) => `https://x.test/app/${rest}`

  it('reads `?jezik=en` before the hash and in it, and takes it out of the address', () => {
    expect(languageIn(at(''))).toEqual({ asked: null, rest: at('') })
    expect(languageIn(at('?jezik=en'))).toEqual({ asked: 'en', rest: at('') })
    expect(languageIn(at('?a=1&jezik=en#/pravila'))).toEqual({ asked: 'en', rest: at('?a=1#/pravila') })
    expect(languageIn(at('#/pravila?koda=1ab&jezik=en'))).toEqual({ asked: 'en', rest: at('#/pravila?koda=1ab') })
    expect(languageIn(at('#/stopnje?jezik=sl'))).toEqual({ asked: 'sl', rest: at('#/stopnje') })
    expect(languageIn(at('?jezik=de')).asked).toBeNull()
  })

  it('an asked language becomes the setting', () => {
    history.replaceState(null, '', '/?jezik=en#/nastavitve')
    takeLanguage()
    expect(useSettings().language.value).toBe('en')
    expect(location.href).not.toContain('jezik')
    expect(location.hash).toBe('#/nastavitve')
    history.replaceState(null, '', '/')
  })

  it('works at once, is remembered, and `<html lang>` follows', async () => {
    followLanguage()
    expect(document.documentElement.lang).toBe('sl')
    const page = mount(SettingsView)
    expect(page.text()).toContain(sl['settings.speed'])
    await page.get('[data-test=language-en]').trigger('click')
    await nextTick()
    expect(document.documentElement.lang).toBe('en')
    expect(page.text()).toContain(en['settings.speed'])
    expect(page.text()).not.toContain(sl['settings.speed'])
    expect(page.get('[data-test=language-en]').attributes('aria-pressed')).toBe('true')
    expect(JSON.parse(localStorage.getItem('tarok.settings')!).language).toBe('en')
    expect(t('nav.back')).toBe('Back')
    await page.get('[data-test=language-sl]').trigger('click')
    expect(document.documentElement.lang).toBe('sl')
    page.unmount()
  })
})

describe('"Slovar" (criterion 7)', () => {
  it('lists the terms, a sentence each, in both languages', async () => {
    const page = mount(GlossaryView)
    for (const l of ['sl', 'en'] as const) {
      language.value = l
      await nextTick()
      for (const id of GLOSSARY.flatMap((g) => g.terms)) {
        const row = page.get(`[data-test=term-${id}]`)
        // The term itself is Slovenian in both.
        expect(row.get('dt').text()).toBe(sl[`term.${id}`])
        expect(row.get('dt').attributes('lang')).toBe('sl')
        expect(row.get('dd').text()).toBe((l === 'en' ? en : sl)[`term.${id}.text`])
        expect(row.get('dd').text()).toMatch(/\.$/)
      }
    }
    page.unmount()
  })
})
