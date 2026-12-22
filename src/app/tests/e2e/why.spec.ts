// Browser tests of spec 027, criteria 8, 10 and 14, on the two seeds of
// docs/demo.md: what the choice depends on, and the learner's move against the
// agent's with its counterfactual. With SHOTS=1 (Chromium only) it writes the
// screenshots at 390 x 800 into docs/design/app-027/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { BASE, prepare } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-027/', import.meta.url)
const SLOW = { timeout: 240_000 }

async function shoot(page: Page, name: string): Promise<void> {
  if (!SHOTS || test.info().project.name !== 'chromium') return
  mkdirSync(SHOT_DIR, { recursive: true })
  await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
}

/** The seeded address, the level "Agent" at "Težko", "Začni". */
async function start(page: Page, address: string): Promise<void> {
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await prepare(page)
  await page.goto(BASE + address)
  await expect(page.locator('[data-test=seed-line]')).toBeVisible()
  await page.locator('[data-test=level-net]').click(SLOW)
  await page.locator('[data-test=step-0]').click()
  await page.locator('[data-test=start]:not([disabled])').click(SLOW)
  await page.locator('[data-test=hand] [data-card]').first().waitFor(SLOW)
}

test('demo, play: "Namig" says "Ena", "Več" shows the cards the choice depends on', async ({ page }) => {
  test.setTimeout(600_000)
  await start(page, '#/igra?seme=98')
  await page.locator('[data-test=hint]').click(SLOW)
  await expect(page.locator('[data-test=explain] [data-id=T1]')).toContainText('ena', SLOW)
  await expect(page.locator('[data-test=weights]')).toHaveCount(0)
  await page.locator('[data-test=explain-more]').click()
  await expect(page.locator('[data-test=weights] [data-id=A0]')).toBeVisible(SLOW)
  await expect(page.locator('[data-test=why-wait]')).toHaveCount(0)
  await shoot(page, 'namig')
  const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)
  expect(sideways).toBe(0)
})

test('demo, coached play: a pass is stopped, "Zakaj?" shows the move against the agent’s', async ({ page }) => {
  test.setTimeout(600_000)
  await start(page, '#/vodena-igra?seme=48')
  await page.locator('[data-test=table] button[data-slot="0"]:not([disabled])').click(SLOW)
  await expect(page.locator('[data-test=coach-text]')).toContainText('solo tri', SLOW)
  await page.locator('[data-test=coach-why]').click()
  await expect(page.locator('[data-id=K1]')).toContainText('naprej', SLOW)
  await expect(page.locator('[data-id=C1]')).toHaveText(
    'Če bi namesto karte tarok I imel tarok II, bi tudi agent izbral tvojo potezo.',
    SLOW,
  )
  await shoot(page, 'zakaj')
})
