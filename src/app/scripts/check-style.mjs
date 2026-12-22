// Style checks of spec 019, criteria 19 and 24, and spec 035, criterion 5
// (which replaces spec 019's criterion 20, D240).
//
//   19: no colour literal in a .vue or .css file outside the token file.
//   035/5: only the token --font names a family; font sizes come from the
//          five --t-* tokens; font weights are 400 or 700.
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
export const FONT_FILE = 'src/styles/fonts.css'

const NAMED = [
  'white', 'black', 'red', 'green', 'blue', 'gray', 'grey', 'yellow', 'orange', 'purple', 'brown',
  'pink', 'silver', 'gold', 'tomato', 'navy', 'teal', 'olive', 'maroon', 'lime', 'aqua', 'fuchsia',
  'beige', 'ivory', 'tan', 'khaki', 'crimson', 'coral', 'salmon', 'wheat', 'linen',
].join('|')
const COLOUR = [/#[0-9a-fA-F]{3,8}\b/, /\b(?:rgb|rgba|hsl|hsla|hwb|lab|lch|oklab|oklch|color)\(/]
// A named colour anywhere in a declaration value.
const NAMED_IN_VALUE = new RegExp(`:[^;{}]*?(?<![-\\w])(?:${NAMED})(?![-\\w])`, 'i')
const SIZE = /^(?:var\(--t-(?:s|m|l|xl|xxl)\)|inherit)$/
const WEIGHT = /^(?:400|700|normal|bold|inherit)$/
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
    // Spec 035, criterion 5, in a static inline style; a bound style may not set the font at all.
    if (fontProblems(css).length) out.push(`inline style font: ${m[1]}`)
    if (/fontSize|fontFamily|fontWeight|'font(-size|-family|-weight)?'/.test(m[1])) out.push(`bound style font: ${m[1]}`)
  }
  for (const m of template.matchAll(/(?<![:@\w-])(font-size|font-family|font-weight)="([^"]*)"/g)) {
    out.push(`${m[1]} attribute: ${m[2]}`)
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

/** Spec 035, criterion 5: family, size and weight of every declaration. */
export function fontProblems(css) {
  const out = []
  const body = css.replace(/\/\*[\s\S]*?\*\//g, '')
  // A token redefined outside tokens.css would change the scale or the family from inside a component.
  for (const m of body.matchAll(/(?<![-\w])(--(?:t-[\w-]+|font|r-[\w-]+|shadow-[\w-]+))\s*:/gi)) {
    const line = body.slice(0, m.index).split('\n').length
    out.push(`line ${line}: font token redefined outside tokens.css: ${m[1]}`)
  }
  for (const m of body.matchAll(/(?<![-\w])(font-family|font-size|font-weight|font)\s*:\s*([^;{}]+)/gi)) {
    const prop = m[1].toLowerCase()
    const raw = m[2]
    const value = raw.trim().replace(/\s*!important$/, '')
    const line = body.slice(0, m.index).split('\n').length
    const bad = (why) => out.push(`line ${line}: font ${why}: ${prop}: ${value}`)
    if (prop === 'font-family') {
      if (!/^(?:var\(--font\)|inherit)$/.test(value)) bad('family other than var(--font)')
    } else if (prop === 'font-size') {
      if (!SIZE.test(value)) bad('size outside the five tokens')
    } else if (prop === 'font-weight') {
      if (!WEIGHT.test(value)) bad('weight other than 400 or 700')
    } else if (value !== 'inherit') {
      // The shorthand: [weight] size[/line-height] family.
      const s = value.match(/^(?:(\S+)\s+)?(var\(--t-[\w-]+\)|\S+?)(?:\/[\d.]+)?\s+(.+)$/)
      if (!s) bad('shorthand not read')
      else {
        if (s[1] && !WEIGHT.test(s[1])) bad('weight other than 400 or 700')
        if (!SIZE.test(s[2])) bad('size outside the five tokens')
        if (s[3].trim() !== 'var(--font)') bad('family other than var(--font)')
      }
    }
  }
  return out
}

/** Quoted strings with a letter in an expression, leaving out the key of each t('…') and tn('…'). */
function literals(expr) {
  const out = []
  for (const m of expr.matchAll(STRING)) {
    const before = expr.slice(0, m.index)
    const isKey = /\btn?\(\s*$/.test(before)
    if (!isKey && /\p{L}/u.test(m[0].slice(1, -1))) out.push(m[0])
  }
  return out
}

/** Criterion 24: visible text in a template that does not come from t() or tn(). */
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
      if (rel !== TOKEN_FILE && rel !== FONT_FILE) add(fontProblems(src))
    } else {
      const { styles, template } = sfcParts(src)
      styles.forEach((s) => {
        add(colourProblems(s))
        add(fontProblems(s))
      })
      add(templateColourProblems(template))
      add(textProblems(template))
    }
  }
  const html = readFileSync(join(root, 'index.html'), 'utf8')
  for (const m of html.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/g)) {
    fontProblems(m[1]).forEach((p) => problems.push(`index.html: ${p}`))
  }
  return problems
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const problems = checkApp()
  problems.forEach((p) => console.log(p))
  console.log(problems.length ? `style: ${problems.length} problem(s)` : 'style: OK')
  process.exit(problems.length ? 1 : 0)
}
