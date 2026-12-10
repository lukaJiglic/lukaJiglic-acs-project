// Criteria 57 (manifest), 58 (precache) and 59 (quiet updates), from the
// PWA options the Vite config uses; and criterion 32's hash routes.
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { BASE, manifest, pwaOptions } from '../../pwa.config.ts'
import { resolveRoute } from '../../src/lib/router'
import { SW_OPTIONS } from '../../src/lib/sw-options'

const APP = join(__dirname, '..', '..')
const tokens = readFileSync(join(APP, 'src', 'styles', 'tokens.css'), 'utf8')
const token = (n: string) => tokens.match(new RegExp(`--${n}:\\s*([^;]+);`))![1].trim().toLowerCase()

function pngSize(path: string): [number, number] {
  const b = readFileSync(path)
  expect(b.subarray(1, 4).toString('ascii')).toBe('PNG')
  return [b.readUInt32BE(16), b.readUInt32BE(20)]
}

describe('criterion 57: the manifest', () => {
  it('names the app and keeps start and scope at the Pages base', () => {
    expect(BASE).toBe('/lukaJiglic-acs-project/')
    expect(manifest.name).toBe('Tarok trener')
    expect(manifest.start_url).toBe(BASE)
    expect(manifest.scope).toBe(BASE)
    expect(manifest.display).toBe('standalone')
    expect(manifest.orientation).toBe('portrait')
  })

  it('takes its colours from the tokens (spec 035)', () => {
    expect(manifest.theme_color).toBe(token('navy'))
    expect(manifest.background_color).toBe(token('ground'))
    const html = readFileSync(join(APP, 'index.html'), 'utf8')
    expect(html).toContain(`<meta name="theme-color" content="${token('navy')}" />`)
  })

  it('has icons at 192 and 512 px and a maskable icon, all present', () => {
    const icons = manifest.icons!
    const sizes = icons.map((i) => `${i.sizes}:${i.purpose ?? 'any'}`)
    expect(sizes).toEqual(expect.arrayContaining(['192x192:any', '512x512:any', '512x512:maskable']))
    for (const icon of icons) {
      const file = join(APP, 'public', icon.src)
      expect(existsSync(file), icon.src).toBe(true)
      const [w, h] = pngSize(file)
      expect(`${w}x${h}`).toBe(icon.sizes)
    }
  })
})

describe('criterion 58: the service worker precaches the whole app', () => {
  it('covers the shell, the .wasm, the fonts and the cards', () => {
    const exts = pwaOptions.workbox!.globPatterns!.flatMap((p) => {
      const m = p.match(/^\*\*\/\*\.\{([\w,]+)\}$/)
      expect(m, p).not.toBeNull()
      return m![1].split(',')
    })
    for (const ext of ['js', 'css', 'html', 'wasm', 'woff2', 'png', 'svg']) {
      expect(exts, ext).toContain(ext)
    }
    expect(pwaOptions.workbox!.navigateFallback).toBe('index.html')
  })
})

describe('criterion 59: a new version waits for the next start', () => {
  it('never skips waiting, never claims open pages, never prompts', () => {
    expect(pwaOptions.registerType).toBe('prompt')
    expect(pwaOptions.workbox!.skipWaiting).not.toBe(true)
    expect(pwaOptions.workbox!.clientsClaim).not.toBe(true)
    // The plugin reloads the page on a controller change unless onNeedReload is set.
    expect(typeof SW_OPTIONS.onNeedReload).toBe('function')
    expect(SW_OPTIONS.onNeedReload()).toBeUndefined()
    const sw = readFileSync(join(APP, 'src', 'lib', 'sw.ts'), 'utf8')
    expect(sw).toContain('registerSW(SW_OPTIONS)')
    for (const f of ['sw.ts', 'sw-options.ts']) {
      const src = readFileSync(join(APP, 'src', 'lib', f), 'utf8')
      expect(src, f).not.toMatch(/updateSW|location\.reload|skipWaiting|onNeedRefresh/)
    }
  })
})

describe('criterion 32 (unit part): hash routes', () => {
  it('maps hashes to routes; anything else is Home', () => {
    expect(resolveRoute('')).toBe('home')
    expect(resolveRoute('#/')).toBe('home')
    expect(resolveRoute('#/igra')).toBe('play')
    expect(resolveRoute('#/nastavitve')).toBe('settings')
    expect(resolveRoute('#/ne-obstaja')).toBe('home')
  })
})
