// Browser test of spec 028 (criterion 14): from the hub through the whole
// lesson "Varovanje monda", one answer beside the taught one, to the done
// mark. The first step of "Štetje tarokov" shows the pad. With SHOTS=1
// (Chromium only) it writes the screenshots at 390 x 800 into
// docs/design/app-028/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { answer, stepsOf, toQuestion } from './lesson-play'
import { BASE, prepare } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-028/', import.meta.url)

async function shot(page: Page, name: string) {
  if (!SHOTS || test.info().project.name !== 'chromium') return
  mkdirSync(SHOT_DIR, { recursive: true })
  await page.waitForTimeout(700)
  await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
}

const steps = stepsOf('varovanje-monda')

const overflow = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)
test('spec 028: a lesson from the hub to the done mark', async ({ page }) => {
  test.setTimeout(180_000)
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await prepare(page)
  await page.goto(BASE)
  await page.locator('[data-test=tile-learn]').click()
  await expect(page.locator('[data-test=lessons] .entry')).toHaveCount(6)
  await expect(page.locator('[data-test=lesson-done]')).toHaveCount(0)
  await shot(page, 'ucenje')

  await page.locator('[data-test=lesson-stetje-tarokov]').click()
  await toQuestion(page)
  await shot(page, 'stevilo')
  await page.locator('[data-test=lesson-seen]').click()
  await expect(page.locator('[data-test=seen-tricks]')).toBeVisible()
  await shot(page, 'odigrane-karte')
  await page.locator('[data-test=seen-close]').click()
  await page.locator('[data-test=digit-2]').click()
  await page.locator('[data-test=digit-ok]').click()
  await expect(page.locator('[data-test=lesson-count]')).toHaveText('Prav. Zunaj: 2.')
  await shot(page, 'stevilo-odgovor')
  await page.locator('[data-test=back]').click()

  await page.locator('[data-test=lesson-varovanje-monda]').click()
  await expect(page.locator('[data-test=lesson-playing]')).toBeVisible({ timeout: 30_000 })
  await shot(page, 'igra-tece')
  for (const [n, s] of steps.entries()) {
    await toQuestion(page)
    expect(await overflow(page)).toBeLessThanOrEqual(0)
    if (n === 0) await shot(page, 'vprasanje')
    const slot = n === 0 ? s.wrong : s.taught
    await answer(page, slot)
    await expect(page.locator('[data-test=lesson-stored]')).toHaveCount(n === 0 ? 1 : 0)
    if (n === 0) await shot(page, 'odgovor-drugacen')
    if (n === 1) await shot(page, 'odgovor-enak')
    await page.locator('[data-test=lesson-next]').click()
  }
  await expect(page.locator('[data-test=lesson-point]')).toBeVisible({ timeout: 30_000 })
  await shot(page, 'poanta')
  await page.locator('[data-test=lesson-back]').click()
  await expect(page.locator('[data-test=lesson-varovanje-monda] [data-test=lesson-done]')).toBeVisible()
  await expect(page.locator('[data-test=lesson-done]')).toHaveCount(1)
})

for (const id of ['pagat-ultimo', 'klicana-barva', 'klop']) {
  test(`spec 028: "${id}" to the end, the taught move at every step`, async ({ page }) => {
    test.setTimeout(180_000)
    if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
    await prepare(page)
    await page.goto(`${BASE}#/lekcija/${id}`)
    for (const [n, s] of stepsOf(id).entries()) {
      await toQuestion(page)
      expect(await overflow(page)).toBeLessThanOrEqual(0)
      await shot(page, `${id}-${n + 1}`)
      await answer(page, s.taught)
      await expect(page.locator('[data-test=lesson-stored]')).toHaveCount(0)
      if (n === 0) await shot(page, `${id}-odgovor`)
      await page.locator('[data-test=lesson-next]').click()
    }
    await expect(page.locator('[data-test=lesson-point]')).toBeVisible({ timeout: 30_000 })
  })
}
