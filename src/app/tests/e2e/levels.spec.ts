// Browser tests of spec 030, criteria 1 to 4: the levels screen and the
// seeded address. With SHOTS=1 (Chromium only) it writes the screenshot of
// the levels screen at 390 x 800 into docs/design/app-030/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { BASE, prepare, step } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-030/', import.meta.url)

async function shoot(page: Page, name: string): Promise<void> {
  if (!SHOTS || test.info().project.name !== 'chromium') return
  mkdirSync(SHOT_DIR, { recursive: true })
  await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)), fullPage: true })
}

const handOf = (page: Page) => page.evaluate(() => [...new Set([...document.querySelectorAll('[data-test=hand] [data-card]')].map((c) => c.getAttribute('data-card')))])

test('the levels screen: from Home, without sideways scroll, "Izberi" is kept over a reload', async ({ page }) => {
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await prepare(page)
  await page.goto(BASE)
  await page.locator('[data-test=link-levels]').click()
  await expect(page.locator('[data-test=level-row]')).toHaveCount(5)
  await expect(page.locator('[data-test=level-measure]')).toHaveCount(3)
  await shoot(page, 'levels')
  const fit = await page.evaluate(() => ({
    sideways: document.documentElement.scrollWidth - document.documentElement.clientWidth,
    short: [...document.querySelectorAll('[data-test=level-pick]')].filter((b) => b.getBoundingClientRect().height < 47.5).length,
  }))
  expect(fit).toEqual({ sideways: 0, short: 0 })
  await page.locator('[data-level=rules] [data-test=level-pick]').click()
  await page.reload()
  await expect(page.locator('[data-level=rules] [data-test=level-pick]')).toHaveAttribute('aria-pressed', 'true')
  await page.goto(BASE + '#/igra')
  await expect(page.locator('[data-test=level-rules]')).toHaveAttribute('aria-pressed', 'true')
})

test('the seeded address deals the same hand twice; a reload after the start resumes', async ({ page }) => {
  const hands: (string | null)[][] = []
  for (let i = 0; i < 2; i++) {
    await prepare(page)
    await page.goto(BASE + '#/igra?seme=830')
    await expect(page.locator('[data-test=seed-line]')).toHaveText('Seme: 830')
    await page.locator('[data-test=level-rules]').click()
    await page.locator('[data-test=start]').click()
    await page.locator('[data-test=hand] [data-card]').first().waitFor()
    await expect.poll(async () => (await handOf(page)).length).toBe(12)
    hands.push(await handOf(page))
    expect(new URL(page.url()).hash).toBe('#/igra')
    // One step is enough for the session to be stored.
    await step(page)
    await page.reload()
    await page.locator('[data-test=table]').waitFor()
    await expect(page.locator('[data-test=seed-line]')).toHaveCount(0)
    await page.goto(BASE)
  }
  expect(hands[1]).toEqual(hands[0])
})
