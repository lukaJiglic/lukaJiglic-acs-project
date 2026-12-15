// Spec 037, criterion 19: odprti berač and barvni valat in the browser,
// each in a seeded session under the pagat.com preset, to the end of the
// deal. The seeds are found in the test runner with the same engine: the
// user takes the wanted slots, else the lowest enabled one. Screenshots at
// 360 x 800 go to test-results/extra (the Results of the spec).
import { expect, test, type Page } from '@playwright/test'
import { BASE, enabledSlots, engine, prepare, press } from './play'

const ODPRTI = 9
const BARVNI = 10
const PASS = 0
const SOLO_TRI = 5
const RAISE = 89

interface View {
  contract: number | null
  declarer: number | null
  hand: number[]
  shownHand: number[] | null
  tricks: { leader: number; cards: number[]; winner: number }[]
}
interface Found {
  seed: string
  /** The engine's view at each of the user's decisions, then at the end. */
  views: View[]
  record: string
  entries: number[]
}

const choose = (legal: number[], want: number[]) => want.find((s) => legal.includes(s)) ?? Math.min(...legal)

/** The first seed whose deal 1 fits, with what the engine says about it. */
async function find(level: string, want: number[], fits: (v: View) => boolean): Promise<Found> {
  const mod = await engine()
  for (let seed = 1; seed < 20_000; seed++) {
    const s = new mod.Session(BigInt(seed), level, 'pagat')
    const views: View[] = []
    while (!s.isOver()) {
      if (s.toAct() === 0) {
        views.push(JSON.parse(s.view()))
        s.apply(choose(Array.from(s.legal()), want))
      } else s.botStep()
    }
    const end = JSON.parse(s.view()) as View
    const result = JSON.parse(s.result()!) as { record: string; entries: number[] }
    s.free()
    if (fits(end)) return { seed: String(seed), views: [...views, end], record: result.record, entries: result.entries }
  }
  throw new Error('no such deal')
}

async function tap(page: Page, selector: string) {
  await page.locator(selector).waitFor()
  await press(page, selector)
  await page.clock.runFor(50)
}

async function startUnderPagat(page: Page, seed: string, level: string) {
  await prepare(page, { seed })
  await page.clock.install()
  await page.goto(BASE + '#/pravila')
  await tap(page, '[data-test=preset-pagat]')
  await expect(page.locator('[data-test=opt-S6-a]')).toHaveAttribute('aria-pressed', 'true')
  await page.goto(BASE + '#/igra')
  await tap(page, `[data-test=level-${level}]`)
  await tap(page, '[data-test=start]')
  await page.locator('[data-test=table]').waitFor()
}

/** Runs the clock to the user's next decision; false when the deal is over. */
async function userTurn(page: Page): Promise<boolean> {
  for (let i = 0; i < 400; i++) {
    if (await page.locator('[data-test=result]').count()) return false
    if ((await enabledSlots(page)).slots.length) return true
    await page.clock.runFor(700)
  }
  throw new Error('no turn for the user')
}

/** The user's action by the same rule as in `find`. */
async function act(page: Page, want: number[]) {
  let { slots, discard, confirm } = await enabledSlots(page)
  while (discard && !confirm) {
    await press(page, `[data-test=hand] button[data-slot="${Math.min(...slots)}"]`)
    await page.clock.runFor(50)
    ;({ slots, discard, confirm } = await enabledSlots(page))
  }
  if (discard) await press(page, '[data-test=discard-confirm]')
  else await press(page, `[data-test=table] button[data-slot="${choose(slots, want)}"]:not([disabled])`)
  await page.clock.runFor(50)
}

const entriesShown = async (page: Page) =>
  (await page.locator('[data-test=entry]').allTextContents()).map((x) => Number(x.replace('−', '-').replace('+', '').match(/-?\d+/)![0]))

