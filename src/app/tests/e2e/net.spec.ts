// Spec 022 in the browser, in real time (no installed clock: the step times
// and long tasks are measured): criterion 22 (no task over 50 ms on the page
// thread while the agent decides) and 27 (G14's move time; the CI proxy of
// a phone is a ×4 slowdown). Chromium only: WebKit has neither the
// long-task observer nor CPU throttling.
import { expect, test, type CDPSession, type Page } from '@playwright/test'
import { BASE, prepare, step } from './play'

interface Run {
  longTasks: number[]
  moveTimes: string
  median: number
  p95: number
  n: number
}

/**
 * Throttles the page thread. Chromium refuses CPU throttling for workers
 * ("Operation is only supported for pages, not workers", checked on
 * 2026-12-05), so the engine worker runs at full speed. The test then
 * scales the measured step by the rate (a deviation of criterion 27,
 * recorded in the spec's Results).
 */
async function throttlePage(page: Page, rate: number): Promise<CDPSession> {
  const cdp = await page.context().newCDPSession(page)
  await cdp.send('Emulation.setCPUThrottlingRate', { rate })
  return cdp
}

/** One whole deal at the level "net" in real time at "hitro"; then Settings' move-time line. */
async function playNetDeal(page: Page): Promise<Run> {
  await page.addInitScript(() => {
    const w = window as unknown as { longTasks: number[]; measuring: boolean }
    w.longTasks = []
    w.measuring = false
    new PerformanceObserver((list) => {
      for (const e of list.getEntries()) if (w.measuring) w.longTasks.push(e.duration)
    }).observe({ type: 'longtask', buffered: false })
  })
  await prepare(page, { seed: '27027' })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=step-0]:not([disabled])').waitFor({ timeout: 60_000 })
  await page.locator('[data-test=level-net]').click()
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=table]').waitFor()
  // From the first bot decision to the end of the deal.
  await page.evaluate(() => ((window as unknown as { measuring: boolean }).measuring = true))
  for (let i = 0; i < 2000; i++) {
    const r = await step(page)
    if (r === 'over') break
    await page.waitForTimeout(r === 'acted' ? 50 : 150)
  }
  await expect(page.locator('[data-test=result]')).toBeVisible()
  const longTasks = await page.evaluate(() => (window as unknown as { longTasks: number[] }).longTasks)
  // Settings shows the move times of this page (criterion 32).
  await page.evaluate(() => (location.hash = '#/nastavitve'))
  const moveTimes = (await page.locator('[data-test=about-move-time]').textContent())!.trim()
  const m = moveTimes.match(/mediana (\d+) ms · p95 (\d+) ms \((\d+) potez\)/)
  expect(m, moveTimes).not.toBeNull()
  return { longTasks, moveTimes, median: Number(m![1]), p95: Number(m![2]), n: Number(m![3]) }
}

test.describe('spec 022, criteria 22 and 27: the agent in real time', () => {
  test.skip(({ browserName }) => browserName !== 'chromium', 'long tasks and CPU throttling are Chromium only')

  test('no throttling: no long task on the page thread; the move time is reported', async ({ page }) => {
    test.setTimeout(180_000)
    const run = await playNetDeal(page)
    console.log(`criterion 27, no throttling: ${run.moveTimes}; long tasks ${JSON.stringify(run.longTasks)}`)
    expect(run.n).toBeGreaterThan(20)
    expect(run.longTasks.filter((d) => d > 50)).toEqual([])
  })

  test('×4: the page throttled, the worker step scaled; p95 at most 500 ms', async ({ page }) => {
    test.setTimeout(300_000)
    const RATE = 4
    await throttlePage(page, RATE)
    const run = await playNetDeal(page)
    console.log(
      `criterion 27, page throttled x${RATE}: ${run.moveTimes}; scaled p95 ${run.p95 * RATE} ms; long tasks ${JSON.stringify(run.longTasks)}`,
    )
    expect(run.n).toBeGreaterThan(20)
    expect(run.p95 * RATE).toBeLessThanOrEqual(500)
  })
})
