// Criteria 19 (tokens), 20 (fonts), 21 (noise overlay), 22 (shadows, header band).
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import NoiseOverlay from '../../src/components/NoiseOverlay.vue'

const SRC = join(__dirname, '..', '..', 'src')
const tokens = readFileSync(join(SRC, 'styles', 'tokens.css'), 'utf8')

function token(name: string): string {
  const m = tokens.match(new RegExp(`--${name}:\\s*([^;]+);`))
  if (!m) throw new Error(`no token --${name}`)
  return m[1].trim()
}

function rgb(hex: string): [number, number, number] {
  const h = hex.replace('#', '')
  return [0, 2, 4].map((k) => parseInt(h.slice(k, k + 2), 16)) as [number, number, number]
}

describe('criterion 19: tokens named by material', () => {
  it('defines the palette on :root', () => {
    expect(tokens).toMatch(/:root\s*\{/)
    for (const name of ['cream', 'parchment', 'chalk', 'carbon', 'ink', 'stone', 'clay', 'sage',
      'ink-05', 'ink-10', 'ink-20']) {
      expect(() => token(name), name).not.toThrow()
    }
    expect(token('clay').toLowerCase()).toBe('#c4532a')
    expect(token('sage').toLowerCase()).toBe('#7a8f6e')
  })

  it('keeps the card colour the user chose for srce and karo (2026-12-01)', () => {
    expect(token('fired-clay').toLowerCase()).toBe('#a5421f')
  })

  it('greys lean warm: red above blue in every neutral', () => {
    for (const name of ['cream', 'parchment', 'chalk', 'carbon', 'ink', 'stone']) {
      const [r, g, b] = rgb(token(name))
      expect(r, name).toBeGreaterThan(b)
      expect(r, name).toBeGreaterThanOrEqual(g)
    }
  })

  it('ink tints are ink with alpha, never black', () => {
    const [r, g, b] = rgb(token('ink'))
    for (const [name, alpha] of [['ink-05', 0.05], ['ink-10', 0.1], ['ink-20', 0.2]] as const) {
      expect(token(name).replace(/\s/g, '')).toBe(`rgba(${r},${g},${b},${alpha})`)
    }
  })

  it('shadows are clay-tinted (criterion 22)', () => {
    const [r, g, b] = rgb(token('clay'))
    expect(token('shadow-clay').replace(/\s/g, '')).toContain(`rgba(${r},${g},${b},`)
  })
})

describe('criterion 20: self-hosted fonts with the OFL', () => {
  const fontsCss = readFileSync(join(SRC, 'styles', 'fonts.css'), 'utf8')
  const files = readdirSync(join(SRC, 'fonts'))

  it('declares the three families from local woff2 files', () => {
    for (const family of ['Playfair Display', 'Lora', 'Space Mono']) {
      expect(fontsCss).toContain(`font-family: '${family}'`)
    }
    const urls = [...fontsCss.matchAll(/url\('([^']+)'\)/g)].map((m) => m[1])
    expect(urls.length).toBeGreaterThanOrEqual(6)
    for (const u of urls) {
      expect(u).not.toMatch(/^https?:/)
      expect(existsSync(join(SRC, 'styles', u)), u).toBe(true)
    }
    expect(files.filter((f) => f.endsWith('.woff2')).length).toBe(urls.length)
  })

  it('ships the OFL text for each family', () => {
    const ofl = readFileSync(join(SRC, 'fonts', 'OFL.txt'), 'utf8')
    expect(ofl).toContain('SIL OPEN FONT LICENSE Version 1.1')
    for (const project of ['Playfair Display Project', 'Lora Project', 'Space Mono Project']) {
      expect(ofl).toContain(project)
    }
  })

  it('assigns the three roles', () => {
    expect(token('font-display')).toMatch(/^'Playfair Display'.*serif$/)
    expect(token('font-body')).toMatch(/^'Lora'.*serif$/)
    expect(token('font-mono')).toMatch(/^'Space Mono'.*monospace$/)
  })
})

describe('criterion 21: noise overlay', () => {
  it('is an feTurbulence SVG, fixed, 3% opacity, no pointer events', () => {
    const w = mount(NoiseOverlay)
    expect(w.find('feTurbulence').exists()).toBe(true)
    expect(w.attributes('aria-hidden')).toBe('true')
    const src = readFileSync(join(SRC, 'components', 'NoiseOverlay.vue'), 'utf8')
    expect(src).toMatch(/position:\s*fixed/)
    expect(src).toMatch(/pointer-events:\s*none/)
    expect(src).toMatch(/opacity:\s*0\.03\b/)
  })
})

describe('criterion 22: carbon band over cream with a clip-path diagonal', () => {
  it('Home header and body use the tokens and a polygon clip-path', () => {
    const home = readFileSync(join(SRC, 'views', 'HomeView.vue'), 'utf8')
    expect(home).toMatch(/\.band\s*\{[^}]*background:\s*var\(--carbon\)/)
    expect(home).toMatch(/clip-path:\s*polygon\(/)
    expect(readFileSync(join(SRC, 'styles', 'base.css'), 'utf8')).toMatch(/background:\s*var\(--cream\)/)
  })
})
