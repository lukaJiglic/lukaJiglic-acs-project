// Criterion 59: a new deploy never reloads the page; the new version takes
// over at the next start. The test server switches from the first build to
// a second build ("next") while the page is open.
import { expect, test } from '@playwright/test'

const BASE = '/lukaJiglic-acs-project/'
const SERVER = 'http://127.0.0.1:4180'

test.afterEach(async ({ request }) => {
  await request.get(`${SERVER}/__switch/first`)
})

test('a new deploy waits for the next start', async ({ page, context, request }) => {
  await request.get(`${SERVER}/__switch/first`)
  await page.goto(BASE)
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready
  })
  // The worker never claims an open page; the second load is controlled.
  await page.reload()
  expect(await page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true)
  const first = await page.locator('[data-test=app-version]').textContent()
  expect(first).not.toContain('next')
  await page.evaluate(() => ((window as unknown as { marker: number }).marker = 42))

  await request.get(`${SERVER}/__switch/next`)
  await page.evaluate(async () => {
    const reg = (await navigator.serviceWorker.getRegistration())!
    await reg.update()
    for (let i = 0; i < 100 && !reg.waiting; i++) await new Promise((r) => setTimeout(r, 100))
    if (!reg.waiting) throw new Error('the new service worker did not install')
  })

  // The open page is untouched: same document, same version.
  expect(await page.evaluate(() => (window as unknown as { marker?: number }).marker)).toBe(42)
  await expect(page.locator('[data-test=app-version]')).toHaveText(first!)

  // The next start of the app gets the new version.
  await page.close()
  const again = await context.newPage()
  await expect
    .poll(async () => {
      await again.goto(BASE)
      return again.locator('[data-test=app-version]').textContent()
    }, { timeout: 15000 })
    .toContain('next')
})
