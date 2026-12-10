// Spec 035 (template C3-B, D240): criteria 1 to 4 and 6.
// Spec 019's look criteria 21 and 22 (noise, clip-path, clay shadows) are replaced (D240).
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'

const APP = join(__dirname, '..', '..')
const SRC = join(APP, 'src')
const tokens = readFileSync(join(SRC, 'styles', 'tokens.css'), 'utf8')

export function token(name: string, css = tokens): string {
  const m = css.match(new RegExp(`--${name}:\\s*([^;]+);`))
  if (!m) throw new Error(`no token --${name}`)
  return m[1].trim()
}

function luminance(hex: string): number {
  const h = hex.replace('#', '')
  const lin = [0, 2, 4].map((k) => {
    const c = parseInt(h.slice(k, k + 2), 16) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
}

/** The WCAG 2 contrast ratio of two hex colours. */
export function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x)
  return (hi + 0.05) / (lo + 0.05)
}

/** Criterion 3: the pairs the app uses, with their minimum ratio. */
export const PAIRS: [string, string, number][] = [
  ['text', 'ground', 4.5],
  ['text', 'tint', 4.5],
  ['text-soft', 'ground', 4.5],
  ['text-soft', 'tint', 4.5],
  ['on-navy', 'navy', 4.5],
  ['on-navy-soft', 'navy', 4.5],
  ['on-navy', 'navy-up', 4.5],
  ['red', 'ground', 4.5],
  ['red', 'tint', 4.5],
  // Gold is also text ("na vrsti: ti", the partner mark), so it needs 4.5:1 on navy.
  ['gold', 'navy', 4.5],
  ['gold', 'navy-up', 4.5],
  ['on-navy-soft', 'navy-up', 4.5],
  ['text', 'on-navy', 4.5],
  ['gold-dark', 'ground', 3],
  ['gold-dark', 'tint', 3],
  ['slot', 'navy', 3],
]

/** Pairs under their minimum, for a token file's text. */
export function contrastProblems(css: string): string[] {
  return PAIRS.filter(([a, b, min]) => contrast(token(a, css), token(b, css)) < min).map(
    ([a, b, min]) => `${a} on ${b}: ${contrast(token(a, css), token(b, css)).toFixed(2)} < ${min}`,
  )
}

function walk(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(join(dir, e.name)) : [join(dir, e.name)],
  )
}

const sources = walk(SRC).filter((f) => /\.(vue|css|ts)$/.test(f))

describe('criterion 1: the C3-B colour roles', () => {
  const roles: Record<string, string> = {
    ground: '#ffffff',
    navy: '#1b2a41',
    'navy-up': '#2b3d5a',
    'navy-down': '#131f31',
    tint: '#eef2f7',
    line: '#dfe4ec',
    text: '#1b2a41',
    'text-soft': '#5b667a',
    'on-navy': '#f4f6fa',
    'on-navy-soft': '#b8c3d6',
    gold: '#e3a92b',
    'gold-dark': '#b7821a',
    red: '#c23b30',
    slot: '#8d9ab0',
  }

  it('defines every role with the template value', () => {
    for (const [name, value] of Object.entries(roles)) {
      expect(token(name).toLowerCase(), name).toBe(value)
    }
  })

  it('keeps nothing of the old palette', () => {
    for (const old of ['cream', 'parchment', 'chalk', 'carbon', 'ink', 'stone', 'clay', 'fired-clay', 'sage', 'ochre']) {
      expect(tokens, old).not.toMatch(new RegExp(`--${old}:`))
    }
    for (const f of sources) {
      const src = readFileSync(f, 'utf8')
      expect(src, f).not.toMatch(/var\(--(cream|parchment|chalk|carbon|ink|stone|clay|fired-clay|sage|ochre|shadow-clay[\w-]*|font-display|font-body|font-mono)\)/)
    }
  })
})

