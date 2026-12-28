// The first load of the published app on a slow line (spec 030, criterion 7;
// G14). Run from src/app:  node scripts/measure-load.mjs [runs] [address]
//
// The browser goes through a small proxy in this script that delays and
// limits every byte. DevTools' own throttling is set per target and does not
// reach the engine worker and the service worker; the proxy reaches all.
// Two lines, close to the presets of Chrome's DevTools: "Fast 4G" 9 Mbit/s
// with 165 ms, "Slow 4G" 1.44 Mbit/s with 562 ms per round trip.
import { chromium } from '@playwright/test'
import { mkdtempSync, rmSync } from 'node:fs'
import { connect, createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const RUNS = Number(process.argv[2] ?? 5)
const URL_ = process.argv[3] ?? 'https://lukajiglic.github.io/lukaJiglic-acs-project/'
const PROFILES = [
  { name: 'Fast 4G', mbit: 9, rtt: 165 },
  { name: 'Slow 4G', mbit: 1.44, rtt: 562 },
]
const HOST = new URL(URL_).hostname

/** Writes chunks at their times and in their order: two timers may swap, bytes may not. */
function inOrder(socket) {
  const queue = []
  let waiting = false
  const next = () => {
    waiting = false
    while (queue.length && queue[0].at <= performance.now()) {
      const { data } = queue.shift()
      if (socket.writable) socket.write(data)
    }
    if (queue.length && !waiting) {
      waiting = true
      setTimeout(next, Math.max(1, queue[0].at - performance.now()))
    }
  }
  return (data, at) => {
    queue.push({ data, at })
    if (!waiting) next()
  }
}

/** An HTTP CONNECT proxy to the app's host only. One line, shared by all connections. */
function slowLine({ mbit, rtt }) {
  const bytesPerMs = (mbit * 1e6) / 8 / 1000
  let freeAt = 0
  const count = { down: 0 }
  const server = createServer((client) => {
    client.on('error', () => client.destroy())
    client.once('data', (head) => {
      const m = /^CONNECT ([^:\s]+):(\d+)/.exec(head.toString('latin1'))
      if (!m || m[1] !== HOST) return client.destroy()
      const down = inOrder(client)
      const far = connect(Number(m[2]), m[1], () => {
        // The TCP handshake costs a round trip on a real line.
        down('HTTP/1.1 200 OK\r\n\r\n', performance.now() + rtt)
      })
      const up = inOrder(far)
      const end = () => (client.destroy(), far.destroy())
      far.on('error', end)
      client.on('close', end)
      client.on('data', (b) => up(b, performance.now() + rtt / 2))
      far.on('data', (b) => {
        count.down += b.length
        const now = performance.now()
        freeAt = Math.max(freeAt, now) + b.length / bytesPerMs
        far.pause()
        setTimeout(() => far.resume(), Math.max(0, freeAt - now - 50))
        down(b, freeAt + rtt / 2)
      })
      far.on('end', () => setTimeout(end, Math.max(0, freeAt - performance.now()) + rtt))
    })
  })
  return new Promise((ok) => server.listen(0, '127.0.0.1', () => ok({ server, count, port: server.address().port })))
}

const median = (xs) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)]
const s = (ms) => (ms / 1000).toFixed(1)

for (const profile of PROFILES) {
  const runs = []
  for (let i = 0; i < RUNS; i++) {
    const line = await slowLine(profile)
    // A profile on disk, new for each run. A private window keeps its cache in
    // memory, where the weights do not fit, and would load them twice.
    const profileDir = mkdtempSync(join(tmpdir(), 'tarok-load-'))
    const browser = await chromium.launchPersistentContext(profileDir, {
      proxy: { server: `http://127.0.0.1:${line.port}` },
      viewport: { width: 360, height: 800 },
    })
    const page = await browser.newPage()
    const t0 = performance.now()
    await page.goto(URL_, { waitUntil: 'commit', timeout: 120_000 })
    await page.locator('[data-test=tile-play]').waitFor({ timeout: 120_000 })
    const home = performance.now() - t0
    // Usable: the setup sheet opens and "Začni" can be tapped (a rule bot plays).
    await page.evaluate(() => (location.hash = '#/igra'))
    await page.locator('[data-test=start]:enabled').waitFor({ timeout: 120_000 })
    const play = performance.now() - t0
    await page.locator('[data-test=net-steps]').waitFor({ timeout: 240_000 })
    const agent = performance.now() - t0
    // Stored for offline use: the service worker is active.
    await page.evaluate(() => navigator.serviceWorker.ready.then(() => true))
    const offline = performance.now() - t0
    runs.push({ home, play, agent, offline, mb: line.count.down / 1e6 })
    await browser.close()
    line.server.close()
    rmSync(profileDir, { recursive: true, force: true, maxRetries: 5 })
  }
  const line = ['home', 'play', 'agent', 'offline'].map(
    (k) => `${k} ${s(median(runs.map((r) => r[k])))} s (${s(Math.min(...runs.map((r) => r[k])))} to ${s(Math.max(...runs.map((r) => r[k])))})`,
  )
  console.log(`${profile.name}, ${RUNS} first loads, medians: ${line.join('; ')}; ${median(runs.map((r) => r.mb)).toFixed(2)} MB down`)
}
