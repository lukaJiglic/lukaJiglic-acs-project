// Style checks of spec 019, criteria 19, 20 and 24.
//
//   19: no colour literal in a .vue or .css file outside the token file.
//   20: no sans-serif family in any stylesheet (nor in index.html).
//   24: no text literal in a template outside the i18n calls.
//
// Run from src/app:  node scripts/check-style.mjs
// Exit code 1 when a problem is found. The functions are also used by
// tests/unit/style.test.ts on good and bad samples. ESLint's
// vue/no-bare-strings-in-template is a second net for criterion 24.
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const APP = fileURLToPath(new URL('..', import.meta.url))
export const TOKEN_FILE = 'src/styles/tokens.css'

const NAMED = [
  'white', 'black', 'red', 'green', 'blue', 'gray', 'grey', 'yellow', 'orange', 'purple', 'brown',
  'pink', 'silver', 'gold', 'tomato', 'navy', 'teal', 'olive', 'maroon', 'lime', 'aqua', 'fuchsia',
  'beige', 'ivory', 'tan', 'khaki', 'crimson', 'coral', 'salmon', 'wheat', 'linen',
].join('|')
const COLOUR = [/#[0-9a-fA-F]{3,8}\b/, /\b(?:rgb|rgba|hsl|hsla|hwb|lab|lch|oklab|oklch|color)\(/]
// A named colour anywhere in a declaration value.
const NAMED_IN_VALUE = new RegExp(`:[^;{}]*?(?<![-\\w])(?:${NAMED})(?![-\\w])`, 'i')
const SANS = /sans-serif|system-ui|-apple-system|\bArial\b|Helvetica|\bRoboto\b|Segoe UI|\bInter\b/i
const TEXT_ATTRS = ['aria-label', 'title', 'placeholder', 'alt', 'label', 'aria-description', 'aria-valuetext']
const COLOUR_ATTRS = ['fill', 'stroke', 'stop-color', 'color', 'flood-color', 'lighting-color']
// A tag, quotes respected, so that `v-if="a > b"` stays one tag.
const TAG = /<(?:[^>"']|"[^"]*"|'[^']*')*>/g
// A quoted string inside an expression.
const STRING = /'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*"|`(?:[^`\\]|\\.)*`/g

/** The parts of a .vue file a check reads. */
export function sfcParts(src) {
  const styles = [...src.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1])
  const open = src.search(/<template\b[^>]*>/)
  const close = src.lastIndexOf('</template>')
  let template = ''
  if (open >= 0 && close > open) {
    template = src.slice(src.indexOf('>', open) + 1, close)
  }
  return { styles, template }
}

/** Criterion 19: colour literals in CSS text (a <style> block or a .css file). */
export function colourProblems(css) {
  const out = []
  const body = css.replace(/\/\*[\s\S]*?\*\//g, '').replace(/var\(--[\w-]+\)/g, 'var()')
  body.split('\n').forEach((line, i) => {
    if (COLOUR.some((re) => re.test(line)) || NAMED_IN_VALUE.test(line)) {
      out.push(`line ${i + 1}: colour literal: ${line.trim()}`)
    }
  })
  return out
}

/** Criterion 19 in a template: inline styles and SVG colour attributes. */
export function templateColourProblems(template) {
  const out = []
  for (const m of template.matchAll(/\s:?style="([^"]*)"/g)) {
    const css = m[1].includes(':') ? m[1] : `x: ${m[1]}`
    if (colourProblems(css).length) out.push(`inline style colour: ${m[1]}`)
  }
  for (const attr of COLOUR_ATTRS) {
    const re = new RegExp(`(?<![:@\\w-])${attr}="([^"]*)"`, 'g')
    for (const m of template.matchAll(re)) {
      const v = m[1].trim()
      if (v && !/^(none|currentColor|transparent|inherit|url\(.*\))$/i.test(v)) out.push(`${attr} colour: ${v}`)
    }
  }
  return out
}

/** Criterion 20. */
export function sansProblems(text) {
  return text
    .split('\n')
    .map((line, i) => (SANS.test(line) ? `line ${i + 1}: sans-serif family: ${line.trim()}` : null))
    .filter(Boolean)
}

/** Quoted strings with a letter in an expression, leaving out the key of each t('…'). */
function literals(expr) {
  const out = []
  for (const m of expr.matchAll(STRING)) {
    const before = expr.slice(0, m.index)
    const isKey = /\bt\(\s*$/.test(before)
    if (!isKey && /\p{L}/u.test(m[0].slice(1, -1))) out.push(m[0])
  }
  return out
}

/** Criterion 24: visible text in a template that does not come from t(). */
export function textProblems(template) {
  const out = []
  let t = template.replace(/<!--[\s\S]*?-->/g, '')
  for (const attr of TEXT_ATTRS) {
    // Static text attributes: aria-label="..." is visible (or read aloud) text.
    const re = new RegExp(`(?<![:@\\w-])${attr}="([^"]*)"`, 'g')
    for (const m of t.matchAll(re)) {
      if (/\p{L}/u.test(m[1])) out.push(`static ${attr}: "${m[1]}"`)
    }
    // Bound text attributes: a string literal in the expression.
    const bound = new RegExp(`(?:v-bind)?:${attr}="([^"]*)"`, 'g')
    for (const m of t.matchAll(bound)) {
      for (const lit of literals(m[1])) out.push(`string in :${attr}: ${lit}`)
    }
  }
  // Mustaches: only t('key') may hold a string.
  for (const m of t.matchAll(/\{\{([\s\S]*?)\}\}/g)) {
    for (const lit of literals(m[1])) out.push(`string in {{ }}: ${lit}`)
  }
  // Inline <svg> content is drawing, not text, unless it holds <text> or <title>.
  t = t.replace(/<svg\b[\s\S]*?<\/svg>/g, (svg) => (/<(text|title)\b/.test(svg) ? svg : ''))
  t = t.replace(/\{\{[\s\S]*?\}\}/g, ' ')
  t = t.replace(TAG, ' ')
  for (const chunk of t.split(/\s{2,}|\n/)) {
    const s = chunk.trim()
    if (s && /\p{L}/u.test(s)) out.push(`text literal: "${s}"`)
  }
  return out
}

function walk(dir) {
  const out = []
  for (const name of readdirSync(dir)) {
    const p = join(dir, name)
    if (statSync(p).isDirectory()) out.push(...walk(p))
    else out.push(p)
  }
  return out
}

/** All problems in the app's sources, as "file: problem" lines. */
export function checkApp(root = APP) {
  const problems = []
  const files = walk(join(root, 'src')).filter((f) => /\.(vue|css)$/.test(f))
  for (const file of files) {
    const rel = relative(root, file).split(sep).join('/')
    const src = readFileSync(file, 'utf8')
    const add = (list) => list.forEach((p) => problems.push(`${rel}: ${p}`))
    if (file.endsWith('.css')) {
      if (rel !== TOKEN_FILE) add(colourProblems(src))
      add(sansProblems(src))
    } else {
      const { styles, template } = sfcParts(src)
      styles.forEach((s) => {
        add(colourProblems(s))
        add(sansProblems(s))
      })
      add(templateColourProblems(template))
      add(textProblems(template))
    }
  }
  const html = readFileSync(join(root, 'index.html'), 'utf8')
  sansProblems(html).forEach((p) => problems.push(`index.html: ${p}`))
  return problems
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const problems = checkApp()
  problems.forEach((p) => console.log(p))
  console.log(problems.length ? `style: ${problems.length} problem(s)` : 'style: OK')
  process.exit(problems.length ? 1 : 0)
}