describe('criterion 2: five sizes, three radii, the shadows', () => {
  it('the type scale', () => {
    expect(['t-s', 't-m', 't-l', 't-xl', 't-xxl'].map((n) => token(n))).toEqual(['14px', '16px', '19px', '23px', '34px'])
    expect(tokens.match(/--t-[\w-]+:/g)).toHaveLength(5)
  })

  it('the radii', () => {
    expect(['r-s', 'r-m', 'r-l'].map((n) => token(n))).toEqual(['4px', '8px', '14px'])
  })

  it('a shadow for floating panels, one for cards and one for a raised card', () => {
    expect(token('shadow-float')).toMatch(/rgba\(19, 31, 49,/)
    expect(token('shadow-card')).toMatch(/rgba\(19, 31, 49,/)
    expect(token('shadow-lift')).toMatch(/rgba\(19, 31, 49,/)
    expect(tokens.match(/--shadow-[\w-]+:/g)).toHaveLength(3)
  })
})

describe('criterion 3: contrast by WCAG 2', () => {
  it('computes known ratios', () => {
    expect(contrast('#000000', '#ffffff')).toBeCloseTo(21, 5)
    expect(contrast('#1b2a41', '#ffffff')).toBeCloseTo(14.4, 1)
  })

  it('every pair of the app reaches its minimum', () => {
    expect(contrastProblems(tokens)).toEqual([])
  })

  it('a text pair under 4.5:1 is found (planted fault)', () => {
    const bad = tokens.replace(/--text-soft:\s*#5b667a/, '--text-soft: #8d9ab0')
    expect(contrastProblems(bad)).toEqual(expect.arrayContaining([expect.stringMatching(/^text-soft on ground/)]))
  })

  it('gold is never on the white ground', () => {
    expect(contrast(token('gold'), token('ground'))).toBeLessThan(3)
  })
})

describe('criterion 4: one family, self-hosted, with the OFL', () => {
  const fontsCss = readFileSync(join(SRC, 'styles', 'fonts.css'), 'utf8')
  const files = readdirSync(join(SRC, 'fonts'))

  it('declares Atkinson Hyperlegible 400 and 700 from local woff2 files', () => {
    const families = new Set([...fontsCss.matchAll(/font-family:\s*'([^']+)'/g)].map((m) => m[1]))
    expect([...families]).toEqual(['Atkinson Hyperlegible'])
    expect(new Set([...fontsCss.matchAll(/font-weight:\s*(\d+)/g)].map((m) => m[1]))).toEqual(new Set(['400', '700']))
    const urls = [...fontsCss.matchAll(/url\('([^']+)'\)/g)].map((m) => m[1])
    expect(urls).toHaveLength(4)
    for (const u of urls) {
      expect(u).not.toMatch(/^https?:/)
      expect(existsSync(join(SRC, 'styles', u)), u).toBe(true)
    }
    expect(files.filter((f) => f.endsWith('.woff2')).sort()).toEqual(
      ['latin-400', 'latin-700', 'latin-ext-400', 'latin-ext-700'].map((s) => `atkinson-hyperlegible-${s}-normal.woff2`),
    )
  })

  it('ships the OFL text', () => {
    const ofl = readFileSync(join(SRC, 'fonts', 'OFL.txt'), 'utf8')
    expect(ofl).toContain('SIL Open Font License, Version 1.1')
    expect(ofl).toContain('Braille Institute')
  })

  it('the token names it, with a fallback, and no other token names a family', () => {
    expect(token('font')).toBe("'Atkinson Hyperlegible', Verdana, sans-serif")
    const families = [...tokens.matchAll(/--([\w-]+):\s*'[^']+'/g)].map((m) => m[1])
    expect(families).toEqual(['font'])
  })

  it('the old packages are gone', () => {
    const pkg = JSON.parse(readFileSync(join(APP, 'package.json'), 'utf8'))
    const deps = { ...pkg.dependencies, ...pkg.devDependencies }
    expect(deps['@fontsource/atkinson-hyperlegible']).toBe('5.3.1')
    for (const old of ['lora', 'playfair-display', 'space-mono']) {
      expect(deps[`@fontsource/${old}`], old).toBeUndefined()
    }
  })
})

describe('criterion 6: no noise, no diagonals, no clay shadows', () => {
  it('the noise overlay is removed', () => {
    expect(existsSync(join(SRC, 'components', 'NoiseOverlay.vue'))).toBe(false)
    for (const f of sources) {
      const src = readFileSync(f, 'utf8')
      expect(src, f).not.toMatch(/feTurbulence|NoiseOverlay/)
      expect(src, f).not.toMatch(/clip-path:\s*polygon/)
    }
  })

  it('shadows come from the tokens', () => {
    for (const f of sources.filter((s) => !s.endsWith('tokens.css'))) {
      for (const m of readFileSync(f, 'utf8').matchAll(/box-shadow:\s*([^;]+);/g)) {
        expect(m[1], f).toMatch(/^(none|var\(--shadow-[\w-]+\)|0 0 0 \d+px var\(--[\w-]+\)(, var\(--shadow-[\w-]+\))?|inset 0 0 0 \d+px var\(--[\w-]+\))$/)
      }
    }
  })
})
