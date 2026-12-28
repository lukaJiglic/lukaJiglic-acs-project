// Browser tests of spec 053: every screen in English at 360 x 800, no
// Slovenian word left but the terms (criterion 3), nothing cut off
// (criterion 5), and the switch at the table (criterion 4). With SHOTS=1
// (Chromium only) it writes the screenshots at 390 x 800 into
// docs/design/app-053/.
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, test, type Page } from '@playwright/test'
import { slovenianIn } from '../unit/slovenian'
import { looksRight } from './look'
import { answer, BASE, play, prepare, press, SLOW, step, until } from './play'

const SHOTS = process.env.SHOTS === '1'
const SHOT_DIR = new URL('../../../../docs/design/app-053/', import.meta.url)
/** These say themselves in Slovenian: the switch to it, and the terms of "Slovar". */
const OWN = '[lang=sl]'

/** Everything a page says: its text and the names a screen reader reads. */
async function said(page: Page): Promise<string[]> {
  return page.evaluate((own) => {
    const mine = (el: Element) => !el.closest(own) || el.closest(own) === document.documentElement
    const out: string[] = [document.title]
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
    for (let n = walk.nextNode(); n; n = walk.nextNode()) {
      const el = n.parentElement!
      if (!['SCRIPT', 'STYLE'].includes(el.tagName) && mine(el)) out.push(n.textContent!)
    }
    for (const el of document.querySelectorAll('[aria-label], [title], [alt], [placeholder]')) {
      if (mine(el)) for (const a of ['aria-label', 'title', 'alt', 'placeholder']) out.push(el.getAttribute(a) ?? '')
    }
    return out
  }, OWN)
}

/** Texts that are wider than their box while the box hides the rest, or wider than their button. */
async function cutOff(page: Page): Promise<string[]> {
  return page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>('body *')]
      .filter((el) => {
        const s = getComputedStyle(el)
        const text = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent!.trim())
        const kept = el.closest('button') || ['hidden', 'clip'].includes(s.overflowX)
        return text && s.visibility !== 'hidden' && el.clientWidth > 1 && kept && el.scrollWidth > el.clientWidth + 1
      })
      .map((el) => `${el.getAttribute('data-test') ?? el.className}: ${el.textContent!.trim().slice(0, 40)}`),
  )
}

async function check(page: Page, name: string, shot = true): Promise<void> {
  if (shot && SHOTS && test.info().project.name === 'chromium') {
    mkdirSync(SHOT_DIR, { recursive: true })
    await page.clock.runFor(1500)
    await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, SHOT_DIR)) })
  }
  expect(await page.evaluate(() => document.documentElement.lang), name).toBe('en')
  expect.soft((await said(page)).flatMap(slovenianIn), `${name}: Slovenian words`).toEqual([])
  expect.soft(await cutOff(page), `${name}: cut off`).toEqual([])
  await looksRight(page, name)
}

async function begin(page: Page, opts: Parameters<typeof prepare>[1] = {}): Promise<void> {
  if (SHOTS) await page.setViewportSize({ width: 390, height: 800 })
  await page.clock.install({ time: new Date('2027-01-11T10:00:00') })
  await prepare(page, opts)
  await page.goto(BASE + '?jezik=en')
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
}

const PAGES = [
  'ucenje', 'vodena-igra', 'pregledi', 'igra', 'svetovalec', 'nastavitve', 'pravila', 'stopnje', 'deljena-igra', 'igra-dneva',
  'kaj-ce', 'uganke', 'vadba-licitiranja', 'napredek', 'racunalo', 'slovar', 'lekcija/klop', 'lekcija/stetje-tarokov', 'lekcija/ni-je',
]

test('every page speaks English, and the link sets it for good', async ({ page }) => {
  test.setTimeout(900_000)
  await begin(page)
  await check(page, 'domov')
  expect(page.url()).not.toContain('jezik')
  await page.reload()
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  for (const p of PAGES) {
    await page.goto(BASE + `#/${p}`)
    await page.clock.runFor(1000)
    // The model loads in real time; the pages that wait for it change then.
    if (['vadba-licitiranja', 'lekcija/klop', 'lekcija/stetje-tarokov'].includes(p)) await until(page, '[data-test=lesson-question]')
    await check(page, p.replace('/', '-'))
  }
  await page.goto(BASE + '#/pravila')
  for (const preset of ['pagat', 'majority', 'taroknet']) {
    await page.locator(`[data-test=preset-${preset}]`).click()
    await check(page, `pravila-${preset}`)
  }
  await page.goto(BASE + '#/racunalo')
  await page.locator('[data-test=calc-contract-1]').click()
  await page.locator('[data-test=calc-declarer-0]').click()
  await page.locator('[data-test=calc-partner-2]').click()
  await page.locator('[data-test=calc-own]').fill('50')
  await expect(page.locator('[data-test=calc-after]')).toBeVisible()
  await check(page, 'racunalo-izid')
})

