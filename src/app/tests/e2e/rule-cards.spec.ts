// Spec 028, criteria 10 and 11: a rule card on the table, "Več" and back,
// at 360 px. The deal is that of the unit tests: the user passes, bids
// klop, and the card "Klop" comes.
import { expect, test } from '@playwright/test'
import { BASE, prepare, step } from './play'

test('a rule card comes, "Več" opens it in the list, and back goes on with the deal', async ({ page }) => {
  await prepare(page, { seed: '7', cards: true })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  const card = page.locator('[data-test=rule-card]')
  const bids = ['[data-slot="0"]:not([disabled])', '[data-slot="1"]:not([disabled])']
  for (let i = 0; i < 200 && !(await card.isVisible()); i++) {
    await step(page, bids)
    await page.waitForTimeout(100)
  }
  await expect(card.locator('h2')).toHaveText('Klop')
  await expect(card).toBeFocused()

  // Never over the hand, inside the page, and every target 44 px high (360 px wide).
  // Read when the card stands still: it slides up into its place in 180 ms.
  await card.evaluate((el) => Promise.all(el.getAnimations().map((x) => x.finished)))
  const at = await page.evaluate(() => ({
    card: document.querySelector('[data-test=rule-card]')!.getBoundingClientRect().bottom,
    hand: document.querySelector('[data-test=hand]')!.getBoundingClientRect().top,
  }))
  expect(at.card).toBeLessThanOrEqual(at.hand + 1)
  expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0)
  for (const b of await card.locator('button').all()) expect((await b.boundingBox())!.height).toBeGreaterThanOrEqual(44)
  await test.info().attach('rule-card', { body: await page.screenshot(), contentType: 'image/png' })

  await page.locator('[data-test=rule-card-more]').click()
  await expect(page.locator('#pravilo-klop')).toBeFocused()
  await expect(page.locator('#pravilo-klop')).toBeInViewport()
  await page.goBack()
  await expect(page.locator('[data-test=table]')).toBeVisible()
  await expect(card).toHaveCount(0)
  await expect(page.locator('[data-test=contract-chip]')).toHaveText('Klop')
  // The deal goes on: the user can act.
  await expect(page.locator('[data-test=hand] button[data-slot]:not([disabled])').first()).toBeVisible({ timeout: 30_000 })
})

test('the trick a card is about stays on the table under it', async ({ page }) => {
  // Seed 10: the mond, led out, falls with the škis.
  await prepare(page, { seed: '10', cards: true })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  const card = page.locator('[data-test=rule-card]')
  const title = card.locator('h2')
  const wish = [3, 4, 2, 110, 111].map((slot) => `[data-slot="${slot}"]:not([disabled])`)
  for (let i = 0; i < 400; i++) {
    if (await card.isVisible()) {
      if (/mondfang/.test((await title.textContent()) ?? '')) break
      await page.locator('[data-test=rule-card-close]').click()
    } else await step(page, wish)
    await page.waitForTimeout(80)
  }
  await expect(title).toContainText('mondfang')
  // Longer than the pause and the flight of a finished trick.
  await page.waitForTimeout(1500)
  const slots = page.locator('[data-test=trick] .slot-card')
  await expect(slots).toHaveCount(4)
  for (const s of await slots.all()) expect(await s.evaluate((el) => getComputedStyle(el).opacity)).toBe('1')
  await test.info().attach('mondfang', { body: await page.screenshot(), contentType: 'image/png' })
  await page.locator('[data-test=rule-card-close]').click()
  await expect(card).toHaveCount(0)
})
