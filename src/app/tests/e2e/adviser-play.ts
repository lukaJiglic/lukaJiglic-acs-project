// The deal of the browser tests of "Svetovalec" (spec 029), and how one step of
// it is tapped in.
import { readFileSync } from 'node:fs'
import { expect, type Page } from '@playwright/test'

type Entry = { kind: 'act'; seat: number; slot: number } | { kind: 'noMoreShown' } | { kind: 'talon' | 'shown' | 'open'; card: number }
export const deal = JSON.parse(readFileSync(new URL('./adviser-deal.json', import.meta.url), 'utf8')) as {
  dealer: number
  hand: number[]
  entries: number[]
  steps: Entry[][]
}

/** The first slot of a card that is played. */
export const PLAY = 90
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
export async function tapIn(page: Page, entries: Entry[]): Promise<boolean> {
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
