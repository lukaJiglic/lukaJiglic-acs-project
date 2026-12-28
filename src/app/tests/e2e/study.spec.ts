// Browser tests of spec 051: a puzzle from an own mistake, a round of bidding
// practice and the progress, with the look rules of spec 035. With SHOTS=1
// (Chromium only) it writes the screenshots at 390 x 800 into
// docs/design/app-051/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { looksRight } from './look'
import { BASE, play, prepare, press } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-051/', import.meta.url)
const SLOW = { timeout: 300_000 }

async function check(page: Page, name: string): Promise<void> {
  if (SHOTS && test.info().project.name === 'chromium') {
    mkdirSync(SHOT_DIR, { recursive: true })
    await page.clock.runFor(1500)
    await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
  }
  await looksRight(page, name)
}

async function begin(page: Page): Promise<void> {
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await page.clock.install()
  await prepare(page, { seed: '35001' })
}

/** The page's own time goes on while the engine works in real time. */
async function until(page: Page, selector: string): Promise<void> {
  await expect(async () => {
    await page.clock.runFor(700)
    expect(await page.locator(selector).count()).toBeGreaterThan(0)
  }).toPass(SLOW)
}

/** A deal against the bots, played by the helper's fixed rule: it makes mistakes. */
async function deal(page: Page): Promise<void> {
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=hand] [data-card]').first().waitFor()
  await play(page)
}

/** One answer at the table of a puzzle or a hand: the first legal action, or the cards of a discard. */
async function answer(page: Page): Promise<void> {
  for (let i = 0; i < 40; i++) {
    if (await page.locator('[data-test=lesson-answer]').count()) return
    await page.evaluate(() => {
      const confirm = document.querySelector<HTMLButtonElement>('[data-test=discard-confirm]')
      if (confirm && !confirm.disabled) return confirm.click()
      const within = confirm ? '[data-test=hand] ' : ''
      document.querySelector<HTMLButtonElement>(`${within}button[data-slot]:not([disabled])`)?.click()
    })
    await page.clock.runFor(700)
  }
  await until(page, '[data-test=lesson-answer]')
}

test('"Uganke" and "Napredek": the mistakes of a deal, asked again', async ({ page }) => {
  test.setTimeout(900_000)
  await begin(page)
  await page.goto(BASE + '#/uganke')
  await expect(page.locator('[data-test=puzzles-none]')).toBeVisible(SLOW)
  await check(page, 'uganke-prazno')
  await deal(page)

  await page.goto(BASE + '#/uganke')
  await until(page, '[data-test=lesson-question]')
  const table = page.locator('[data-test=lesson]')
  await expect(table).toBeVisible()
  // Nothing of what came later: no grade, no answer, no result.
  await expect(page.locator('[data-test=puzzle-then]')).toHaveCount(0)
  await expect(page.locator('[data-test=result]')).toHaveCount(0)
  await check(page, 'uganka')
  const open = await page.locator('[data-test=puzzles-open]').innerText()
  await page.locator('[data-test=puzzle-seen]').click()
  await check(page, 'uganka-do-zdaj')
  await press(page, '[data-test=seen-close]')
  await answer(page)
  await expect(page.locator('[data-test=puzzle-then]')).toBeVisible()
  await check(page, 'uganka-odgovor')
  await press(page, '[data-test=puzzle-why]')
  await until(page, '[data-test=explain-close]')
  await check(page, 'uganka-zakaj')
  await press(page, '[data-test=explain-close]')
  const solved = (await page.locator('[data-test=puzzle-verdict]').innerText()).startsWith('Re')
  await page.reload()
  await until(page, '[data-test=lesson-question], [data-test=puzzles-none]')
  if (!solved) await expect(page.locator('[data-test=puzzles-open]')).toHaveText(open)
  else if (await page.locator('[data-test=puzzles-open]').count()) await expect(page.locator('[data-test=puzzles-open]')).not.toHaveText(open)

  await page.goto(BASE + '#/ucenje')
  await until(page, '[data-test=learn-puzzles]')
  await check(page, 'ucenje')
  await page.goto(BASE + '#/napredek')
  await until(page, '[data-test=progress-deals]')
  await expect(page.locator('[data-test=progress-deals]')).toContainText('1')
  await expect(page.locator('[data-test=progress-few]')).toBeVisible()
  await expect(page.locator('[data-test=progress-table] tbody tr')).toHaveCount(1)
  await check(page, 'napredek')
})

test('"Vadba licitiranja": ten hands, each with the word of the agent', async ({ page }) => {
  test.setTimeout(900_000)
  await begin(page)
  await page.goto(BASE + '#/vadba-licitiranja')
  await until(page, '[data-test=lesson-question]')
  await check(page, 'vadba')
  for (let n = 1; n <= 10; n++) {
    await expect(page.locator('[data-test=bid-count]')).toContainText(`${n}/10`)
    await answer(page)
    await expect(page.locator('[data-test=bid-share]').first()).toBeVisible()
    if (n === 1) {
      await check(page, 'vadba-odgovor')
      await press(page, '[data-test=bid-why]')
      await until(page, '[data-test=explain-close]')
      await press(page, '[data-test=explain-close]')
    }
    await press(page, '[data-test=bid-next]')
    await until(page, '[data-test=lesson-question], [data-test=bid-result]')
  }
  await expect(page.locator('[data-test=bid-result]')).toContainText('10')
  await check(page, 'vadba-izid')
  const others = page.locator('[data-test=bid-other]')
  if (await others.count()) {
    await others.first().click()
    await until(page, '[data-test=bid-share]')
    await press(page, '[data-test=bid-next]')
  }
  await expect(page.locator('[data-test=bid-result]')).toBeVisible()
  // No deal of the practice is in the lists.
  await page.goto(BASE + '#/pregledi')
  await expect(page.locator('[data-test=reviews-none]')).toBeVisible()
})
