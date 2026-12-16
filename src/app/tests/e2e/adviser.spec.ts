// Browser test of spec 029 (criterion 16): one full deal of a real table,
// tapped in from the setup to the score: the comparison, a contradiction,
// "Razveljavi", a reload, and the review. With SHOTS=1 (Chromium only) it
// writes the screenshots at 390 x 800 into docs/design/app-029/.
import { mkdirSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { BASE, prepare } from './play'

type Entry = { kind: 'act'; seat: number; slot: number } | { kind: 'noMoreShown' } | { kind: 'talon' | 'shown' | 'open'; card: number }
const deal = JSON.parse(readFileSync(new URL('./adviser-deal.json', import.meta.url), 'utf8')) as {
  dealer: number
  hand: number[]
  entries: number[]
  steps: Entry[][]
}
const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-029/', import.meta.url)
const taken = new Set<string>()

async function shot(page: Page, name: string) {
  if (!SHOTS || test.info().project.name !== 'chromium' || taken.has(name)) return
  taken.add(name)
  mkdirSync(SHOT_DIR, { recursive: true })
  await page.waitForTimeout(200)
  await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
}

const overflow = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)
const last = (page: Page) => page.locator('[data-test=last-entry]').textContent()
const PLAY = 90
const DISCARD = 23
const isDiscard = (slot: number) => slot >= DISCARD && slot < DISCARD + 54

/** The selector of what is tapped for an entry. */
function target(e: Entry): string {
  if (e.kind === 'noMoreShown') return '[data-test=no-more-shown]'
  if (e.kind !== 'act') return `[data-test=card-grid] [data-card="${e.card}"]`
  if (e.slot >= PLAY && e.seat !== 0) return `[data-test=card-grid] [data-card="${e.slot - PLAY}"]`
  return ['answer', 'hand', 'talon'].map((p) => `[data-test=${p}] [data-slot="${e.slot}"]`).join(', ')
}

/** Taps one step in. True when the agent would have done something else. */
async function tapIn(page: Page, entries: Entry[]): Promise<boolean> {
  const count = () => page.evaluate(() => Number(document.querySelector<HTMLElement>('[data-test=adviser-table]')!.dataset.entries))
  const before = await count()
  // A second tap within a quarter of a second does not count for the next seat.
  if (entries[0].kind === 'act' && (entries[0].slot < PLAY || entries[0].seat === 0)) await page.waitForTimeout(260)
  for (const e of entries) await page.locator(target(e)).first().click()
  const first = entries[0]
  if (first.kind === 'act' && isDiscard(first.slot)) await page.locator('[data-test=discard-confirm]').click()
  const asked = page.locator('[data-test=contrast]')
  await expect.poll(async () => (await asked.count()) > 0 || (await count()) > before, { timeout: 20_000, intervals: [10, 20, 50] }).toBe(true)
  return (await asked.count()) > 0
}

