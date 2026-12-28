// Browser tests of spec 050: a deal from a link, the daily deal, "Igraj od tu",
// the code of the rules and the data in the settings, with the look rules of
// spec 035. With SHOTS=1 (Chromium only) it writes the screenshots at
// 390 x 800 into docs/design/app-050/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { looksRight } from './look'
import { BASE, play, prepare, press, stored } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-050/', import.meta.url)
const SLOW = { timeout: 240_000 }

async function check(page: Page, name: string): Promise<void> {
  if (SHOTS && test.info().project.name === 'chromium') {
    mkdirSync(SHOT_DIR, { recursive: true })
    await page.clock.runFor(1500)
    await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
  }
  await looksRight(page, name)
}

/** The phone's share sheet, that keeps what it was given. */
async function shareSheet(page: Page): Promise<void> {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'share', {
      configurable: true,
      value: (data: ShareData) => {
        sessionStorage.setItem('shared', data.url!)
        return Promise.resolve()
      },
    })
  })
}
const sharedUrl = (page: Page) => page.evaluate(() => sessionStorage.getItem('shared'))

async function begin(page: Page): Promise<void> {
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await page.clock.install({ time: new Date('2027-01-11T10:00:00') })
  await shareSheet(page)
}

/** The page's own time goes on while the engine works in real time. */
async function until(page: Page, selector: string): Promise<void> {
  await expect(async () => {
    await page.clock.runFor(700)
    expect(await page.locator(selector).count()).toBeGreaterThan(0)
  }).toPass(SLOW)
}

const handOf = (page: Page) => page.locator('[data-test=hand] [data-card]').evaluateAll((cards) => cards.map((c) => c.getAttribute('data-card')))

test('a session deal is shared, opened from its link, and goes on after a reload', async ({ page }) => {
  test.setTimeout(300_000)
  await begin(page)
  await prepare(page, { seed: '35001' })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=hand] [data-card]').first().waitFor()
  const hand = await handOf(page)
  await play(page)
  await page.locator('[data-test=share-deal]').click()
  await expect.poll(() => sharedUrl(page)).toContain('#/deljena-igra?')
  const url = (await sharedUrl(page))!
  const session = await stored(page)

  await page.goto(url)
  await page.locator('[data-test=shared-rules]').waitFor()
  await check(page, 'deljena-igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]:not([disabled])').click()
  await page.locator('[data-test=hand] [data-card]').first().waitFor()
  expect(await handOf(page)).toEqual(hand)
  await expect(page.locator('[data-test=score]')).toHaveCount(0)
  // Into the card play, so the hand is no longer the first one.
  let left = hand
  for (let i = 0; i < 12 && left.length >= hand.length; i++) {
    await play(page, 1)
    await until(page, '[data-test=strip].turn, [data-test=result]')
    left = await handOf(page)
  }
  expect(left.length).toBeLessThan(hand.length)
  await page.reload()
  await until(page, '[data-test=strip].turn, [data-test=result]')
  expect(await handOf(page)).toEqual(left)
  await play(page)
  await check(page, 'deljena-igra-konec')
  expect(await stored(page), 'the session of the page is as it was').toEqual(session)

  await page.goto(BASE + '#/deljena-igra?k=ne')
  await expect(page.locator('[data-test=shared-bad]')).toBeVisible()
  await expect(page.locator('[data-test=start]')).toHaveCount(0)
})

test('"Igraj od tu" goes on from a decision and says then and now', async ({ page }) => {
  test.setTimeout(400_000)
  await begin(page)
  await prepare(page, { seed: '35001' })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=hand] [data-card]').first().waitFor()
  await play(page)
  // The review of the moves needs the model.
  const own = '[data-test=result] [data-test=trick-play][data-seat="0"] [data-test=why]'
  await until(page, own)
  await press(page, own)
  await until(page, '[data-test=play-from]')
  await check(page, 'igraj-od-tu')
  await press(page, '[data-test=play-from]')
  await expect(page).toHaveURL(/#\/kaj-ce$/)
  await play(page)
  await expect(page.locator('[data-test=what-if-line]')).toBeVisible()
  await check(page, 'kaj-ce-konec')
  await page.locator('[data-test=single-again]').click()
  await expect(page.locator('[data-test=result]')).toHaveCount(0)
  await play(page)
  await page.locator('[data-test=single-done]').click()
  await expect(page).not.toHaveURL(/kaj-ce/)
})

