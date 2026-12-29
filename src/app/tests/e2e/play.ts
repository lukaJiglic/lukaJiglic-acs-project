// Helpers of the browser tests of the table. The user's choices are made
// by a fixed rule: the first enabled control in page order (in the discard,
// the first enabled cards, then "Potrdi"). Playwright's clock skips the bot
// delays and trick pauses.
import { readFileSync } from 'node:fs'
import { expect, type Page } from '@playwright/test'

export const BASE = '/lukaJiglic-acs-project/'

/**
 * Settings and, for the next session, a known seed. Runs before every load.
 * The rule cards of spec 028 are off, so they stop no other test; `cards` turns them on.
 */
export async function prepare(page: Page, opts: { seed?: string; speed?: string; confirm?: boolean; cards?: boolean } = {}) {
  await page.addInitScript((o) => {
    if (!localStorage.getItem('tarok.settings')) {
      localStorage.setItem(
        'tarok.settings',
        JSON.stringify({ speed: o.speed ?? 'hitro', confirmPlay: o.confirm ?? false, installHintDismissed: true, everStarted: true, ruleCards: o.cards ?? false }),
      )
    }
    if (o.seed && !sessionStorage.getItem('seedUsed')) {
      localStorage.setItem('tarok.testSeed', o.seed)
      sessionStorage.setItem('seedUsed', '1')
    }
  }, opts)
}

/**
 * One step of the user, or of time. Returns 'acted', 'waited' or 'over'. `prefer` selectors go first.
 * With `stop`: 'there', and no action, when the user is to act and `stop` is on the page. Looked at in
 * the same call as the action, since the engine's answer can come between two calls.
 */
export async function step(page: Page, prefer: string[] = [], stop = ''): Promise<'acted' | 'waited' | 'over' | 'there'> {
  return page.evaluate(([prefer, stop]) => {
    if (document.querySelector('[data-test=result]')) return 'over'
    if (stop && document.querySelector(stop) && document.querySelector('[data-test=strip].turn')) return 'there'
    for (const sel of prefer) {
      const p = document.querySelector<HTMLButtonElement>(sel)
      if (p && !p.disabled) {
        p.click()
        return 'acted'
      }
    }
    const confirm = document.querySelector<HTMLButtonElement>('[data-test=discard-confirm]')
    if (confirm) {
      if (!confirm.disabled) {
        confirm.click()
        return 'acted'
      }
      const card = document.querySelector<HTMLButtonElement>('[data-test=hand] button[data-slot]:not([disabled])')
      if (card) {
        card.click()
        return 'acted'
      }
      return 'waited'
    }
    const btn = document.querySelector<HTMLButtonElement>('[data-test=table] button[data-slot]:not([disabled])')
    if (btn) {
      btn.click()
      return 'acted'
    }
    return 'waited'
  }, [prefer, stop] as const)
}

/** The user bids tri when it can, so the user is often the declarer. */
export const BID_TRI = ['[data-test=ladder] button[data-slot="2"]:not([disabled])']

/** Plays until the deal is over, or until `stopAt` user actions. Needs page.clock installed. */
export async function play(page: Page, stopAt = Infinity, prefer: string[] = []): Promise<number> {
  let acted = 0
  for (let i = 0; i < 4000; i++) {
    const r = await step(page, prefer)
    if (r === 'over') return acted
    if (r === 'acted') {
      acted++
      if (acted >= stopAt) {
        await page.clock.runFor(50)
        return acted
      }
    }
    await page.clock.runFor(r === 'acted' ? 50 : 700)
  }
  throw new Error('the deal did not end')
}

/** The stored current session (IndexedDB), as the page wrote it. */
export async function stored(page: Page): Promise<{ snapshot: string } | undefined> {
  return page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const open = indexedDB.open('tarok-trener')
        open.onerror = () => reject(open.error)
        open.onsuccess = () => {
          const tx = open.result.transaction('kv', 'readonly')
          const get = tx.objectStore('kv').get('session.current')
          get.onsuccess = () => resolve(get.result)
          get.onerror = () => reject(get.error)
        }
      }),
  )
}

