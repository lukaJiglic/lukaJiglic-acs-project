// @vitest-environment node
// Spec 028, criterion 13: every text is in docs/lessons/028-texts.md, and
// the app reads what that file says (scripts/lesson-texts.mjs).
import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
// @ts-expect-error: plain ES module without types
import * as texts from '../../scripts/lesson-texts.mjs'
import { RULE_CARDS } from '../../src/game/rule-cards'
import { LESSON_TEXTS } from '../../src/i18n/lesson-texts'
import { LESSON_TEXTS as LESSON_TEXTS_EN } from '../../src/i18n/lesson-texts-en'

const source = readFileSync(texts.SOURCE, 'utf8')

describe('criterion 13: one file for the corrections', () => {
  it('the generated file is that of the text file', () => {
    expect(texts.isFresh(source, readFileSync(texts.TARGET, 'utf8')), 'run: node scripts/lesson-texts.mjs').toBe(true)
    expect(texts.readTexts(source)).toEqual(LESSON_TEXTS)
  })

  it('so is the English one, with the same cards and lessons (spec 053)', () => {
    const { source, target } = texts.FILES[1]
    const english = readFileSync(source, 'utf8')
    expect(texts.isFresh(english, readFileSync(target, 'utf8'), '053-texts-en.md'), 'run: node scripts/lesson-texts.mjs').toBe(true)
    expect(texts.readTexts(english)).toEqual(LESSON_TEXTS_EN)
    expect(english.slice(0, english.indexOf('\n## '))).toContain('drafts')
    const names = (parts: typeof LESSON_TEXTS) => Object.values(parts).map((part) => Object.keys(part))
    expect(names(LESSON_TEXTS_EN)).toEqual(names(LESSON_TEXTS))
  })

  it('a corrected text makes it stale (planted change); line ends do not', () => {
    const target = readFileSync(texts.TARGET, 'utf8')
    expect(texts.isFresh(source.replace('- naslov: Klop', '- naslov: Klop!'), target)).toBe(false)
    expect(texts.isFresh(source.replace(/\r?\n/g, '\r\n'), target.replace(/\r?\n/g, '\r\n'))).toBe(true)
  })

  it('the note at the top says that the texts are drafts', () => {
    expect(source.slice(0, source.indexOf('\n## '))).toContain('osnutki')
  })

  it('the script and the app name the same eleven cards', () => {
    expect(texts.CARDS).toEqual([...RULE_CARDS])
  })
})

describe('the parser', () => {
  const parse = (...lines: string[]) => texts.parseTexts(lines.join('\n'))

  it('reads parts, sections, keys, notes and texts over more lines', () => {
    expect(parse('# Note', '- not: read', '', '## Kartice', '### klop', '> a note', '- naslov: Klop', '- stavek 1: Prvi: del', '  in drugi.', '', '## Lekcije', '### stetje', '- cilj: Štej.')).toEqual({
      Kartice: { klop: { naslov: 'Klop', 'stavek 1': 'Prvi: del in drugi.' } },
      Lekcije: { stetje: { cilj: 'Štej.' } },
    })
  })

  it.each([
    ['a key twice', ['## A', '### b', '- c: 1', '- c: 2'], /line 4: key "c" comes twice/],
    ['a section twice', ['## A', '### b', '- c: 1', '### b', '- c: 1'], /section "b" comes twice/],
    ['a part twice', ['## A', '## A'], /part "A" comes twice/],
    ['an empty text', ['## A', '### b', '- c:'], /"c": no text/],
    ['an empty section', ['## A', '### b'], /no texts/],
    ['a text outside a section', ['## A', '- c: 1'], /outside a section/],
    ['a line that is not a text', ['## A', '### b', '- c: 1', 'lost words'], /line 4: not read: lost words/],
    ['a key without a colon', ['## A', '### b', '- c 1'], /not read/],
  ])('refuses %s', (_, lines, why) => {
    expect(() => parse(...(lines as string[]))).toThrow(why as RegExp)
  })
})

describe('the part "Lekcije" (spec 028, criterion 3)', () => {
  const broken = (from: string, to: string) => {
    expect(source).toContain(from)
    return () => texts.readTexts(source.replace(from, to))
  }

  it('refuses a missing lesson and a missing text, and an unknown key', () => {
    expect(broken('### kje-je-kralj', '### kje-je-kralja')).toThrow(/"kje-je-kralja" is not known[\s\S]*"kje-je-kralj" is missing/)
    expect(broken('- odgovor 5:', '- odgovor 6:')).toThrow(/"stetje-tarokov": "odgovor 5" is missing[\s\S]*"odgovor 6" is not known/)
    expect(broken('- poanta:', '- povzetek:')).toThrow(/"poanta" is missing/)
    expect(() => texts.readTexts(source.slice(0, source.indexOf('## Lekcije')))).toThrow(/part "Lekcije" is missing/)
  })
})

describe('the part "Kartice"', () => {
  const broken = (from: string, to: string) => {
    expect(source).toContain(from)
    return () => texts.readTexts(source.replace(from, to))
  }

  it('refuses a missing card, title, sentence and variant, and an unknown key', () => {
    expect(broken('### valat', '### valta')).toThrow(/card "valat" is missing[\s\S]*"valta" is not known/)
    expect(broken('- naslov: Kontra\n', '')).toThrow(/"kontra": "naslov" is missing/)
    expect(broken('- stavek 1: Škis,', '- stavek 4: Škis,')).toThrow(/"stavek 4" is not known/)
    expect(broken('- stavek 2 [S28=a]:', '- stavek 2 [S28=b]  :')).toThrow(/comes twice/)
    expect(broken('- stavek 2 [S18=b]:', '- stavek 3 [S18=b]:')).toThrow(/0 texts under S18=b[\s\S]*2 texts under S18=b/)
    expect(broken('[S40=b]', '[S40=c]')).toThrow(/a letter that is not there/)
    expect(broken('[S40=b]', '[S24=b]')).toThrow(/cannot be changed/)
    expect(broken('Po teh pravilih radelcev ni.', '—')).toThrow(/"stavek 1" is empty under S32=c/)
    expect(() => texts.readTexts('## Lekcije\n')).toThrow(/part "Kartice" is missing/)
  })
})