test('odprti berač by a bot: the hand lies open from trick 2 to the end', async ({ page }, info) => {
  const want = [PASS]
  const deal = await find('random', want, (v) => v.contract === ODPRTI && v.declarer !== 0 && v.tricks.length >= 5)
  await startUnderPagat(page, deal.seed, 'random')
  let open = 0
  let shot = false
  for (let k = 0; await userTurn(page); k++) {
    const v = deal.views[k]
    const row = page.locator('[data-test=open-hand]')
    // No row before trick 1, and none once the declarer has played its last card.
    if (!v.shownHand?.length) await expect(row).toHaveCount(0)
    else {
      await expect(row).toHaveCount(1)
      await expect(row).toHaveAttribute('data-seat', String(v.declarer))
      const cards = await row.locator('[data-card]').evaluateAll((els) => els.map((e) => Number(e.getAttribute('data-card'))))
      expect(cards.sort((a, b) => a - b)).toEqual([...v.shownHand].sort((a, b) => a - b))
      expect(v.tricks.length).toBeGreaterThan(0)
      open++
      if (!shot && info.project.name === 'chromium') {
        await page.screenshot({ path: 'test-results/extra/odprti-berac.png' })
        shot = true
      }
    }
    const wide = await page.evaluate(() => [document.scrollingElement!.scrollWidth, document.scrollingElement!.clientWidth])
    expect(wide[0]).toBeLessThanOrEqual(wide[1])
    await act(page, want)
  }
  expect(open).toBeGreaterThanOrEqual(3)
  await expect(page.locator('[data-test=result-contract]')).toHaveText('Odprti berač')
  expect(await entriesShown(page)).toEqual(deal.entries)
  if (info.project.name === 'chromium') await page.screenshot({ path: 'test-results/extra/odprti-berac-rezultat.png' })
})

test('odprti berač by the user: bid on the ladder, the mark after trick 1', async ({ page }, info) => {
  const want = [1 + ODPRTI]
  const deal = await find('rules', want, (v) => v.contract === ODPRTI && v.declarer === 0 && v.tricks.length >= 4)
  await startUnderPagat(page, deal.seed, 'rules')
  await userTurn(page)
  if (info.project.name === 'chromium') await page.screenshot({ path: 'test-results/extra/licitacija.png' })
  for (let k = 0; await userTurn(page); k++) {
    await expect(page.locator('[data-test=user-open]')).toHaveCount(deal.views[k].tricks.length > 0 ? 1 : 0)
    await act(page, want)
  }
  await expect(page.locator('[data-test=result-contract]')).toHaveText('Odprti berač')
  expect(await entriesShown(page)).toEqual(deal.entries)
})

test('barvni valat raised by the user: the chip changes and the suit beats the tarok', async ({ page }, info) => {
  const want = [RAISE, SOLO_TRI]
  const colour = (tr: View['tricks'][number]) => tr.cards[0] > 21 && tr.cards.some((c) => c <= 21)
  const deal = await find('rules', want, (v) => v.contract === BARVNI && v.declarer === 0 && v.tricks.some(colour))
  await startUnderPagat(page, deal.seed, 'rules')
  let raised = false
  for (let k = 0; await userTurn(page); k++) {
    const raise = page.locator(`[data-test=announcements] button[data-slot="${RAISE}"]`)
    if (await raise.count()) {
      await expect(page.locator('[data-test=contract-chip]')).toHaveText('Solo tri')
      await expect(raise).toHaveText('Barvni valat')
      await expect(page.locator('[data-test=announcements]')).toContainText('Brez napovedi')
      if (info.project.name === 'chromium') await page.screenshot({ path: 'test-results/extra/barvni-valat-zvisanje.png' })
      raised = true
    } else if (raised) {
      await expect(page.locator('[data-test=contract-chip]')).toHaveText('Barvni valat')
    }
    await act(page, want)
  }
  expect(raised).toBe(true)
  await expect(page.locator('[data-test=result-contract]')).toHaveText('Barvni valat')
  expect(await entriesShown(page)).toEqual(deal.entries)
  for (let i = 0; i < 100 && (await page.locator('[data-test=review]').count()) === 0; i++) await page.clock.runFor(50)
  // The trick where a tarok fell on a led suit goes to the highest led card.
  const end = deal.views[deal.views.length - 1]
  const n = end.tricks.findIndex(colour)
  const trick = end.tricks[n]
  const suit = (c: number) => Math.floor((c - 22) / 8)
  const best = Math.max(...trick.cards.filter((c) => c > 21 && suit(c) === suit(trick.cards[0])))
  expect(trick.cards[(trick.winner - trick.leader + 4) % 4]).toBe(best)
  await page.evaluate(() => document.querySelectorAll('details').forEach((d) => (d.open = true)))
  await page.clock.runFor(50)
  const row = page.locator('[data-test=trick-row]').nth(n)
  await expect(row).toHaveAttribute('data-winner', String(trick.winner))
  if (info.project.name === 'chromium') {
    await row.scrollIntoViewIfNeeded()
    await page.screenshot({ path: 'test-results/extra/barvni-valat-stihi.png' })
  }
})