/** What the table shows: the hand, the trick, the strip, the enabled slots, the score. */
export async function tableState(page: Page) {
  return page.evaluate(() => ({
    hand: [...document.querySelectorAll('[data-test=hand] button')].map((b) => b.getAttribute('data-card')),
    trick: [...document.querySelectorAll('[data-test=trick] .slot')].map((s) => `${s.getAttribute('data-seat')}:${s.querySelector('[data-card]')?.getAttribute('data-card')}`),
    strip: document.querySelector('[data-test=strip]')?.textContent,
    legal: [...document.querySelectorAll('[data-test=table] button[data-slot]:not([disabled])')].map((b) => b.getAttribute('data-slot')),
    score: document.querySelector('[data-test=score]')?.textContent,
    chip: document.querySelector('[data-test=contract-chip]')?.textContent,
    seats: [...document.querySelectorAll('[data-test^=seat-]')].map((s) => s.textContent),
    talon: [...document.querySelectorAll('[data-test=talon] [data-card]')].map((c) => c.getAttribute('data-card')),
    result: document.querySelector('[data-test=result]')?.textContent ?? null,
    session: document.querySelector('[data-test=session-table]')?.textContent ?? null,
  }))
}

/** The WASM module in the test runner, to name the seat of every action. */
export async function engine() {
  const mod = await import('../../src/engine/pkg/tarok_wasm.js')
  mod.initSync({ module: readFileSync(new URL('../../src/engine/pkg/tarok_wasm_bg.wasm', import.meta.url)) })
  return mod
}

const MASK = (1n << 64n) - 1n
const GAMMA = 0x9e3779b97f4a7c15n
function mix(z: bigint): bigint {
  z = (z + GAMMA) & MASK
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK
  return z ^ (z >> 31n)
}

/** SplitMix64, as scripts/choose-sessions.mjs and the crate's parity::Picker. */
export class Picker {
  private state: bigint
  constructor(seed: string | number) {
    this.state = BigInt(seed)
  }
  index(n: number): number {
    const out = mix(this.state)
    this.state = (this.state + GAMMA) & MASK
    return Number(out % BigInt(n))
  }
}

/** The enabled slots on the table, rising; in the discard, the hand cards that can go to the tray. */
export async function enabledSlots(page: Page): Promise<{ slots: number[]; discard: boolean; confirm: boolean }> {
  return page.evaluate(() => {
    const confirm = document.querySelector<HTMLButtonElement>('[data-test=discard-confirm]')
    const sel = confirm ? '[data-test=hand] button[data-slot]:not([disabled])' : '[data-test=table] button[data-slot]:not([disabled])'
    const slots = [...new Set([...document.querySelectorAll(sel)].map((b) => Number(b.getAttribute('data-slot'))))].sort((a, b) => a - b)
    return { slots, discard: !!confirm, confirm: !!confirm && !confirm.disabled }
  })
}

/** Clicks the control of a slot (the first in page order). */
export async function press(page: Page, selector: string) {
  await page.evaluate((sel) => document.querySelector<HTMLElement>(sel)!.click(), selector)
}

/** How long the engine may take for one thing. WAIT shortens it while a test is written. */
export const SLOW = { timeout: Number(process.env.WAIT ?? 300_000) }

/** The page's own time goes on while the engine works in real time. */
export async function until(page: Page, selector: string): Promise<void> {
  await expect(async () => {
    await page.clock.runFor(700)
    expect(await page.locator(selector).count()).toBeGreaterThan(0)
  }).toPass({ ...SLOW, intervals: [50] })
}

/** One answer at the table of a puzzle or a hand: the first legal action, or the cards of a discard. */
export async function answer(page: Page): Promise<void> {
  for (let i = 0; i < 40; i++) {
    if (await page.locator('[data-test=lesson-answer]').count()) return
    await page.evaluate(() => {
      const confirm = document.querySelector<HTMLButtonElement>('[data-test=discard-confirm]')
      if (confirm && !confirm.disabled) return confirm.click()
      const within = confirm ? '[data-test=hand] ' : ''
      document.querySelector<HTMLButtonElement>(`${within}button[data-slot]:not([disabled])`)?.click()
    })
    await page.clock.runFor(700)
  }
  await until(page, '[data-test=lesson-answer]')
}
