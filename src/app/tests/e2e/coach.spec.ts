// Browser tests of spec 026 (criterion 25): a coached deal with a held move,
// "Zakaj?", "Vzemi nazaj", another move, the end of the deal, the grades in
// the review, and "Pregledi". With SHOTS=1 (Chromium only) it writes the
// screenshots at 390 x 800 into docs/design/app-026/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { BASE, prepare, step } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-026/', import.meta.url)

async function shot(page: Page, name: string) {
  if (!SHOTS || test.info().project.name !== 'chromium') return
  mkdirSync(SHOT_DIR, { recursive: true })
  await page.clock.runFor(1500)
  await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
}

/** Lets real time pass for the engine and page time for the app until `selector` is there. */
async function until(page: Page, selector: string) {
  for (let i = 0; i < 600 && (await page.locator(selector).count()) === 0; i++) {
    await page.clock.runFor(50)
    await page.waitForTimeout(20)
  }
  await expect(page.locator(selector).first()).toBeVisible()
}

const BANNER = '[data-test=coach-banner]'
const QUIET = ['[data-test=announcements] button[data-slot="88"]']

/** Plays on with the first legal action until the coach stops one, or the deal ends. */
async function toBanner(page: Page): Promise<'held' | 'over'> {
  for (let i = 0; i < 2000; i++) {
    if (await page.locator(BANNER).count()) return 'held'
    if ((await step(page, QUIET)) === 'over') return 'over'
    await page.clock.runFor(700)
    await page.waitForTimeout(15)
  }
  throw new Error('neither a banner nor the end of the deal')
}

const overflow = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)

test('spec 026: a coached deal from the hub to the review', async ({ page }) => {
  test.setTimeout(180_000)
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await page.clock.install()
  await prepare(page, { seed: '26' })
  await page.goto(BASE)
  await page.locator('[data-test=tile-learn]').click()
  await shot(page, 'ucenje')
  await page.locator('[data-test=learn-coached]').click()
  await expect(page.locator('[data-test=strictness-medium]')).toHaveAttribute('aria-pressed', 'true')
  await until(page, '[data-test=start]:not([disabled])')
  await page.locator('[data-test=level-rules]').click()
  await shot(page, 'vodena-igra')
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=table]').waitFor()
  await expect(page.locator('[data-test=mode-badge]')).toHaveText('Vodena')

  // A held move: the banner stands in the strip's place and leaves the hand free.
  expect(await toBanner(page)).toBe('held')
  await expect(page.locator('[data-test=coach-text]')).toHaveText(/^Agent bi .+\. (Tvoja poteza: .+(, približno −\d+ točk.?| \(.+\))\.|Poteze ».+« skoraj nikoli ne izbere\.)$/)
  await expect(page.locator('[data-test=strip]')).toHaveCount(0)
  const inside = await page.evaluate(() => {
    const banner = document.querySelector('[data-test=coach-banner]')!.getBoundingClientRect()
    return { banner: banner.bottom, hand: document.querySelector('[data-test=hand]')!.getBoundingClientRect().top }
  })
  expect(inside.banner).toBeLessThanOrEqual(inside.hand)
  expect(await overflow(page)).toBeLessThanOrEqual(0)
  await shot(page, 'pasica')

  await page.locator('[data-test=coach-why]').click()
  await until(page, '[data-test=layer1]')
  await page.locator('[data-test=explain-more]').click()
  await expect(page.locator('[data-test=own-tag]').first()).toHaveText('tvoja')
  await shot(page, 'pasica-zakaj')
  await page.locator('[data-test=explain-close]').click()

  // Taken back: the decision is open; the agent's own move goes through at once.
  await page.locator('[data-test=coach-back]').click()
  await expect(page.locator(BANNER)).toHaveCount(0)
  await until(page, '[data-test=hint]')
  await page.locator('[data-test=hint]').click()
  await until(page, '[data-test=layer1]')
  const agents = page.locator('[data-test=table] button.agent')
  await expect(agents.first()).toBeVisible()
  await page.evaluate(() => document.querySelector<HTMLElement>('[data-test=table] button.agent')!.click())
  await until(page, '[data-test=coach-tick]')
  await shot(page, 'kot-agent')

  // Every later stop is played anyway.
  while ((await toBanner(page)) === 'held') {
    await page.locator('[data-test=coach-play]').click()
    await expect(page.locator(BANNER)).toHaveCount(0)
  }
  await until(page, '[data-test=grades-mistakes]')
  await expect(page.locator('[data-test=coached]')).toHaveText(/^vodena igra · ustavljen: \d+ · vzeto nazaj: 1$/)
  await expect(page.locator('[data-test=row-coached]')).toHaveText(/^vodena igra · ustavljen: \d+ · vzeto nazaj: 1$/)
  await page.locator('[data-test=grades]').scrollIntoViewIfNeeded()
  await shot(page, 'ocene')
  await page.locator('[data-test=moment]').first().click()
  await until(page, '[data-test=explain].as-review [data-test=layer2]')
  await expect(page.locator('[data-test=explain] [data-test=own-tag]').first()).toBeVisible()
  await shot(page, 'kljucni-trenutek')
  await page.locator('[data-test=explain-close]').click()
  await page.locator('[data-test=sec-tricks]').evaluate((el: HTMLDetailsElement) => (el.open = true))
  await expect(page.locator('[data-test=sec-tricks] [data-test=grade]').first()).toBeVisible()
  expect(await overflow(page)).toBeLessThanOrEqual(0)
  await page.locator('[data-test=trick-play] [data-test=grade]').first().scrollIntoViewIfNeeded()
  await shot(page, 'pregled-stihi')

  // "Pregledi": the deal is in the list with its mistakes, and opens.
  const mistakes = await page.locator('[data-test=grades-mistakes]').textContent()
  await page.evaluate(() => (location.hash = '#/pregledi'))
  await until(page, '[data-test=review-row]')
  await expect(page.locator('[data-test=review-mistakes]').first()).toHaveText(mistakes!)
  await shot(page, 'pregledi')
  await page.locator('[data-test=review-row]').first().click()
  await until(page, '[data-test=review-sheet] [data-test=grades-mistakes]')
})
