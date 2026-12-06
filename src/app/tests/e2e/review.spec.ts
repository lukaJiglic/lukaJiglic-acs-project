// Browser test of spec 023 (criteria 11 and 16): one whole deal at
// "Pravila", the review on the result sheet, and its layout at 360 x 800.
// The page's sections are compared with the engine's review of the record
// the page kept, run here in Node.
import { expect, test, type Page } from '@playwright/test'
import { BASE, engine, play, prepare } from './play'

async function tap(page: Page, selector: string) {
  await page.locator(selector).waitFor()
  await page.evaluate((sel) => document.querySelector<HTMLElement>(sel)!.click(), selector)
  await page.clock.runFor(50)
}

/** The deal records in the session snapshot the page kept in IndexedDB. */
async function keptRecords(page: Page): Promise<Record<string, string>> {
  const snapshot = await page.evaluate(
    () =>
      new Promise<string | null>((resolve, reject) => {
        const open = indexedDB.open('tarok-trener')
        open.onerror = () => reject(open.error)
        open.onsuccess = () => {
          const get = open.result.transaction('kv', 'readonly').objectStore('kv').get('session.current')
          get.onsuccess = () => resolve((get.result as { snapshot?: string } | undefined)?.snapshot ?? null)
          get.onerror = () => reject(get.error)
        }
      }),
  )
  const rows = snapshot ? ((JSON.parse(snapshot) as { rows?: { deal: number; record: string }[] }).rows ?? []) : []
  return Object.fromEntries(rows.map((r) => [String(r.deal), r.record]))
}

test.describe('spec 023: the review of a finished deal', () => {
  test('one deal at Pravila: every section, the engine\'s tricks, folded at 360 px', async ({ page }) => {
    await page.clock.install()
    await prepare(page, { seed: '2323' })
    await page.goto(BASE + '#/igra')
    await tap(page, '[data-test=level-rules]')
    await tap(page, '[data-test=start]')
    await page.locator('[data-test=table]').waitFor()
    await play(page)
    for (let i = 0; i < 100 && (await page.locator('[data-test=review]').count()) === 0; i++) await page.clock.runFor(50)
    await expect(page.locator('[data-test=review]')).toHaveCount(1)

    // Criterion 16: every section is there.
    for (const s of ['score', 'announcements', 'bidding', 'talon', 'tricks', 'hands']) {
      await expect(page.locator(`[data-test=sec-${s}]`)).toHaveCount(1)
    }
    // The trick winners and cards are the engine's for the record the page kept
    // in its session snapshot.
    const records = await keptRecords(page)
    expect(Object.keys(records)).toEqual(['1'])
    const mod = await engine()
    const review = JSON.parse(mod.review(records['1']))
    const shown = await page.evaluate(() =>
      [...document.querySelectorAll('[data-test=trick-row]')].map((r) => ({
        winner: Number(r.getAttribute('data-winner')),
        cards: [...r.querySelectorAll('[data-test=trick-play] [data-card]')].map((c) => Number(c.getAttribute('data-card'))),
      })),
    )
    expect(shown).toEqual(review.tricks.map((t: { winner: number; cards: number[] }) => ({ winner: t.winner, cards: t.cards })))
    expect(await page.locator('[data-test=entry]').allTextContents()).toHaveLength(4)

    // Criterion 11: the score lines open, the rest folded and short; no
    // sideways scroll, also with every section open.
    const folded = await page.evaluate(() =>
      ['announcements', 'bidding', 'talon', 'tricks', 'hands'].map((s) => {
        const d = document.querySelector<HTMLDetailsElement>(`[data-test=sec-${s}]`)!
        return { open: d.open, height: d.getBoundingClientRect().height }
      }),
    )
    for (const f of folded) {
      expect(f.open).toBe(false)
      expect(f.height).toBeLessThanOrEqual(56)
    }
    expect(await page.locator('[data-test=sec-score]').evaluate((d) => (d as HTMLDetailsElement).open)).toBe(true)
    await page.evaluate(() => document.querySelectorAll('details').forEach((d) => (d.open = true)))
    await page.clock.runFor(50)
    const scroll = await page.evaluate(() => {
      const sheet = document.querySelector('[data-test=sheet]')!
      return { page: document.scrollingElement!.scrollWidth, client: document.scrollingElement!.clientWidth, sheet: sheet.scrollWidth - sheet.clientWidth }
    })
    expect(scroll.page).toBeLessThanOrEqual(scroll.client)
    expect(scroll.sheet).toBeLessThanOrEqual(0)
    await expect(page.locator('[data-test=next-deal]')).toHaveCount(1)
  })
})
