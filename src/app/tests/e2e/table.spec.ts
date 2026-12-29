// Browser tests of the table (spec 019): criteria 25 (table), 34, 38, 47,
// 49 and 58 (a whole deal offline). The deals come from known seeds. Spec
// 022 runs the same tests at the level "net": criteria 23 (reloads), 24
// (offline) and 25 (the seats, 3 deals).
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { expect, test, type Page } from '@playwright/test'
import { BASE, BID_TRI, engine, play, prepare, step, stored, tableState } from './play'

type Level = 'rules' | 'random' | 'net'

const POSITION = ['bottom', 'left', 'top', 'right']

/** A click without Playwright's wait for animation frames, which the installed clock holds. */
async function tap(page: Page, selector: string) {
  await page.locator(selector).waitFor()
  await page.evaluate((sel) => document.querySelector<HTMLElement>(sel)!.click(), selector)
  await page.clock.runFor(50)
}

async function startSession(page: Page, level: Level) {
  await page.goto(BASE + '#/igra')
  // The agent can be picked once the worker has loaded the model (spec 022, criterion 20).
  if (level === 'net') await page.locator('[data-test=step-0]:not([disabled])').waitFor({ timeout: 30_000 })
  await tap(page, `[data-test=level-${level}]`)
  await tap(page, '[data-test=start]')
  await page.locator('[data-test=table]').waitFor()
}

/** Lets time pass until the user can act, or the deal is over. */
async function waitForTurn(page: Page) {
  for (let i = 0; i < 200; i++) {
    const ready = await page.evaluate(
      () =>
        !!document.querySelector('[data-test=result]') ||
        !!document.querySelector('[data-test=table] button[data-slot]:not([disabled])') ||
        !!document.querySelector('[data-test=discard-confirm]'),
    )
    if (ready) return
    await page.clock.runFor(700)
  }
  throw new Error('the user never got a turn')
}

/** After "Naslednja igra": waits until the old result sheet is gone. */
async function nextDealShown(page: Page) {
  for (let i = 0; i < 200; i++) {
    if ((await page.locator('[data-test=result]').count()) === 0) return
    await page.clock.runFor(50)
  }
  throw new Error('the result sheet stayed after "Naslednja igra"')
}

/** A fixed start for a paused clock. */
const CLOCK_START = Date.UTC(2026, 0, 1)

/**
 * The table once an action already sent to the worker has most likely come
 * back and been saved: the table and the stored session are the same in
 * three reads in a row, 100 ms apart. With the clock paused nothing new
 * starts meanwhile. Waits in real time, outside the page clock.
 */
async function settled(page: Page) {
  let last = ''
  let same = 0
  for (let i = 0; i < 50; i++) {
    // The grades of the finished deal come from the worker (spec 026): the sheet has not settled
    // while it says that it is grading. On a slow CI machine that took longer than three reads.
    await expect(page.locator('[data-test=grades-status]', { hasText: 'ocenjujem' })).toHaveCount(0, { timeout: 60_000 })
    const state = await tableState(page)
    const now = JSON.stringify([state, (await stored(page))?.snapshot])
    same = now === last ? same + 1 : 0
    if (same === 2) return state
    last = now
    await new Promise((r) => setTimeout(r, 100))
  }
  throw new Error('the table did not settle')
}

/** The engine's seat of every played card of the stored deal, replayed in the test runner. */
async function seatsOfPlays(page: Page): Promise<Map<number, number>> {
  const mod = await engine()
  const snap = JSON.parse((await stored(page))!.snapshot)
  const level = snap.level
  const seed = BigInt(snap.seed)
  const deal = BigInt(snap.current.deal)
  const radelci = Uint8Array.from(snap.current.radelci)
  let model: InstanceType<typeof mod.NetModel> | null = null
  if (level === 'net') {
    const at = (name: string) => new URL(`../../../../models/tarok-c6/${name}.safetensors`, import.meta.url)
    const belief = existsSync(at('belief')) ? readFileSync(at('belief')) : undefined
    model = new mod.NetModel(readFileSync(at('model')), belief)
    expect(snap.model.sha256).toBe(belief ? `${MODEL_SHA}+${createHash('sha256').update(belief).digest('hex')}` : MODEL_SHA)
  }
  const t = model
    ? mod.Table.withModel(seed, deal, snap.current.dealer, radelci, [level, level, level], model)
    : new mod.Table(seed, deal, snap.current.dealer, radelci, [level, level, level])
  const seats = new Map<number, number>()
  for (const slot of snap.current.actions as number[]) {
    const seat = t.toAct()
    if (seat === 0) t.apply(slot)
    else expect(JSON.parse(t.botStep()).slot).toBe(slot)
    if (slot >= 90 && slot <= 143) seats.set(slot - 90, seat)
  }
  t.free()
  model?.free()
  return seats
}

/** The SHA-256 of models/tarok-c6/model.safetensors (its MODEL.md). */
const MODEL_SHA = '983dde41d28d2a8b6bff7f666c93d0dd0332d33a93f5a4a4f379cc26dfd31428'

