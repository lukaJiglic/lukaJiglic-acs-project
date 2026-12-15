// Browser tests of spec 025 (criteria 13, 16 to 20, 22, 23, 27): "Namig" on a
// seeded deal, the panel's place on the phone and on a wide window, "s
// pomočjo" over a reload, and "Zakaj?" in the review. With SHOTS=1 (Chromium
// only) it writes the screenshots at 390 x 800 into docs/design/app-025/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { BASE, play, prepare, step } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-025/', import.meta.url)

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

async function start(page: Page, seed: string) {
  await page.clock.install()
  await prepare(page, { seed })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=table]').waitFor()
}

/** Plays on until the user is to act in `phase` (its selector) with a hint on offer. */
async function reach(page: Page, selector: string, prefer: string[] = QUIET) {
  for (let i = 0; i < 600; i++) {
    if (await page.evaluate((s) => !!document.querySelector(s) && !!document.querySelector('[data-test=strip].turn'), selector)) return
    expect(await step(page, prefer)).not.toBe('over')
    await page.clock.runFor(700)
  }
  throw new Error(`never at ${selector}`)
}

const boxes = (page: Page) =>
  page.evaluate(() => {
    const box = (s: string) => {
      const r = document.querySelector(s)!.getBoundingClientRect()
      return { left: r.left, right: r.right, top: r.top, bottom: r.bottom }
    }
    return { panel: box('[data-test=explain]'), hand: box('[data-test=hand]'), bar: box('[data-test=action-bar]'), table: box('[data-test=table]') }
  })

/** The user stays quiet: no announcements and no kontras, so the points stay ordinary. */
const QUIET = ['[data-test=announcements] button[data-slot="88"]']
const PLAY = '[data-test=hand] button.legal'

test.describe('spec 025: the explanation panel', () => {
  test.beforeEach(async ({ page }) => {
    if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  })

  test('"Namig" in a trick: layer 1, the mark, layer 2, and acting closes it', async ({ page }) => {
    await start(page, '2525')
    await reach(page, PLAY)
    // A few tricks in, so that the facts say something.
    await play(page, 4, QUIET)
    await reach(page, PLAY)
    await until(page, '[data-test=hint]')
    await expect(page.locator('[data-test=explain]')).toHaveCount(0)
    await page.locator('[data-test=hint]').click()
    await until(page, '[data-test=layer1]')
    await expect(page.locator('[data-test=layer1] [data-id=T9]')).toHaveText(/^Pričakovani izid: .+ \(običajna napaka ±\d+\)\.$/)
    await expect(page.locator('[data-test=layer1] [data-id=T1], [data-test=layer1] [data-id=T2]')).toHaveCount(1)
    await expect(page.locator('[data-test=hand] [data-test=agent-tag]')).toHaveText('agent')
    await expect(page.locator('[data-test=hand] button.agent')).toHaveCount(1)
    // Criterion 13: neither the hand nor the action bar is covered.
    const b = await boxes(page)
    expect(b.panel.bottom).toBeLessThanOrEqual(b.hand.top)
    expect(b.panel.bottom).toBeLessThanOrEqual(b.bar.top)
    await shot(page, 'namig-1')

    // White ground and navy text: the table's own classes do not reach the panel.
    const look = await page.locator('[data-test=explain]').evaluate((el) => {
      const s = getComputedStyle(el)
      return [s.backgroundColor, s.color]
    })
    expect(look).toEqual(['rgb(255, 255, 255)', 'rgb(27, 42, 65)'])

    const legal = await page.locator('[data-test=hand] button.legal').count()
    await page.locator('[data-test=explain-more]').click()
    await expect(page.locator('[data-test=layer2]')).toBeVisible()
    expect(await page.locator('[data-test=action-row], [data-test=rare-row]').count()).toBe(legal)
    await shot(page, 'namig-2')
    await page.locator('[data-test=layer2-close]').click()

    await page.evaluate(() => document.querySelector<HTMLElement>('[data-test=hand] button.agent')!.click())
    await page.clock.runFor(50)
    await expect(page.locator('[data-test=explain]')).toHaveCount(0)
    await expect(page.locator('[data-test=agent-tag]')).toHaveCount(0)
  })

  test('"Namig" in the bidding marks a button', async ({ page }) => {
    await start(page, '2525')
    await reach(page, '[data-test=ladder]')
    await until(page, '[data-test=hint]')
    await page.locator('[data-test=hint]').click()
    await until(page, '[data-test=layer1]')
    await expect(page.locator('[data-test=ladder] .btn.agent [data-test=agent-tag]')).toHaveText('agent')
    const b = await boxes(page)
    expect(b.panel.bottom).toBeLessThanOrEqual(b.hand.top)
    await shot(page, 'namig-licitacija')
  })

  test('from 900 px on the panel stands beside the table', async ({ page }) => {
    await page.setViewportSize({ width: 1000, height: 800 })
    await start(page, '2525')
    await reach(page, PLAY)
    await until(page, '[data-test=hint]')
    await page.locator('[data-test=hint]').click()
    await until(page, '[data-test=layer1]')
    const b = await boxes(page)
    expect(b.panel.left).toBeGreaterThanOrEqual(b.table.right)
    expect(b.table.left).toBeGreaterThanOrEqual(0)
    expect(b.panel.right).toBeLessThanOrEqual(1000)
    await page.locator('[data-test=explain-more]').click()
    await expect(page.locator('[data-test=layer2]')).toBeVisible()
    await shot(page, 'namig-siroko')
  })

  test('"s pomočjo" survives a reload; "Zakaj?" explains another seat\'s card, offline too', async ({ page, context }) => {
    await start(page, '2525')
    await reach(page, '[data-test=ladder]')
    await until(page, '[data-test=hint]')
    await page.locator('[data-test=hint]').click()
    await until(page, '[data-test=layer1]')
    await page.waitForTimeout(300)
    await page.reload()
    await page.evaluate(() => (location.hash = '#/'))
    await until(page, '[data-test=resume]')
    await page.locator('[data-test=resume]').click()
    await page.locator('[data-test=table]').waitFor()
    await play(page, Infinity, QUIET)
    await until(page, '[data-test=review]')
    await expect(page.locator('[data-test=helped]')).toHaveText('s pomočjo · namigov: 1')
    await expect(page.locator('[data-test=row-helped]')).toHaveText('s pomočjo · namigov: 1')
    await shot(page, 's-pomocjo')

    await context.setOffline(true)
    await page.locator('[data-test=sec-tricks] summary').click()
    await page.locator('[data-test=trick-play][data-seat="2"] [data-test=why]').nth(2).click()
    await until(page, '[data-test=explain].as-review [data-test=layer2]')
    await expect(page.locator('[data-test=explain] h2')).toHaveText('Razlaga: Zgornji (pravila)')
    await expect(page.locator('[data-test=explain] [data-id=R1]')).toHaveText(/^Odigrano: .+\.$/)
    await shot(page, 'zakaj')
    await page.locator('[data-test=explain-close]').click()
    await expect(page.locator('[data-test=explain]')).toHaveCount(0)
    // The rows with "Zakaj?" fit the phone.
    expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0)
    await shot(page, 'pregled')
  })
})
