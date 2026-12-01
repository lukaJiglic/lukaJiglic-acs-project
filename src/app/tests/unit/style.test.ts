// @vitest-environment node
// Criteria 19, 20 and 24, through scripts/check-style.mjs.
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
    expect(style.colourProblems('a { color: var(--clay); }')).toEqual([])
    expect(style.templateColourProblems('<div style="color: #fff"></div>')).toHaveLength(1)
    expect(style.colourProblems('a { border: 1px solid red; }')).toHaveLength(1)
    expect(style.colourProblems('a { color: tomato; }')).toHaveLength(1)
    expect(style.colourProblems('a { color: var(--fired-clay); border-color: var(--ink-20); }')).toEqual([])
    expect(style.templateColourProblems('<path fill="#c4532a" />')).toHaveLength(1)
    expect(style.templateColourProblems('<rect stroke="red" />')).toHaveLength(1)
    expect(style.templateColourProblems('<rect fill="url(#n)" stroke="none" />')).toEqual([])
  })
})

describe('criterion 20: no sans-serif family', () => {
  it('the app has none', () => {
    const problems: string[] = style.checkApp()
    expect(problems.filter((p) => p.includes('sans-serif'))).toEqual([])
  })

  it('finds sans-serif families', () => {
    expect(style.sansProblems("font-family: 'Lora', sans-serif;")).toHaveLength(1)
    expect(style.sansProblems('font-family: system-ui;')).toHaveLength(1)
    expect(style.sansProblems("font-family: 'Lora', Georgia, serif;")).toEqual([])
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
})