/** Seeds of the seat test; the net level plays 3 deals (spec 022, criterion 25). */
const SEAT_RUNS: { level: Level; seed: string; deals: number }[] = [
  { level: 'rules', seed: '4101', deals: 5 },
  { level: 'random', seed: '4102', deals: 5 },
  { level: 'net', seed: '4103', deals: 3 },
]

test.describe('criteria 34 and 47: every card appears at the seat the engine names', () => {
  for (const { level, seed, deals } of SEAT_RUNS) {
    test(`${deals} deals, ${level}`, async ({ page }) => {
      test.setTimeout(240_000)
      await page.clock.install()
      // Record every card that lands on the table, with its place.
      await page.addInitScript(() => {
        const w = window as unknown as { seen: { card: string; seat: string; pos: string }[] }
        w.seen = []
        new MutationObserver((records) => {
          for (const r of records)
            r.addedNodes.forEach((n) => {
              if (!(n instanceof HTMLElement)) return
              // A card slot, or a new trick that holds slots.
              const slots = n.classList.contains('slot') ? [n] : [...n.querySelectorAll<HTMLElement>('.slot')]
              for (const el of slots) {
                w.seen.push({
                  card: el.querySelector('[data-card]')!.getAttribute('data-card')!,
                  seat: el.getAttribute('data-seat')!,
                  pos: [...el.classList].find((c) => c.startsWith('at-'))!.slice(3),
                })
              }
            })
        }).observe(document, { childList: true, subtree: true })
      })
      await prepare(page, { seed })
      await startSession(page, level)
      for (let deal = 0; deal < deals; deal++) {
        await play(page)
        const seats = await seatsOfPlays(page)
        const seen = await page.evaluate(() => (window as unknown as { seen: { card: string; seat: string; pos: string }[] }).seen)
        expect(seen.length).toBeGreaterThan(0)
        for (const s of seen) {
          const engineSeat = seats.get(Number(s.card))
          expect(engineSeat, `deal ${deal + 1}, card ${s.card}`).toBeDefined()
          expect(Number(s.seat)).toBe(engineSeat)
          expect(s.pos).toBe(POSITION[engineSeat!])
        }
        await page.evaluate(() => ((window as unknown as { seen: unknown[] }).seen = []))
        await tap(page, '[data-test=next-deal]')
        // The worker's reply removes the result sheet; until then play() would
        // see the old result and stop at once (a race seen in WebKit).
        await nextDealShown(page)
      }
    })
  }
})

test.describe('criterion 38: the hand at 360 x 800', () => {
  test('no scroll; each card keeps a 26 px strip with its index', async ({ page }) => {
    await page.clock.install()
    await prepare(page, { seed: '77' })
    await startSession(page, 'rules')
    await waitForTurn(page)
    const geometry = await page.evaluate(() => {
      const rows = [...document.querySelectorAll('[data-test^=hand-row-]')].map((row) =>
        [...row.querySelectorAll('button')].map((b) => b.getBoundingClientRect()),
      )
      return {
        rows: rows.map((r) => r.map((b) => ({ x: b.x, w: b.width }))),
        scroll: document.scrollingElement!.scrollWidth,
        client: document.scrollingElement!.clientWidth,
        handWidth: document.querySelector('[data-test=hand]')!.getBoundingClientRect().width,
      }
    })
    expect(geometry.scroll).toBeLessThanOrEqual(geometry.client)
    expect(geometry.rows.flat()).toHaveLength(12)
    for (const row of geometry.rows) {
      for (let i = 0; i + 1 < row.length; i++) {
        const strip = row[i + 1].x - row[i].x
        expect(strip).toBeGreaterThanOrEqual(25.5)
        // The index sits in the card's left 35%, inside the strip.
        expect(row[i].w * 0.35).toBeLessThanOrEqual(strip + 0.5)
      }
      const last = row[row.length - 1]
      expect(last.x + last.w).toBeLessThanOrEqual(360)
    }
    // A row of 12 would fit too: the hand is at least 52 + 11 * 26 px wide.
    expect(geometry.handWidth).toBeGreaterThanOrEqual(338)
  })
})

