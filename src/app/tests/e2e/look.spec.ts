// Browser tests of spec 035 (template C3-B), criterion 8: button heights,
// one primary button per screen, and the focus ring. Home, Settings, the
// Play setup, the table at the user's turn and the result sheet.
// With SHOTS=1 (Chromium only) it also writes the screenshots of criterion 15
// at 390 x 800 into docs/design/app-035/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { BASE, play, prepare, step } from './play'

const GOLD_DARK = 'rgb(183, 130, 26)'
const GOLD = 'rgb(227, 169, 43)'

/** Heights of the visible controls, and the count of visible primary buttons. */
async function controls(page: Page) {
  return page.evaluate(() => {
    const visible = (el: Element) => {
      const r = el.getBoundingClientRect()
      const s = getComputedStyle(el)
      return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'
    }
    const all = [...document.querySelectorAll('button, a[href], [role=button], select, input:not([type=hidden])')].filter(visible)
    return {
      // Cards in the hand are pictures of cards, sized by the table.
      short: all
        .filter((el) => !el.matches('[data-slot]') && el.getBoundingClientRect().height < 43.5)
        .map((el) => `${el.tagName} ${el.getAttribute('data-test') ?? el.className} ${el.getBoundingClientRect().height.toFixed(1)}`),
      lowBtn: all
        .filter((el) => el.matches('.btn') && el.getBoundingClientRect().height < 47.5)
        .map((el) => `${el.getAttribute('data-test') ?? el.className} ${el.getBoundingClientRect().height.toFixed(1)}`),
      primaries: all.filter((el) => el.matches('.btn-primary')).length,
    }
  })
}

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-035/', import.meta.url)

async function checkScreen(page: Page, name: string, clock = false) {
  if (SHOTS && test.info().project.name === 'chromium') {
    mkdirSync(SHOT_DIR, { recursive: true })
    // Let the entrance animations finish first.
    if (clock) await page.clock.runFor(1500)
    else await page.waitForTimeout(1500)
    await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
  }
  const c = await controls(page)
  expect(c.short, `${name}: controls under 44 px`).toEqual([])
  expect(c.lowBtn, `${name}: buttons under 48 px`).toEqual([])
  expect(c.primaries, `${name}: primary buttons`).toBeLessThanOrEqual(1)
}

async function focusRing(page: Page) {
  await page.keyboard.press('Tab')
  return page.evaluate(() => {
    const el = document.activeElement as HTMLElement
    const s = getComputedStyle(el)
    return { width: s.outlineWidth, colour: s.outlineColor, style: s.outlineStyle }
  })
}

test.describe('spec 035, criterion 8', () => {
  test.beforeEach(async ({ page }) => {
    if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  })

  test('Home and Settings', async ({ page }) => {
    await prepare(page)
    await page.goto(BASE)
    await page.locator('[data-test=page]').waitFor()
    await checkScreen(page, 'home')
    const ring = await focusRing(page)
    expect(ring.style).toBe('solid')
    expect(ring.width).toBe('3px')
    expect([GOLD_DARK, GOLD]).toContain(ring.colour)

    await page.goto(BASE + '#/nastavitve')
    await page.locator('[data-test=settings]').waitFor()
    await checkScreen(page, 'settings')
  })

  test('Play: the setup, the table and the result', async ({ page }) => {
    await page.clock.install()
    await prepare(page, { seed: '35001' })
    await page.goto(BASE + '#/igra')
    await page.locator('[data-test=start]').waitFor()
    await checkScreen(page, 'setup', true)
    await page.evaluate(() => document.querySelector<HTMLElement>('[data-test=level-rules]')!.click())
    await page.evaluate(() => document.querySelector<HTMLElement>('[data-test=start]')!.click())
    await page.clock.runFor(50)
    await page.locator('[data-test=table]').waitFor()
    await page.locator('[data-test=hand] .hand-card').first().waitFor()
    // Criterion 15: the user's turn in play, with a card already on the trick.
    let found = false
    for (let i = 0; i < 4000 && !found; i++) {
      found = await page.evaluate(
        () =>
          !!document.querySelector('[data-test=hand] .hand-card.legal') &&
          !!document.querySelector('[data-test=trick] [data-test^=trick-]'),
      )
      if (found) break
      const r = await step(page)
      if (r === 'over') break
      await page.clock.runFor(r === 'acted' ? 50 : 700)
      // The engine worker runs on real time: on a slow machine the fake clock
      // must not use up the loop before the worker answers.
      if (r === 'waited') await page.waitForTimeout(20)
    }
    expect(found, 'the user to play with a card on the trick').toBe(true)
    await checkScreen(page, 'table', true)
    // On the navy table the focus ring is light gold, on a hand card a light ring further out.
    await page.locator('[data-test=hand] .hand-card.legal').first().focus()
    await page.keyboard.press('Tab')
    await page.keyboard.press('Shift+Tab')
    const hand = await page.evaluate(() => {
      const el = document.activeElement as HTMLElement
      return { card: el.matches('.hand-card'), visible: el.matches(':focus-visible'), colour: getComputedStyle(el).outlineColor }
    })
    expect(hand).toEqual({ card: true, visible: true, colour: 'rgb(244, 246, 250)' })
    await play(page)
    await page.locator('[data-test=result]').waitFor()
    await checkScreen(page, 'result', true)
  })
})
