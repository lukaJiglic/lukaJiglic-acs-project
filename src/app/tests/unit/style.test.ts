// @vitest-environment node
// Spec 019 criteria 19 and 24 and spec 035 criterion 5 (which replaces 019's 20), through scripts/check-style.mjs.
import { describe, expect, it } from 'vitest'
// @ts-expect-error: plain ES module without types
import * as style from '../../scripts/check-style.mjs'

describe('criterion 19: colour literals only in the token file', () => {
  it('the app has none', () => {
    const problems: string[] = style.checkApp()
    expect(problems.filter((p) => p.includes('colour'))).toEqual([])
  })

  it('finds hex, rgb, hsl and named colours', () => {
    expect(style.colourProblems('a { color: #c4532a; }')).toHaveLength(1)
    expect(style.colourProblems('a { box-shadow: 0 0 1px rgba(0, 0, 0, .2); }')).toHaveLength(1)
    expect(style.colourProblems('a { color: hsl(10 50% 50%); }')).toHaveLength(1)
    expect(style.colourProblems('a { background: white; }')).toHaveLength(1)
    expect(style.colourProblems('a { color: var(--navy); }')).toEqual([])
    expect(style.templateColourProblems('<div style="color: #fff"></div>')).toHaveLength(1)
    expect(style.colourProblems('a { border: 1px solid red; }')).toHaveLength(1)
    expect(style.colourProblems('a { color: tomato; }')).toHaveLength(1)
    expect(style.colourProblems('a { color: var(--red); border-color: var(--line); }')).toEqual([])
    expect(style.templateColourProblems('<path fill="#c4532a" />')).toHaveLength(1)
    expect(style.templateColourProblems('<rect stroke="red" />')).toHaveLength(1)
    expect(style.templateColourProblems('<rect fill="url(#n)" stroke="none" />')).toEqual([])
  })
})

describe('spec 035 criterion 5: one family, five sizes, two weights', () => {
  it('the app keeps to them', () => {
    const problems: string[] = style.checkApp()
    expect(problems.filter((p) => /font/.test(p))).toEqual([])
  })

  it('only the token names a family (planted fault: a second family)', () => {
    expect(style.fontProblems("a { font-family: 'Lora', serif; }")).toHaveLength(1)
    expect(style.fontProblems('a { font-family: system-ui; }')).toHaveLength(1)
    expect(style.fontProblems("a { font: 700 var(--t-m) 'Atkinson Hyperlegible'; }")).toHaveLength(1)
    expect(style.fontProblems('a { font-family: var(--font); }')).toEqual([])
    expect(style.fontProblems('a { font: inherit; }')).toEqual([])
    expect(style.fontProblems('a { font: 700 var(--t-m) var(--font); }')).toEqual([])
    expect(style.fontProblems('a { font: 700 var(--t-m)/1.2 var(--font); }')).toEqual([])
  })

  it('a size outside the scale fails (planted fault)', () => {
    expect(style.fontProblems('a { font-size: 22px; }')).toHaveLength(1)
    expect(style.fontProblems('a { font-size: 1.2rem; }')).toHaveLength(1)
    expect(style.fontProblems('a { font: 700 18px var(--font); }')).toHaveLength(1)
    expect(style.fontProblems('a { font-size: var(--t-xl); }')).toEqual([])
    expect(style.fontProblems('a { font-size: inherit; }')).toEqual([])
  })

  it('a size in a template, a redefined token or an upper-case property fails (review of spec 035)', () => {
    expect(style.templateColourProblems('<p style="font-size: 12px">x</p>')).toHaveLength(1)
    expect(style.templateColourProblems(`<p :style="{ fontSize: '12px' }">x</p>`)).toHaveLength(1)
    expect(style.templateColourProblems('<text font-size="12">x</text>')).toHaveLength(1)
    expect(style.fontProblems('.x { --t-s: 11px; font-size: var(--t-s); }')).toHaveLength(1)
    expect(style.fontProblems('.x { --font: serif; }')).toHaveLength(1)
    expect(style.fontProblems('a { Font-Size: 12px; }')).toHaveLength(1)
    expect(style.templateColourProblems(`<p :style="{ left: x + 'px' }">x</p>`)).toEqual([])
  })

  it('a weight other than 400 or 700 fails', () => {
    expect(style.fontProblems('a { font-weight: 600; }')).toHaveLength(1)
    expect(style.fontProblems('a { font-weight: 300; }')).toHaveLength(1)
    expect(style.fontProblems('a { font-weight: 700; } b { font-weight: 400; } c { font-weight: normal; }')).toEqual([])
  })

  it('a colour literal in a component is still found (planted fault)', () => {
    const vue = '<template><p>x</p></template><style>p { color: #1b2a41; }</style>'
    expect(style.sfcParts(vue).styles.flatMap((s: string) => style.colourProblems(s))).toHaveLength(1)
  })
})

describe('criterion 24: every visible string from an i18n key', () => {
  it('the app has no text literal in a template', () => {
    const problems: string[] = style.checkApp()
    expect(problems.filter((p) => p.includes('text literal') || p.includes('static'))).toEqual([])
  })

  it('finds text and static text attributes, ignores t() calls', () => {
    expect(style.textProblems('<p>Igra</p>')).toHaveLength(1)
    expect(style.textProblems('<button aria-label="Nazaj"></button>')).toHaveLength(1)
    expect(style.textProblems('<p>{{ t("home.title") }}</p>')).toEqual([])
    expect(style.textProblems('<button :aria-label="t(\'nav.back\')">←</button>')).toEqual([])
    expect(style.textProblems('<span>·</span><span>12</span>')).toEqual([])
    expect(style.textProblems('<svg><path d="M0 0L1 1"/></svg>')).toEqual([])
    expect(style.textProblems('<svg><title>Karta</title></svg>')).toHaveLength(1)
  })

  it('finds string literals in mustaches and bound text attributes', () => {
    expect(style.textProblems("<p>{{ 'Nazaj' }}</p>")).toHaveLength(1)
    expect(style.textProblems("<p>{{ ok ? 'Na spletu' : t('net.offline') }}</p>")).toHaveLength(1)
    expect(style.textProblems(`<b :aria-label="'Nazaj'"></b>`)).toHaveLength(1)
    expect(style.textProblems(`<b :aria-label="t('nav.back')"></b>`)).toEqual([])
    expect(style.textProblems("<p>{{ t('a.b', { n: 3 }) }}</p>")).toEqual([])
    expect(style.textProblems(`<p v-if="a > b">{{ t('x') }}</p>`)).toEqual([])
  })

  it('takes tn(), the counted form of t(), as an i18n call', () => {
    expect(style.textProblems("<p>{{ tn('table.cardsLeft', n) }}</p>")).toEqual([])
    expect(style.textProblems(`<b :aria-label="tn('a.b', 2)"></b>`)).toEqual([])
    // Planted fault: another function does not pass its string.
    expect(style.textProblems("<p>{{ fmtn('Nazaj') }}</p>")).toHaveLength(1)
  })
})
