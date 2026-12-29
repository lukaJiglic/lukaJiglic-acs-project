// Browser tests of the shell: criteria 25, 31, 32 and 58 (offline start).
import { readFileSync } from 'node:fs'
import { expect, test, type Page } from '@playwright/test'

const BASE = '/lukaJiglic-acs-project/'
const ROUTES = ['#/', '#/igra', '#/nastavitve']
const SIZES = [
  { width: 360, height: 800 },
  { width: 412, height: 915 },
  { width: 1280, height: 800 },
]

async function noSideScroll(page: Page): Promise<void> {
  const [scroll, client] = await page.evaluate(() => [
    document.scrollingElement!.scrollWidth,
    document.scrollingElement!.clientWidth,
  ])
  expect(scroll).toBeLessThanOrEqual(client)
}

/**
 * Waits for the service worker of the first load, then loads again: the
 * worker never claims an open page (criterion 59), so the second load is
 * the first one it serves.
 */
async function controlled(page: Page): Promise<void> {
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready
  })
  await page.reload()
  expect(await page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true)
}

test.describe('criterion 25: no page scrolls sideways', () => {
  for (const size of SIZES) {
    test(`${size.width} x ${size.height}`, async ({ page }) => {
      await page.setViewportSize(size)
      for (const route of ROUTES) {
        await page.goto(BASE + route)
        await page.locator('[data-test=page]').waitFor()
        await noSideScroll(page)
      }
    })
  }

  test('above 900 px the content column is centred', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 })
    await page.goto(BASE)
    const box = (await page.locator('[data-test=page]').boundingBox())!
    expect(Math.abs(box.x - (1280 - box.x - box.width))).toBeLessThanOrEqual(2)
    expect(box.width).toBeLessThan(900)
  })
})

test.describe('criterion 30: the footer, through the real worker', () => {
  test('shows the app version, the engine version and the model (spec 022, criterion 21)', async ({ page }) => {
    const cargo = readFileSync(new URL('../../../engine/Cargo.toml', import.meta.url), 'utf8')
    const engine = cargo.match(/^version\s*=\s*"([^"]+)"/m)![1]
    await page.goto(BASE)
    await expect(page.locator('[data-test=footer]')).toContainText(`pogon ${engine}`)
    await expect(page.locator('[data-test=footer-model]')).toHaveText('model tarok-c6', { timeout: 30_000 })
  })
})

test.describe('criterion 31: first run', () => {
  test('no "Nadaljuj" card and one intro sentence', async ({ page }) => {
    await page.goto(BASE)
    await expect(page.locator('[data-test=intro]')).toHaveCount(1)
    await expect(page.locator('[data-test=resume]')).toHaveCount(0)
  })
})

test.describe('criterion 32: routes reload at the Pages address, also offline', () => {
  test('online', async ({ page }) => {
    await page.goto(BASE + '#/nastavitve')
    await expect(page.locator('[data-test=settings]')).toBeVisible()
    await page.reload()
    await expect(page.locator('[data-test=settings]')).toBeVisible()
    await page.goto(BASE + '#/igra')
    await page.reload()
    await expect(page.locator('[data-test=setup]')).toBeVisible()
  })

  test('offline after one online load (criterion 58, start offline)', async ({ page, context }) => {
    await page.goto(BASE)
    await controlled(page)
    await context.setOffline(true)
    for (const [route, marker] of [['#/', 'band'], ['#/nastavitve', 'settings'], ['#/igra', 'setup']]) {
      await page.goto(BASE + route)
      await page.reload()
      await expect(page.locator(`[data-test=${marker}]`)).toBeVisible()
    }
    await page.goto(BASE)
    await expect(page.locator('[data-test=net]')).toHaveText('brez povezave')
  })
})

// Both load the weights on a first visit. At the same time, Chromium's cache
// can refuse one of them; if that is the service worker, its install fails
// and the app is not there offline (criterion 58) until a later visit.
test('a first visit: the service worker starts only after the agent has loaded', async ({ page }) => {
  let release = () => {}
  const gate = new Promise<void>((r) => (release = r))
  let asked = 0
  await page.route('**/model-*.safetensors', async (route) => {
    asked++
    await gate
    await route.continue()
  })
  const registrations = () => page.evaluate(async () => (await navigator.serviceWorker.getRegistrations()).length)
  await page.goto(BASE + '#/igra')
  await expect.poll(() => asked).toBe(1)
  await page.waitForTimeout(1000)
  expect(await registrations()).toBe(0)
  release()
  await page.locator('[data-test=step-0]:not([disabled])').waitFor()
  await expect.poll(registrations).toBe(1)
})
