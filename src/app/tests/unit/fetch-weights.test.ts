// The weights' download (spec 022, criterion 17). On a first visit the
// worker and the service worker load the same file at the same time, and
// Chromium's cache can refuse one of them (ERR_CACHE_WRITE_FAILURE; seen in
// 1 of 25 starts). The worker then loads once more, past that cache.
import { describe, expect, it, vi } from 'vitest'
import { fetchWeights } from '../../src/engine/fetch-weights'

const bytes = new Uint8Array([1, 2, 3])
const good = () => new Response(bytes)

describe('fetchWeights', () => {
  it('loads once when the first try works', async () => {
    const f = vi.fn(async () => good())
    expect(await fetchWeights('/w', f)).toEqual(bytes)
    expect(f.mock.calls).toEqual([['/w']])
  })

  it('a refused request is tried once more, past the HTTP cache', async () => {
    const f = vi.fn(async () => good()).mockRejectedValueOnce(new TypeError('Failed to fetch'))
    expect(await fetchWeights('/w', f)).toEqual(bytes)
    expect(f.mock.calls).toEqual([['/w'], ['/w', { cache: 'no-store' }]])
  })

  it('a body that breaks off is tried once more', async () => {
    const broken = { ok: true, status: 200, arrayBuffer: () => Promise.reject(new TypeError('network error')) } as unknown as Response
    const f = vi.fn(async () => good()).mockResolvedValueOnce(broken)
    expect(await fetchWeights('/w', f)).toEqual(bytes)
    expect(f).toHaveBeenCalledTimes(2)
  })

  it('two refusals are an error', async () => {
    const f = vi.fn(async (): Promise<Response> => {
      throw new TypeError('Failed to fetch')
    })
    await expect(fetchWeights('/w', f)).rejects.toThrow('Failed to fetch')
    expect(f).toHaveBeenCalledTimes(2)
  })

  it('an HTTP error is an answer and is not tried again', async () => {
    const f = vi.fn(async () => new Response('', { status: 404 }))
    await expect(fetchWeights('/w', f)).rejects.toThrow('HTTP 404')
    expect(f).toHaveBeenCalledTimes(1)
  })
})
