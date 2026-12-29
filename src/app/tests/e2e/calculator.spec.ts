// Browser tests of spec 052: "Računalo" with the look rules of spec 035,
// offline and by keyboard. With SHOTS=1 (Chromium only) it writes the
// screenshots at 390 x 800 into docs/design/app-052/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { looksRight } from './look'
import { BASE, prepare } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-052/', import.meta.url)

async function check(page: Page, name: string): Promise<void> {
  if (SHOTS && test.info().project.name === 'chromium') {
    mkdirSync(SHOT_DIR, { recursive: true })
    await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)), fullPage: true })
  }
  await looksRight(page, name)
}

test('a deal goes in, the entries come out, and the evening adds up', async ({ page }) => {
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await prepare(page)
  await page.goto(BASE)
  await page.locator('[data-test=link-calculator]').click()
  await expect(page).toHaveURL(/#\/racunalo$/)
  await check(page, 'prazno')

  // Dve: 50 points is 15 over 35, so 20 + 15 for the declarer and the partner.
  await page.locator('[data-test=calc-contract-2]').click()
  await page.locator('[data-test=calc-declarer-0]').click()
  await page.locator('[data-test=calc-partner-2]').click()
  await page.locator('[data-test=calc-own]').fill('50')
  await expect(page.locator('[data-test=calc-others]')).toHaveValue('20')
  await expect(page.locator('[data-test=calc-after]')).toBeVisible()
  await check(page, 'igra')
  await page.locator('[data-test=calc-add]').click()
  await expect(page.locator('[data-test=calc-row] td')).toHaveText(['+35', '0', '+35', '0'])

  // Klop: the last field fills itself.
  await page.locator('[data-test=calc-contract-0]').click()
  for (const [s, n] of [[0, 10], [1, 20], [2, 30]]) await page.locator(`[data-test=calc-klop-${s}]`).fill(String(n))
  const last = page.locator('[data-test=calc-klop-3]')
  await expect(last).toHaveValue('10')
  // Put right with real keys.
  await last.click()
  await page.keyboard.press('End')
  await page.keyboard.press('Backspace')
  await page.keyboard.press('Backspace')
  await expect(last).toHaveValue('')
  await page.keyboard.type('11')
  await expect(last).toHaveValue('11')
  await last.fill('10')
  await check(page, 'klop')
  await page.locator('[data-test=calc-add]').click()
  await expect(page.locator('[data-test=calc-row]')).toHaveCount(2)
  await expect(page.locator('[data-test=calc-totals] td')).toHaveText(['+25', '−20', '+5', '−10'])
  // Klop gave everybody a radelc.
  await expect(page.locator('[data-test=calc-radelci-0]')).toHaveText('1')

  await page.reload()
  await expect(page.locator('[data-test=calc-row]')).toHaveCount(2)
  await page.locator('[data-test=calc-undo]').click()
  await expect(page.locator('[data-test=calc-row]')).toHaveCount(1)
  await expect(page.locator('[data-test=calc-radelci-0]')).toHaveText('0')
  await page.locator('[data-test=calc-wipe]').click()
  await expect(page.locator('[data-test=calc-wipe-no]')).toBeFocused()
  await check(page, 'pobrisi')
  await page.locator('[data-test=calc-wipe-yes]').click()
  await expect(page.locator('[data-test=calc-record]')).toHaveCount(0)
})

test('every field is reachable by keyboard', async ({ page, browserName }) => {
  await prepare(page)
  await page.goto(BASE + '#/racunalo')
  await page.locator('[data-test=calc-contract-1]').click()
  await page.locator('[data-test=calc-declarer-0]').click()
  await page.locator('[data-test=calc-said] summary').click()
  const fields = await page.locator('main').locator('button:not([disabled]), input, select, summary').count()
  await page.locator('[data-test=calc-contract-0]').focus()
  const seen = new Set<string>()
  // Safari's Tab goes over buttons only with Alt.
  const tab = browserName === 'webkit' ? 'Alt+Tab' : 'Tab'
  for (let i = 0; i < fields + 2; i++) {
    const at = await page.evaluate(() => {
      const el = document.activeElement
      return el?.closest('main') ? (el.getAttribute('data-test') ?? el.tagName) : ''
    })
    if (at) seen.add(at)
    await page.keyboard.press(tab)
  }
  expect(seen.size).toBe(fields)
})

test('offline after one online load', async ({ page, context }) => {
  await page.goto(BASE)
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => null))
  await page.reload()
  expect(await page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true)
  await context.setOffline(true)
  await page.goto(BASE + '#/racunalo')
  await page.reload()
  await page.locator('[data-test=calc-contract-7]').click()
  await page.locator('[data-test=calc-declarer-1]').click()
  await page.locator('[data-test=calc-won-yes]').click()
  await expect(page.locator('[data-test=calc-after]')).toBeVisible()
})
