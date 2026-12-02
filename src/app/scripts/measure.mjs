// Measurements of spec 019, criterion 62 (reported, no threshold), in
// Playwright's Chromium against a deployed build:
//   1. the bytes the page loads until the engine answers, by kind (shell,
//      .wasm, fonts, icons), as sent (compressed). The cards are inlined in
//      the shell's JavaScript and have no figure of their own.
//   2. the whole precache of the service worker: the files its manifest
//      lists, fetched one by one, as sent.
//   3. the first load on simulated slow 4G (150 ms round trip, 1.6 Mbit/s
//      down, 750 kbit/s up) with the page's CPU slowed 4 times (D66): the
//      times to the Home band, to the engine's answer and to a usable
//      "Začni". The engine runs in a worker, which the CPU slowdown of the
//      page does not reach; Lighthouse simulates the whole load instead.
//
//   node scripts/measure.mjs https://lukajiglic.github.io/lukaJiglic-acs-project/
import { chromium } from '@playwright/test'

const url = process.argv[2] ?? 'https://lukajiglic.github.io/lukaJiglic-acs-project/'

function kind(u) {
  if (u.endsWith('.wasm')) return 'wasm'
  if (u.endsWith('.woff2')) return 'fonts'
  if (/\.(png|ico)$/.test(u)) return 'icons'
  return 'shell'
}

async function run({ throttle }) {
  const browser = await chromium.launch()
  const context = await browser.newContext({ viewport: { width: 360, height: 800 }, serviceWorkers: 'block' })
  const page = await context.newPage()
  const cdp = await context.newCDPSession(page)
  await cdp.send('Network.enable')
  await cdp.send('Network.setCacheDisabled', { cacheDisabled: true })
  if (throttle) {
    await cdp.send('Network.emulateNetworkConditions', {
      offline: false,
      latency: 150,
      downloadThroughput: (1.6 * 1024 * 1024) / 8,
      uploadThroughput: (750 * 1024) / 8,
    })
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 })
  }
  const urls = new Map()
  const bytes = { shell: 0, wasm: 0, fonts: 0, icons: 0 }
  cdp.on('Network.responseReceived', (e) => urls.set(e.requestId, e.response.url))
  cdp.on('Network.loadingFinished', (e) => {
    const u = urls.get(e.requestId)
    if (u) bytes[kind(u)] += e.encodedDataLength
  })
  const t0 = Date.now()
  await page.goto(url)
  await page.locator('[data-test=band]').waitFor({ timeout: 120_000 })
  const band = Date.now() - t0
  await page.locator('[data-test=footer]').getByText(/pogon/).waitFor({ timeout: 120_000 })
  const engine = Date.now() - t0
  const visible = { ...bytes }
  await page.locator('[data-test=tile-play]').click()
  await page.locator('[data-test=start]:not([disabled])').waitFor({ timeout: 120_000 })
  const start = Date.now() - t0
  await browser.close()
  return { band, engine, start, visible }
}

/** The precache: the files the deployed sw.js lists, as sent with gzip. */
async function precache() {
  const sw = await (await fetch(new URL('sw.js', url))).text()
  const files = [...sw.matchAll(/url:"([^"]+)"/g)].map((m) => m[1])
  const bytes = { shell: 0, wasm: 0, fonts: 0, icons: 0 }
  let raw = 0
  for (const f of files) {
    const res = await fetch(new URL(f, url), { headers: { 'accept-encoding': 'gzip' } })
    const body = new Uint8Array(await res.arrayBuffer())
    raw += body.length
    // fetch() unpacks gzip; the header says what was sent.
    const sent = Number(res.headers.get('content-length') ?? body.length)
    bytes[kind(f)] += res.headers.get('content-encoding') ? sent : body.length
  }
  return { files: files.length, bytes, raw }
}

const kb = (o) => Object.fromEntries(Object.entries(o).map(([k, v]) => [k, Math.round(v / 1024)]))
const plain = await run({ throttle: false })
const slow = await run({ throttle: true })
const pc = await precache()
console.log('until the engine answers, as sent (KiB):', kb(plain.visible))
console.log(`precache: ${pc.files} files, as sent (KiB):`, kb(pc.bytes), `; unpacked ${Math.round(pc.raw / 1024)} KiB`)
console.log(`slow 4G, page CPU x4: Home band ${slow.band} ms, engine ready ${slow.engine} ms, "Začni" usable ${slow.start} ms`)
console.log(`no throttling: Home band ${plain.band} ms, engine ready ${plain.engine} ms, "Začni" usable ${plain.start} ms`)
