// Spec 036 part 4, criterion 25: the rules screen SC-07 in the browser.
// pagat.com is picked, a session starts under it, the rules line and the
// table menu name it, and a reload keeps the same rules. Screenshots of
// SC-07 at 360 x 800 go to test-results/rules (the Results of the spec).
import { expect, test, type Page } from '@playwright/test'
import { BASE, prepare } from './play'

/** A click without Playwright's wait for animation frames, which the installed clock holds. */
async function tap(page: Page, selector: string) {
  await page.locator(selector).waitFor()
  await page.evaluate((sel) => document.querySelector<HTMLElement>(sel)!.click(), selector)
  await page.clock.runFor(50)
}

test('pagat.com: picked on SC-07, played in the session, kept over a reload', async ({ page }, info) => {
  await prepare(page, { seed: '36' })
  await page.clock.install()
  await page.goto(BASE + '#/')

  // Home: the link "Pravila" opens SC-07.
  await tap(page, '[data-test=link-rules]')
  await expect(page).toHaveURL(/#\/pravila$/)
  await expect(page.locator('[data-test=rules-preset]')).toHaveText('Default')
  if (info.project.name === 'chromium') {
    await page.screenshot({ path: 'test-results/rules/sc07-default-top.png' })
  }

  await tap(page, '[data-test=preset-pagat]')
  await expect(page.locator('[data-test=rules-preset]')).toHaveText('pagat.com')
  await expect(page.locator('[data-test=preset-pagat]')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-test=rules-warning]')).toBeVisible()
  await expect(page.locator('[data-test=opt-S40-b]')).toHaveAttribute('aria-pressed', 'true')
  if (info.project.name === 'chromium') {
    await page.screenshot({ path: 'test-results/rules/sc07-pagat-top.png' })
    await page.locator('[data-test=group-play]').scrollIntoViewIfNeeded()
    await page.screenshot({ path: 'test-results/rules/sc07-pagat-play.png' })
    await page.locator('[data-test=group-session]').scrollIntoViewIfNeeded()
    await page.screenshot({ path: 'test-results/rules/sc07-pagat-session.png' })
  }

  // The setup sheet: the rules line names the preset and says when it applies.
  await page.goto(BASE + '#/igra')
  await expect(page.locator('[data-test=rules-line]')).toHaveText('pagat.com')
  await expect(page.locator('[data-test=rules-note]')).toContainText('naslednjo sejo')
  await expect(page.locator('[data-test=levels-default]')).toBeVisible()
  await tap(page, '[data-test=level-rules]')
  await tap(page, '[data-test=start]')
  await page.locator('[data-test=table]').waitFor()

  // The table menu names the session's rules and opens SC-07 read-only.
  await tap(page, '[data-test=menu]')
  await expect(page.locator('[data-test=menu-rules]')).toContainText('pagat.com')
  await tap(page, '[data-test=menu-rules]')
  await expect(page).toHaveURL(/#\/pravila-seje$/)
  await expect(page.locator('[data-test=read-only]')).toBeVisible()
  await expect(page.locator('[data-test=rules-preset]')).toHaveText('pagat.com')
  await expect(page.locator('[data-test^=preset-]')).toHaveCount(0)
  await expect(page.locator('[data-test=opt-S25-a]')).toBeDisabled()

  // A new choice applies to the next session only: the session's view
  // keeps pagat.com, also after a reload, read from the stored session.
  await page.goto(BASE + '#/pravila')
  await tap(page, '[data-test=preset-taroknet]')
  await page.goto(BASE + '#/pravila-seje')
  await expect(page.locator('[data-test=rules-preset]')).toHaveText('pagat.com')
  await page.reload()
  await expect(page.locator('[data-test=read-only]')).toBeVisible()
  await expect(page.locator('[data-test=rules-preset]')).toHaveText('pagat.com')
  await page.goto(BASE + '#/pravila')
  await expect(page.locator('[data-test=rules-preset]')).toHaveText('Tarok.net')
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=table]').waitFor()
  await tap(page, '[data-test=menu]')
  await expect(page.locator('[data-test=menu-rules]')).toContainText('pagat.com')
})
