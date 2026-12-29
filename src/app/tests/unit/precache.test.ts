// @vitest-environment node
// Spec 022, criteria 16 and 28: the precache check on good and bad build
// folders. The real build is checked in CI by scripts/check-precache.mjs.
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
// @ts-expect-error: plain ES module without types
import { check, precacheUrls } from '../../scripts/check-precache.mjs'
import { pwaOptions } from '../../pwa.config'

function build(files: Record<string, string>, manifest: string[]): string {
  const dir = mkdtempSync(join(tmpdir(), 'precache-'))
  mkdirSync(join(dir, 'assets'))
  for (const [name, text] of Object.entries(files)) writeFileSync(join(dir, name), text)
  const entries = manifest.map((u) => `{url:"${u}",revision:null}`).join(',')
  writeFileSync(join(dir, 'sw.js'), `define(["./workbox"],(function(e){e.precacheAndRoute([${entries}],{})}));`)
  return dir
}

describe('spec 022, criterion 16: the weights are precached', () => {
  it('the PWA options take .safetensors up to 16 MiB', () => {
    expect(pwaOptions.workbox!.globPatterns![0]).toMatch(/[{,]safetensors[,}]/)
    expect(pwaOptions.workbox!.maximumFileSizeToCacheInBytes).toBe(16 * 1024 * 1024)
  })

  it('reads the URLs of a generated manifest', () => {
    expect(precacheUrls('e.precacheAndRoute([{url:"a.js",revision:"1"},{url: "b/c.wasm",revision:null}])')).toEqual([
      'a.js',
      'b/c.wasm',
    ])
  })

  it('passes a build with the weights; fails one without them or with other bytes', () => {
    const model = join(mkdtempSync(join(tmpdir(), 'model-')), 'm.safetensors')
    writeFileSync(model, 'weights')
    const good = build({ 'index.html': 'x', 'assets/m-1.safetensors': 'weights' }, ['index.html', 'assets/m-1.safetensors'])
    expect(check(good, model).problems).toEqual([] as string[])
    expect(check(good, model).total).toBe(8)

    // The planted fault of criterion 29: the weights left out of the precache.
    const left = build({ 'index.html': 'x', 'assets/m-1.safetensors': 'weights' }, ['index.html'])
    expect(check(left, model).problems.join()).toContain('0 weight files')

    const other = build({ 'index.html': 'x', 'assets/m-1.safetensors': 'other' }, ['index.html', 'assets/m-1.safetensors'])
    expect(check(other, model).problems.join()).toContain('is not the bytes')
  })
})

describe('spec 054, criterion 6: every weight file of the release', () => {
  it('a belief network beside the model must be there, byte for byte', () => {
    const model = join(mkdtempSync(join(tmpdir(), 'model-')), 'model.safetensors')
    writeFileSync(model, 'weights')
    const both = { 'index.html': 'x', 'assets/model-1.safetensors': 'weights', 'assets/belief-2.safetensors': 'guess' }
    const all = Object.keys(both)
    // The release has one file only: a second is too many.
    expect(check(build(both, all), model).problems.join()).toContain('2 weight files')
    writeFileSync(join(model, '..', 'belief.safetensors'), 'guess')
    expect(check(build(both, all), model).problems).toEqual([])
    expect(check(build(both, all.slice(0, 2)), model).problems.join()).toContain('1 weight files')
    expect(check(build({ ...both, 'assets/belief-2.safetensors': 'other' }, all), model).problems.join()).toContain('belief.safetensors')
  })
})

describe('spec 022, criterion 28: at most 15 MB', () => {
  it('fails a precache over the limit', () => {
    const model = join(mkdtempSync(join(tmpdir(), 'model-')), 'm.safetensors')
    writeFileSync(model, 'weights')
    const dir = build({ 'index.html': 'x'.repeat(100), 'assets/m.safetensors': 'weights' }, ['index.html', 'assets/m.safetensors'])
    expect(check(dir, model, 50).problems.join()).toContain('over 50')
    expect(check(dir, model, 200).problems).toEqual([])
  })
})