test('"Igra dneva": the day on Home, one deal, the agent on the same cards', async ({ page }) => {
  test.setTimeout(900_000)
  await begin(page)
  await prepare(page)
  await page.goto(BASE)
  await expect(page.locator('[data-test=daily]')).toContainText('11. 1. 2027')
  await check(page, 'domov')
  await page.locator('[data-test=daily]').click()
  await expect(page.locator('[data-test=day-row]')).toHaveCount(7)
  await page.locator('[data-test=daily-play]:not([disabled])').waitFor(SLOW)
  await check(page, 'igra-dneva')
  await page.locator('[data-test=daily-play]').click()
  await page.locator('[data-test=hand] [data-card]').first().waitFor(SLOW)
  // The agent thinks in real time: the page's clock runs beside it.
  await expect(async () => {
    await play(page)
  }).toPass({ timeout: 600_000 })
  await check(page, 'igra-dneva-konec')
  await page.locator('[data-test=single-done]').click()
  await expect(page.locator('[data-test=daily-own]')).toBeVisible()
  await expect(async () => {
    await page.clock.runFor(700)
    expect(await page.locator('[data-test=daily-agent]').innerText()).toMatch(/^[+−-]?\d+$/)
  }).toPass(SLOW)
  await expect(page.locator('[data-test=daily-play]')).toHaveCount(0)
  await check(page, 'igra-dneva-izid')
  await page.reload()
  await expect(page.locator('[data-test=daily-own]')).toBeVisible()
  await expect(page.locator('[data-test=daily-play]')).toHaveCount(0)
})

test('the code of the rules: looked at, then taken over', async ({ page }) => {
  await begin(page)
  await prepare(page)
  await page.goto(BASE + '#/pravila')
  const code = page.locator('[data-test=rules-code]')
  const own = await code.innerText()
  await page.locator('[data-test=preset-pagat]').click()
  const other = await code.innerText()
  expect(other).not.toBe(own)
  await page.locator('[data-test=share-rules]').click()
  await expect.poll(() => sharedUrl(page)).toContain(other)
  await page.locator('[data-test=preset-default]').click()
  await expect(code).toHaveText(own)

  await page.goto((await sharedUrl(page))!)
  await expect(page.locator('[data-test=rule-change]').first()).toBeVisible()
  await expect(code).toHaveText(own)
  await page.locator('[data-test=code]').scrollIntoViewIfNeeded()
  await check(page, 'koda-pravil')
  await page.locator('[data-test=code-apply]').click()
  await expect(code).toHaveText(other)
  await expect(page).toHaveURL(/#\/pravila$/)
})

test('the data: an import, then "Izbriši vse podatke"', async ({ page }) => {
  await begin(page)
  await prepare(page)
  await page.goto(BASE + '#/nastavitve')
  await page.locator('[data-test=import-file]').setInputFiles({ name: 'x.json', mimeType: 'application/json', buffer: Buffer.from('{"ne":1}') })
  await expect(page.locator('[data-test=import-status]')).not.toBeEmpty()
  await looksRight(page, 'nastavitve')
  // Marks this page: a reload takes the mark away.
  await page.evaluate(() => ((window as unknown as { old: boolean }).old = true))
  await page.evaluate(() => localStorage.setItem('tarok.daily', '{"2027-01-10":{"own":5,"agent":null}}'))
  await page.locator('[data-test=erase]').click()
  await expect(page.locator('[data-test=erase-no]')).toBeFocused()
  await check(page, 'izbris')
  // The page is read only once the new one is there.
  const anew = page.waitForEvent('load')
  await page.locator('[data-test=erase-yes]').click()
  await anew
  expect(await page.evaluate(() => 'old' in window)).toBe(false)
  expect(await page.evaluate(() => localStorage.getItem('tarok.daily'))).toBeNull()
  expect(await stored(page)).toBeUndefined()
})