test.describe('criterion 49: reload, then "Nadaljuj"', () => {
  for (const level of ['rules', 'random', 'net'] as const) {
    test(`10 reloads, ${level}`, async ({ page }) => {
      test.setTimeout(240_000)
      // A paused clock: page time moves only in runFor, and the pause holds
      // across reloads. So no bot starts a step between the read before a
      // reload and the reload, nor on the page the reload opens before
      // "Nadaljuj". With a running clock a slow WebKit run let a bot act there.
      await page.clock.install({ time: CLOCK_START })
      await page.clock.pauseAt(CLOCK_START + 1000)
      // Seed 9029 makes the user the declarer of a low contract (searched in Node).
      await prepare(page, { seed: { rules: '9029', random: '9002', net: '9003' }[level] })
      await startSession(page, level)
      let reloads = 0
      let deals = 1
      let fresh = true
      const places = new Set<string>()
      const placeNow = () =>
        page.evaluate(() => {
          const bar = document.querySelector('[data-test=action-bar] [data-test]')?.getAttribute('data-test')
          return document.querySelector('[data-test=talon] button:not([disabled])') ? 'talon' : (bar ?? 'play')
        })
      let lastPlace = ''
      let sincePlay = 0
      const prefer = [...BID_TRI, '[data-test=announcements] button[data-slot="88"]:not([disabled])']
      /** Reload and "Nadaljuj"; at a bot's turn the state is compared before the bots go on. */
      const reloadHere = async (place?: string) => {
        const before = await settled(page)
        places.add(place ?? (await placeNow()))
        await page.reload()
        await page.goto(BASE)
        await tap(page, '[data-test=resume]')
        await page.locator('[data-test=table]').waitFor()
        if (place === undefined) await waitForTurn(page)
        // On the result sheet the deal's review (spec 023) comes from the
        // worker after the reload; wait until the sheet has settled.
        const after = place === 'result' ? await settled(page) : await tableState(page)
        expect(after, `reload ${reloads + 1} (${place ?? 'user'})`).toEqual(before)
        reloads++
      }
      let resultReloaded = false
      while (reloads < 10) {
        if (await page.locator('[data-test=result]').count()) {
          if (!resultReloaded) {
            // A reload on the result sheet gives back the same result.
            resultReloaded = true
            await reloadHere('result')
            continue
          }
          // The bots took the actions the engine takes without reloads.
          await seatsOfPlays(page)
          await tap(page, '[data-test=next-deal]')
          await nextDealShown(page)
          deals++
          fresh = true
          continue
        }
        await waitForTurn(page)
        if (fresh && !(await page.locator('[data-test=result]').count())) {
          // A reload at the user's first turn of a deal: the bidding.
          fresh = false
          await reloadHere()
          continue
        }
        await play(page, 1, prefer)
        // Once per deal: a reload while a bot is to act, outside a trick
        // pause. 150 ms is less than the bot delay (250 ms at "hitro"), so
        // no bot step starts; settled() lets the user's own step land.
        await page.clock.runFor(150)
        await settled(page)
        const botsTurn = await page.evaluate(
          () =>
            !document.querySelector('[data-test=result]') &&
            !document.querySelector('[data-test=table] button[data-slot]:not([disabled])') &&
            !document.querySelector('[data-test=discard-confirm]') &&
            !document.querySelector('[data-test=trick] .slot.winner'),
        )
        if (botsTurn && !places.has(`bots ${deals}`)) {
          await reloadHere(`bots ${deals}`)
          continue
        }
        await waitForTurn(page)
        if (await page.locator('[data-test=result]').count()) continue
        // Reload where the place changes, and every third card in play.
        const place = await placeNow()
        sincePlay = place === lastPlace ? sincePlay + 1 : 0
        // Cards picked into the discard tray are not sent yet; a reload drops
        // them back into the hand. So no reload with a filled tray.
        const trayFilled = (await page.locator('[data-test=tray] .tray-card').count()) > 0
        if (!trayFilled && (place !== lastPlace || sincePlay % 3 === 2)) {
          lastPlace = place
          await reloadHere()
        }
      }
      await play(page)
      await seatsOfPlays(page)
      console.log(`criterion 49, ${level}: ${reloads} reloads over ${deals} deals; places: ${[...places].join(', ')}`)
    })
  }
})

test.describe('criterion 25 for the table', () => {
  for (const size of [
    { width: 360, height: 800 },
    { width: 412, height: 915 },
    { width: 1280, height: 800 },
  ]) {
    test(`no sideways scroll at ${size.width} x ${size.height}`, async ({ page }) => {
      await page.setViewportSize(size)
      await page.clock.install()
      await prepare(page, { seed: '55' })
      await startSession(page, 'rules')
      for (let i = 0; i < 30; i++) {
        await step(page)
        await page.clock.runFor(700)
        const [scroll, client] = await page.evaluate(() => [
          document.scrollingElement!.scrollWidth,
          document.scrollingElement!.clientWidth,
        ])
        expect(scroll).toBeLessThanOrEqual(client)
      }
      if (size.width > 900) {
        const box = (await page.locator('[data-test=table]').boundingBox())!
        expect(Math.abs(box.x - (size.width - box.x - box.width))).toBeLessThanOrEqual(2)
      }
    })
  }
})

test.describe('criterion 58: a whole deal offline', () => {
  // At "net" the weights come from the service worker's cache (spec 022, criterion 24).
  for (const level of ['rules', 'net'] as const) {
    test(`after one online load, a deal is played with the network off, ${level}`, async ({ page, context }) => {
      await page.clock.install()
      await prepare(page, { seed: '31337' })
      await page.goto(BASE)
      await page.evaluate(async () => {
        await navigator.serviceWorker.ready
      })
      await page.reload()
      await context.setOffline(true)
      await page.reload()
      await startSession(page, level)
      await play(page)
      await expect(page.locator('[data-test=result]')).toBeVisible()
      if (level === 'net') await seatsOfPlays(page)
    })
  }
})