test('spec 029: a deal of a real table, from the setup to the review', async ({ page }) => {
  test.setTimeout(240_000)
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await prepare(page)
  await page.goto(BASE)
  await page.locator('[data-test=tile-adviser]').click()
  await page.locator('[data-test=name-1]').fill('Ana')
  await page.locator(`[data-test=dealer-${deal.dealer}]`).click()
  expect(await overflow(page)).toBeLessThanOrEqual(0)
  await shot(page, 'a1-postavitev')
  await page.locator('[data-test=adviser-begin]').click()

  // Criterion 8: 54 cards, no sideways scroll, every target at least 40 px.
  const cells = page.locator('[data-test=card-grid] .cell')
  await expect(cells).toHaveCount(54)
  expect(await overflow(page)).toBeLessThanOrEqual(0)
  const small = await cells.evaluateAll((els) => els.map((e) => e.getBoundingClientRect()).filter((r) => r.height < 40 || r.width < 36 || r.right > innerWidth).length)
  expect(small).toBe(0)
  for (const c of deal.hand.slice(0, 7)) await page.locator(`[data-test=card-grid] [data-card="${c}"]`).click()
  await shot(page, 'a2-moje-karte')
  for (const c of deal.hand.slice(7)) await page.locator(`[data-test=card-grid] [data-card="${c}"]`).click()
  await page.locator('[data-test=hand-confirm]').click()
  await expect(page.locator('[data-test=hand-confirm]')).toHaveCount(0)
  // The advice needs the model; the entries do not.
  await expect(page.locator('[data-test=model-wait]')).toHaveCount(0, { timeout: 30_000 })

  let asked = 0
  let plays = 0
  let reloaded = false
  let contradicted = false
  for (const entries of deal.steps) {
    const first = entries[0]
    const isPlay = first.kind === 'act' && first.slot >= PLAY
    if (isPlay) plays++
    if (first.kind === 'act' && first.seat !== 0 && first.slot <= 12) await shot(page, 'a3-licitiranje')
    if (first.kind === 'talon' && (await page.locator('[data-test=talon-empty]').count()) === 2) await shot(page, 'a5-talon')
    if (first.kind === 'act' && first.seat !== 0 && first.slot === 88) await shot(page, 'a6-napovedi')
    if (isPlay && first.seat !== 0 && plays > 10) {
      await shot(page, 'a7-drugi-igra')
      if (!contradicted) {
        contradicted = true
        // Criterion 9: a card that was played is dimmed and says why.
        const played = deal.steps.flat().find((e) => e.kind === 'act' && e.slot >= PLAY) as { slot: number }
        await page.locator(`[data-test=card-grid] [data-card="${played.slot - PLAY}"]`).click()
        await expect(page.locator('[data-test=refusal-entry]').first()).toContainText('1. štih')
        expect(await overflow(page)).toBeLessThanOrEqual(0)
        await shot(page, 'nasprotje')
      }
    }
    if (await tapIn(page, entries)) {
      asked++
      await expect(page.locator('[data-test=contrast-text]')).toHaveText(/^Agent bi .+\./)
      expect(await overflow(page)).toBeLessThanOrEqual(0)
      await shot(page, first.kind === 'act' && first.slot <= 12 ? 'a3-primerjava' : isPlay ? 'a7-primerjava' : 'a5-primerjava')
      if (isPlay && !reloaded) {
        // Criterion 11: a reload comes back to the same question.
        reloaded = true
        const text = await page.locator('[data-test=contrast-text]').textContent()
        const before = await last(page)
        await page.reload()
        await expect(page.locator('[data-test=contrast-text]')).toHaveText(text!, { timeout: 30_000 })
        expect(await last(page)).toBe(before)
        await expect(page.locator('[data-test=seat-1]')).toContainText('Ana')
        await page.locator('[data-test=contrast-why]').click()
        await expect(page.locator('[data-test=explain] [data-test=layer1]')).toBeVisible()
        await shot(page, 'a7-zakaj')
        await page.locator('[data-test=explain-close]').click()
      }
      await page.locator('[data-test=real-own]').click()
      await expect(page.locator('[data-test=contrast]')).toHaveCount(0)
      // "Razveljavi" and the same again (criterion 5).
      if (asked === 1) {
        const now = await last(page)
        await page.locator('[data-test=undo]').click()
        await expect(page.locator('[data-test=last-entry]')).not.toHaveText(now!)
        if (await tapIn(page, entries)) await page.locator('[data-test=real-own]').click()
        await expect(page.locator('[data-test=last-entry]')).toHaveText(now!)
      }
    }
  }
  expect(plays).toBe(48)
  expect(asked).toBeGreaterThan(2)
  expect(reloaded).toBe(true)
  expect(contradicted).toBe(true)

  // A-8: the score is the engine's on the true deal (criterion 13).
  const signed = (n: number) => (n > 0 ? `+${n}` : n < 0 ? `−${-n}` : '0')
  for (const [s, e] of deal.entries.entries()) await expect(page.locator(`[data-test=lines-${s}]`)).toContainText(`Vpis${signed(e)}`)
  await expect(page.locator('[data-test=grades-mistakes]')).toBeVisible({ timeout: 30_000 })
  expect(await overflow(page)).toBeLessThanOrEqual(0)
  await shot(page, 'a8-konec')
  await page.locator('[data-test=sec-tricks]').evaluate((el: HTMLDetailsElement) => (el.open = true))
  await expect(page.locator('[data-test=trick-play]')).toHaveCount(48)

  await page.locator('[data-test=next-deal]').click()
  await expect(page.locator('[data-test=hand-count]')).toHaveText('0 / 12')
  await page.locator('[data-test=menu]').click()
  await page.locator('[data-test=menu-end]').click()
  await page.locator('[data-test=confirm-yes]').click()
  await expect(page.locator('[data-test=go-home]')).toBeVisible()
  await shot(page, 'konec-seje')
  await page.locator('[data-test=go-home]').click()

  // The deal is in "Pregledi".
  await page.evaluate(() => (location.hash = '#/pregledi'))
  await expect(page.locator('[data-test=review-row]')).toContainText('Svetovalec 1')
})

test('spec 029, criterion 8: the grid fits at 360 px', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 })
  await prepare(page)
  await page.goto(BASE)
  await page.locator('[data-test=tile-adviser]').click()
  await page.locator(`[data-test=dealer-${deal.dealer}]`).click()
  expect(await overflow(page)).toBeLessThanOrEqual(0)
  await page.locator('[data-test=adviser-begin]').click()
  const cells = page.locator('[data-test=card-grid] .cell')
  await expect(cells).toHaveCount(54)
  expect(await overflow(page)).toBeLessThanOrEqual(0)
  const boxes = await cells.evaluateAll((els) => els.map((e) => e.getBoundingClientRect()).map((r) => [r.width, r.height, r.right]))
  expect(Math.min(...boxes.map((b) => b[0]))).toBeGreaterThanOrEqual(36)
  expect(Math.min(...boxes.map((b) => b[1]))).toBeGreaterThanOrEqual(40)
  expect(Math.max(...boxes.map((b) => b[2]))).toBeLessThanOrEqual(360)
})
