// The texts of the rule cards and the lessons (spec 028, criterion 13).
// The user corrects them in docs/lessons/028-texts.md; the app reads the
// file this script writes from it, src/i18n/lesson-texts.ts. The English
// ones go from 053-texts-en.md to lesson-texts-en.ts the same way (spec 053).
//
// Run from src/app:  node scripts/lesson-texts.mjs          writes the file
//                    node scripts/lesson-texts.mjs --check  exits 1 if it is stale
// tests/unit/lesson-texts.test.ts runs the check.
//
// The format. Everything before the first "## " is a note to the reader.
//
//   ## Part                    a part: "Kartice", later "Lekcije"
//   ### section                a section of the part
//   > words                    a note, left out of the app
//   - key: text                one text; the key ends at the first ": "
//     more text                an indented line goes on with the text above
//
// Any other line in a part is an error, so a slip of the hand cannot drop a
// text silently. So are: a part, a section or a key that comes twice, a text
// or a section that is empty, a key outside a section.
//
// The result is { part: { section: { key: text } } }. The parser knows
// nothing about the parts. What a part must hold is in CHECKS: one function
// per part, which gives a list of problems. A part without one is only
// parsed. Every name in CHECKS must be in the file.
//
// Keys of "Lekcije", a section per file in src/lessons: "naslov", "opis" (the
// line in the hub), "vprašanje n" and "odgovor n" for each step, "poanta".
//
// Keys of "Kartice": "naslov" and "stavek 1" to "stavek 3". A key may end in
// a condition on the rules, "stavek 2 [S32=ab, S33=a]": S32 is a or b, and
// S33 is a. For every setting of the rules exactly one variant of a sentence
// must hold. The text "—" stands for "no sentence here"; sentences 1 and 2
// must be there under every setting.
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { basename, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { ROWS } from '../src/lib/rules.ts'

const APP = fileURLToPath(new URL('..', import.meta.url))
export const SOURCE = join(APP, '..', '..', 'docs', 'lessons', '028-texts.md')
/** The lesson files; each has a section of its id in the part "Lekcije". */
export const LESSONS = join(APP, 'src', 'lessons')
export const TARGET = join(APP, 'src', 'i18n', 'lesson-texts.ts')
/** Slovenian, then English (spec 053). */
export const FILES = [
  { source: SOURCE, target: TARGET },
  { source: join(APP, '..', '..', 'docs', 'lessons', '053-texts-en.md'), target: join(APP, 'src', 'i18n', 'lesson-texts-en.ts') },
]

/** The eleven cards of D101, in the order of the trigger table in the spec. */
export const CARDS = [
  'klop', 'berac', 'kralj-v-talonu', 'ostanek-talona', 'kontra', 'trula-v-stihu', 'mondfang', 'kralj-ultimo',
  'pagat-ultimo', 'valat', 'radelc',
]
export const NO_SENTENCE = '—'

const fail = (problems) => {
  if (problems.length) throw new Error(problems.join('\n'))
}

/** The parts of the text file. Throws with every problem found, by line. */
export function parseTexts(source) {
  const problems = []
  const parts = {}
  let partName = ''
  let sectionName = ''
  let part = null
  let section = null
  let key = null
  const has = (o, k) => Object.prototype.hasOwnProperty.call(o, k)
  const lines = source.replace(/^\uFEFF/, '').split(/\r?\n/)
  lines.forEach((raw, i) => {
    const bad = (why) => problems.push(`line ${i + 1}: ${why}`)
    const line = raw.trimEnd()
    let m
    if ((m = line.match(/^## +(.+)$/))) {
      partName = m[1]
      if (has(parts, partName)) bad(`part "${partName}" comes twice`)
      part = parts[partName] = {}
      section = key = null
    } else if (!part) {
      return
    } else if ((m = line.match(/^### +(.+)$/))) {
      sectionName = m[1]
      if (has(part, sectionName)) bad(`section "${sectionName}" comes twice in "${partName}"`)
      section = part[sectionName] = {}
      key = null
    } else if (line === '' || line.startsWith('>')) {
      key = null
    } else if ((m = line.match(/^- ([^:]+?)\s*:(?:\s+(.*))?$/))) {
      if (!section) return bad('a text outside a section')
      key = m[1]
      if (has(section, key)) bad(`key "${key}" comes twice in "${sectionName}"`)
      section[key] = (m[2] ?? '').trim()
    } else if (/^\s+\S/.test(line) && key !== null) {
      section[key] = `${section[key]} ${line.trim()}`.trim()
    } else {
      bad(`not read: ${line}`)
    }
  })
  for (const [p, sections] of Object.entries(parts)) {
    for (const [s, texts] of Object.entries(sections)) {
      if (Object.keys(texts).length === 0) problems.push(`"${p}" / "${s}": no texts`)
      for (const [k, text] of Object.entries(texts)) if (!text) problems.push(`"${p}" / "${s}" / "${k}": no text`)
    }
  }
  fail(problems)
  return parts
}

/** Every setting of the toggles, as { S28: 'a', … }. */
function settings(toggles) {
  return toggles.reduce(
    (list, id) => list.flatMap((s) => ROWS[id].options.map((o) => ({ ...s, [id]: o.letter }))),
    [{}],
  )
}

/** What is missing or wrong in the part "Kartice". */
export function cardProblems(part) {
  const problems = []
  for (const id of CARDS) if (!part[id]) problems.push(`card "${id}" is missing`)
  for (const id of Object.keys(part)) if (!CARDS.includes(id)) problems.push(`card "${id}" is not known`)
  for (const [id, texts] of Object.entries(part)) {
    const before = problems.length
    if (!texts.naslov) problems.push(`card "${id}": "naslov" is missing`)
    const variants = { 1: [], 2: [], 3: [] }
    for (const [key, text] of Object.entries(texts)) {
      if (key === 'naslov') continue
      const m = key.match(/^stavek ([123])(?: \[(S\d+=[a-z]+(?:, S\d+=[a-z]+)*)\])?$/)
      if (!m) {
        problems.push(`card "${id}": key "${key}" is not known`)
        continue
      }
      const when = (m[2] ?? '').split(', ').filter(Boolean).map((c) => c.split('='))
      for (const [toggle, letters] of when) {
        const row = ROWS[toggle]
        if (row?.kind !== 't0') problems.push(`card "${id}": "${key}" names a rule that cannot be changed`)
        else if ([...letters].some((l) => !row.options.some((o) => o.letter === l))) problems.push(`card "${id}": "${key}" names a letter that is not there`)
      }
      variants[m[1]].push({ when, text })
    }
    if (problems.length > before) continue
    for (const [n, list] of Object.entries(variants)) {
      if (list.length === 0) {
        if (n !== '3') problems.push(`card "${id}": "stavek ${n}" is missing`)
        continue
      }
      const toggles = [...new Set(list.flatMap((v) => v.when.map(([toggle]) => toggle)))]
      for (const s of settings(toggles)) {
        const hold = list.filter((v) => v.when.every(([toggle, letters]) => letters.includes(s[toggle])))
        const at = Object.entries(s).map(([k, v]) => `${k}=${v}`).join(', ')
        if (hold.length !== 1) problems.push(`card "${id}": "stavek ${n}" has ${hold.length} texts under ${at || 'every rule'}`)
        else if (n !== '3' && hold[0].text === NO_SENTENCE) problems.push(`card "${id}": "stavek ${n}" is empty under ${at || 'every rule'}`)
      }
    }
  }
  return problems
}

/** The lessons, by id, each with its number of steps. */
function lessonSteps() {
  const files = readdirSync(LESSONS).filter((f) => f.endsWith('.json')).map((f) => JSON.parse(readFileSync(join(LESSONS, f), 'utf8')))
  return Object.fromEntries(files.map((l) => [l.id, l.deals.reduce((n, d) => n + d.steps.length, 0)]))
}

/** What is missing or wrong in the part "Lekcije" (criterion 3). */
export function lessonProblems(part, lessons = lessonSteps()) {
  const problems = []
  for (const id of Object.keys(part)) if (!Object.hasOwn(lessons, id)) problems.push(`lesson "${id}" is not known`)
  for (const [id, steps] of Object.entries(lessons)) {
    if (!part[id]) {
      problems.push(`lesson "${id}" is missing`)
      continue
    }
    const numbers = Array.from({ length: steps }, (_, i) => i + 1)
    const keys = ['naslov', 'opis', ...numbers.flatMap((n) => [`vprašanje ${n}`, `odgovor ${n}`]), 'poanta']
    for (const key of keys) if (!part[id][key]) problems.push(`lesson "${id}": "${key}" is missing`)
    for (const key of Object.keys(part[id])) if (!keys.includes(key)) problems.push(`lesson "${id}": key "${key}" is not known`)
  }
  return problems
}

/** What each part must hold. */
export const CHECKS = { Kartice: cardProblems, Lekcije: lessonProblems }

/** The parts, parsed and checked. */
export function readTexts(source) {
  const parts = parseTexts(source)
  const problems = []
  for (const [name, check] of Object.entries(CHECKS)) {
    if (!parts[name]) problems.push(`part "${name}" is missing`)
    else problems.push(...check(parts[name]))
  }
  fail(problems)
  return parts
}

/** The generated file. */
export function generate(source, name = basename(SOURCE)) {
  return [
    `// Generated by scripts/lesson-texts.mjs from docs/lessons/${name}.`,
    '// Do not edit: correct the text there and run the script again.',
    '',
    '/** Part, section, key, text. */',
    `export const LESSON_TEXTS: Record<string, Record<string, Record<string, string>>> = ${JSON.stringify(readTexts(source), null, 2)}`,
    '',
  ].join('\n')
}

/** Is the generated file that of the text file? Line ends do not count. */
export function isFresh(source, target, name = basename(SOURCE)) {
  return generate(source, name) === target.replace(/\r\n/g, '\n')
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  try {
    for (const { source: from, target: to } of FILES) {
      const [source, name] = [readFileSync(from, 'utf8'), basename(from)]
      if (process.argv.includes('--check')) {
        let target = ''
        try {
          target = readFileSync(to, 'utf8')
        } catch {
          // No file yet: stale.
        }
        const fresh = isFresh(source, target, name)
        console.log(fresh ? `${name}: OK` : `${name}: stale. Run: node scripts/lesson-texts.mjs`)
        if (!fresh) process.exitCode = 1
      } else {
        writeFileSync(to, generate(source, name))
        console.log(`${name}: written to ${to}`)
      }
    }
  } catch (err) {
    console.error(err.message)
    process.exitCode = 1
  }
}
