// Browser tests of spec 035 (template C3-B), criterion 8: button heights,
// one primary button per screen, and the focus ring. Home, Settings, the
// Play setup, the table at the user's turn and the result sheet.
// With SHOTS=1 (Chromium only) it also writes the screenshots of criterion 15
// at 390 x 800 into docs/design/app-035/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { controls } from './look'
import { BASE, play, prepare, step } from './play'

const GOLD_DARK = 'rgb(183, 130, 26)'
const GOLD = 'rgb(227, 169, 43)'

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

// A tap on "Začni" while the agent loads: when it came, its steps pushed the
// button away between the press and the release, and the tap was lost or fell
// on a step (found in CI, 2026-12-29).

/** Holds the agent's weights back. The function returned lets them go and waits until they are there. */
async function holdModel(page: Page): Promise<() => Promise<void>> {
  let release = () => {}
  let asked = 0
  const gate = new Promise<void>((r) => (release = r))
  await page.route('**/model-*.safetensors', async (route) => {
    asked++
    await gate
    await route.continue()
  })
  return async () => {
    await expect.poll(() => asked).toBe(1)
    release()
    // The service worker comes after the load, also after a failed one: the setup says which.
    await expect.poll(() => page.evaluate(async () => (await navigator.serviceWorker.getRegistrations()).length), { timeout: 60_000 }).toBe(1)
    await page.waitForTimeout(700)
  }
}

/** Where every control of the page stands. */
const places = (page: Page) =>
  page.evaluate(async () => {
    await document.fonts.ready
    return [...document.querySelectorAll('main button, main a, [data-test=hand] button')].map((b, k) => ({ name: `${k} ${b.getAttribute('data-test') ?? b.getAttribute('data-card')}`, top: b.getBoundingClientRect().top }))
  })

for (const [name, hash, there] of [
  ['the setup of Play', '#/igra', 'setup'],
  ['the setup of coached play', '#/vodena-igra', 'setup'],
  ['a deal from a link', '#/deljena-igra?karte=4711&deli=2&radelci=0-0-0-0&pravila=1baaaaaabaaaaabt', 'level-net'],
  ['"Učenje"', '#/ucenje', 'learn-coached'],
  ['Home', '#/', 'page'],
  ['"Igra dneva"', '#/igra-dneva', 'page'],
  ['"Stopnje"', '#/stopnje', 'page'],
  ['"Svetovalec"', '#/svetovalec', 'adviser-begin'],
  ['Settings', '#/nastavitve', 'settings'],
]) {
  for (const end of [false, true]) {
    test(`${name}${end ? ', scrolled to its end' : ''}: nothing moves when the agent has loaded`, async ({ page }) => {
      test.slow()
      await page.emulateMedia({ reducedMotion: 'reduce' })
      const release = await holdModel(page)
      await prepare(page)
      await page.goto(BASE + hash)
      await page.locator(`[data-test=${there}]`).waitFor()
      if (end) await page.evaluate(() => scrollTo(0, document.documentElement.scrollHeight))
      await page.waitForTimeout(500)
      const before = await places(page)
      expect(before.length).toBeGreaterThan(0)
      await release()
      const after = await places(page)
      expect(after.map((b) => b.name)).toEqual(before.map((b) => b.name))
      expect(after.filter((b, k) => Math.abs(b.top - before[k].top) > 1)).toEqual([])
      // The agent is there, or the page would have had no reason to move.
      if (await page.locator('[data-test=step-0]').count()) await expect(page.locator('[data-test=step-0]')).toBeEnabled()
      else {
        await page.goto(BASE + '#/igra')
        await expect(page.locator('[data-test=step-0]')).toBeEnabled()
      }
    })
  }
}

test('the table: the hand does not move when the agent has loaded', async ({ page }) => {
  test.slow()
  await page.emulateMedia({ reducedMotion: 'reduce' })
  const release = await holdModel(page)
  await prepare(page, { seed: '35001' })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  // The user's turn: the hint waits for the agent.
  await page.locator('[data-test=hint-wait]').waitFor()
  await page.waitForTimeout(500)
  const before = await places(page)
  expect(before.length).toBeGreaterThan(11)
  await release()
  await expect(page.locator('[data-test=hint]')).toBeVisible()
  const after = await places(page)
  expect(after.filter((b) => !b.name.endsWith(' hint')).map((b) => b.top.toFixed(0))).toEqual(before.map((b) => b.top.toFixed(0)))
})
