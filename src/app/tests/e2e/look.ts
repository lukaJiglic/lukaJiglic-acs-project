// The look rules of spec 035, criterion 8, for the browser tests of every page.
import { expect, type Page } from '@playwright/test'

/** Heights of the visible controls, and the count of visible primary buttons. */
export async function controls(page: Page) {
  return page.evaluate(() => {
    const visible = (el: Element) => {
      const r = el.getBoundingClientRect()
      const s = getComputedStyle(el)
      return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'
    }
    const all = [...document.querySelectorAll('button, a[href], [role=button], select, input:not([type=hidden])')].filter(visible)
    return {
      // Cards in the hand are pictures of cards, sized by the table; the grid of
      // 54 cards has its own limit, 40 px (spec 029, criterion 8).
      short: all
        .filter((el) => !el.matches('[data-slot], [data-test=card-grid] .cell') && el.getBoundingClientRect().height < 43.5)
        .map((el) => `${el.tagName} ${el.getAttribute('data-test') ?? el.className} ${el.getBoundingClientRect().height.toFixed(1)}`),
      lowBtn: all
        .filter((el) => el.matches('.btn') && el.getBoundingClientRect().height < 47.5)
        .map((el) => `${el.getAttribute('data-test') ?? el.className} ${el.getBoundingClientRect().height.toFixed(1)}`),
      primaries: all.filter((el) => el.matches('.btn-primary')).length,
    }
  })
}

/** Controls of at least 44 px, buttons of 48 px, one primary button, no sideways scroll. */
export async function looksRight(page: Page, name: string): Promise<void> {
  const c = await controls(page)
  expect(c.short, `${name}: controls under 44 px`).toEqual([])
  expect(c.lowBtn, `${name}: buttons under 48 px`).toEqual([])
  expect(c.primaries, `${name}: primary buttons`).toBeLessThanOrEqual(1)
  const over = await page.evaluate(() => document.scrollingElement!.scrollWidth - document.scrollingElement!.clientWidth)
  expect(over, `${name}: scrolls sideways`).toBeLessThanOrEqual(0)
}
