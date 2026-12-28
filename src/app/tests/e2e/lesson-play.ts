// How the browser tests go through a lesson (spec 028).
import { readFileSync } from 'node:fs'
import { expect, type Page } from '@playwright/test'

interface LessonFile {
  deals: { record: { decisions: { chosen: number }[] }; steps: { decision: number; ask: string; wrong?: number }[] }[]
}
export function stepsOf(id: string) {
  const lesson = JSON.parse(readFileSync(new URL(`../../src/lessons/${id}.json`, import.meta.url), 'utf8')) as LessonFile
  return lesson.deals.flatMap((d) => d.steps.map((s) => ({ taught: d.record.decisions[s.decision].chosen, wrong: s.wrong! })))
}

const QUESTION = '[data-test=lesson-question]'

/** To the next question. The clock of the page is real; "Preskoči" keeps it short. */
export async function toQuestion(page: Page) {
  const skip = page.locator('[data-test=lesson-skip]')
  await expect(skip.or(page.locator(QUESTION)).first()).toBeVisible({ timeout: 30_000 })
  if (await skip.count()) await skip.click({ timeout: 2_000 }).catch(() => {})
  await expect(page.locator(QUESTION)).toBeVisible({ timeout: 30_000 })
}

/** A card (slots 90 to 143) from the hand, or an announcement from the bar. */
export async function answer(page: Page, slot: number) {
  if (slot >= 90) await page.locator(`[data-test=hand] button[data-slot="${slot}"]`).click({ position: { x: 10, y: 20 } })
  else await page.locator(`[data-test=action-bar] button[data-slot="${slot}"]`).click()
  await expect(page.locator('[data-test=lesson-agent]')).toBeVisible({ timeout: 30_000 })
}