test('a deal in English: the table, the hints, the result, the review; the switch works at the table', async ({ page }) => {
  test.setTimeout(900_000)
  await begin(page, { seed: '35001' })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=hand] [data-card]').first().waitFor()
  await until(page, '[data-test=hint]:not([disabled])')
  // A look at every turn of the user, with the agent's word at the first ones.
  for (let turn = 0, i = 0; i < 4000; i++) {
    const r = await step(page, [], '[data-test=table]')
    if (r === 'over') break
    if (r === 'there') {
      turn++
      if (turn <= 3) {
        await until(page, '[data-test=hint]:not([disabled])')
        await press(page, '[data-test=hint]')
        await until(page, '[data-test=layer1]')
        await check(page, `namig-${turn}`)
        await press(page, '[data-test=explain-more]')
        await until(page, '[data-test=layer2]')
        await check(page, `namig-${turn}-vec`)
        await press(page, '[data-test=explain-close]')
      }
      await check(page, `poteza-${turn}`, turn === 12)
      await step(page)
    }
    await page.clock.runFor(700)
  }
  await until(page, '[data-test=result]')
  await until(page, '[data-test=result] [data-test=why]')
  await check(page, 'rezultat')
  await press(page, '[data-test=result] [data-test=trick-play][data-seat="0"] [data-test=why]')
  await until(page, '[data-test=layer1]')
  await check(page, 'zakaj')
  await press(page, '[data-test=explain-close]')

  // What the deal left behind: the review, the puzzles and the numbers.
  for (const [hash, there] of [['pregledi', 'review-row'], ['uganke', 'lesson-question'], ['napredek', 'progress-table']]) {
    await page.goto(BASE + `#/${hash}`)
    await until(page, `[data-test=${there}]`)
    await check(page, `${hash}-z-igro`)
  }
  await page.goto(BASE + '#/uganke')
  await until(page, '[data-test=lesson-question]')
  await answer(page)
  await check(page, 'uganka-odgovor')
  await page.goto(BASE + '#/igra')
  await until(page, '[data-test=result]')

  // The next deal goes on in the other language, on the same cards.
  await page.locator('[data-test=next-deal]').click()
  await page.locator('[data-test=hand] [data-card]').first().waitFor()
  const hand = () => page.locator('[data-test=hand] [data-card]').evaluateAll((c) => c.map((x) => x.getAttribute('data-card')))
  const before = await hand()
  await page.goto(BASE + '#/nastavitve')
  await page.locator('[data-test=language-sl]').click()
  await expect(page.locator('html')).toHaveAttribute('lang', 'sl')
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=hand] [data-card]').first().waitFor()
  expect(await hand()).toEqual(before)
  await expect(page.locator('[data-test=seat-2]')).toContainText('Zgornji')
  await play(page)
})

test('the rest in English: a lesson, the bidding practice, the coach, the menu, the adviser, the dialogs', async ({ page }) => {
  test.setTimeout(900_000)
  await begin(page, { seed: '26' })
  await page.goto(BASE + '#/lekcija/stetje-tarokov')
  await until(page, '[data-test=lesson-question]')
  await page.locator('[data-test=digit-2]').click()
  await page.locator('[data-test=digit-ok]').click()
  await until(page, '[data-test=lesson-next]')
  await check(page, 'lekcija-odgovor')

  await page.goto(BASE + '#/vadba-licitiranja')
  for (let n = 1; n <= 10; n++) {
    await until(page, '[data-test=lesson-question]')
    await answer(page)
    if (n === 1) await check(page, 'vadba-odgovor')
    await press(page, '[data-test=bid-next]')
  }
  await until(page, '[data-test=bid-result]')
  await check(page, 'vadba-izid')

  // The coach stops the user, who always takes the first action.
  await page.goto(BASE + '#/vodena-igra')
  await until(page, '[data-test=start]:not([disabled])')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  await page.locator('[data-test=table]').waitFor()
  await expect(async () => {
    if (!(await page.locator('[data-test=coach-banner]').count())) await step(page)
    await page.clock.runFor(700)
    expect(await page.locator('[data-test=coach-banner]').count()).toBe(1)
  }).toPass({ ...SLOW, intervals: [10] })
  await check(page, 'pasica')
  await page.locator('[data-test=menu]').click()
  await check(page, 'meni')

  await page.goto(BASE + '#/nastavitve')
  await page.locator('[data-test=erase]').click()
  await check(page, 'izbris')
  await page.locator('[data-test=erase-no]').click()

  // An evening at a real table: the own cards, then a card for another seat.
  await page.goto(BASE + '#/svetovalec')
  await page.locator('[data-test=dealer-1]').click()
  await page.locator('[data-test=adviser-begin]').click()
  for (let c = 0; c < 12; c++) await page.locator(`[data-test=card-grid] [data-card="${c * 4}"]`).click()
  await check(page, 'vecer-karte')
  await page.locator('[data-test=hand-confirm]').click()
  await expect(page.locator('[data-test=hand-confirm]')).toHaveCount(0)
  await check(page, 'vecer-licitiranje')
  await page.locator('[data-test=menu]').click()
  await check(page, 'vecer-meni')
  await page.locator('[data-test=menu-end]').click()
  await check(page, 'vecer-konec')
})

test('a rule card at the table in English', async ({ page }) => {
  await begin(page, { seed: '7', cards: true })
  await page.goto(BASE + '#/igra')
  await page.locator('[data-test=level-rules]').click()
  await page.locator('[data-test=start]').click()
  await expect(async () => {
    await step(page, ['[data-slot="0"]:not([disabled])', '[data-slot="1"]:not([disabled])'])
    await page.clock.runFor(200)
    expect(await page.locator('[data-test=rule-card]').count()).toBe(1)
  }).toPass({ ...SLOW, intervals: [50] })
  await page.clock.runFor(1000)
  await check(page, 'kartica')
})
