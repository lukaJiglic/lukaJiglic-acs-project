// Criterion 63: 20 seeded sessions of 5 deals at 360 x 800, in Chromium
// and WebKit. The user's choices are a seeded picker among the enabled
// controls; every deal reaches SC-05 with the engine's entries, chosen and
// computed outside the browser (scripts/choose-sessions.mjs). Criterion 34
// over the same 100 deals: every played card at the seat the engine names,
// and every bot's last bid or announcement as its bubble.
import { readFileSync } from 'node:fs'
import { expect, test, type Page } from '@playwright/test'
import { kontraLabel, slotLabel } from '../../src/game/slots'
import { signed } from '../../src/i18n'
import { BASE, enabledSlots, engine, Picker, prepare, press, stored } from './play'

const FILE = JSON.parse(readFileSync(new URL('./sessions.json', import.meta.url), 'utf8'))
const POSITION = ['bottom', 'left', 'top', 'right']

interface Seen {
  /** pos: from the slot's class; geo: from where it lies against the trick's centre. */
  cards: { card: string; seat: string; pos: string; geo: string }[]
  bubbles: Record<string, string>
}

async function observe(page: Page) {
  await page.addInitScript(() => {
    const w = window as unknown as { seen: Seen }
    w.seen = { cards: [], bubbles: {} }
    new MutationObserver((records) => {
      for (const r of records)
        r.addedNodes.forEach((n) => {
          if (!(n instanceof HTMLElement)) return
          const slots = n.classList.contains('slot') ? [n] : [...n.querySelectorAll<HTMLElement>('.slot')]
          for (const el of slots) {
            const r = el.getBoundingClientRect()
            const c = el.closest('[data-test=trick]')!.getBoundingClientRect()
            const dx = r.x + r.width / 2 - (c.x + c.width / 2)
            const dy = r.y + r.height / 2 - (c.y + c.height / 2)
            const geo = Math.abs(dx) > Math.abs(dy) ? (dx < 0 ? 'left' : 'right') : dy < 0 ? 'top' : 'bottom'
            w.seen.cards.push({
              card: el.querySelector('[data-card]')!.getAttribute('data-card')!,
              seat: el.getAttribute('data-seat')!,
              pos: [...el.classList].find((k) => k.startsWith('at-'))!.slice(3),
              geo,
            })
          }
        })
      for (const b of document.querySelectorAll('[data-test^=seat-] [data-test=bubble]')) {
        const seat = b.closest('[data-test^=seat-]')!.getAttribute('data-test')!.slice(5)
        w.seen.bubbles[seat] = b.textContent ?? ''
      }
    }).observe(document, { childList: true, subtree: true, characterData: true })
  })
}

/** Replays the stored deal in the test runner: each card's seat, each bot's last call. */
async function engineFacts(page: Page) {
  const mod = await engine()
  const snap = JSON.parse((await stored(page))!.snapshot)
  const t = new mod.Table(BigInt(snap.seed), BigInt(snap.current.deal), snap.current.dealer, Uint8Array.from(snap.current.radelci), [
    snap.level,
    snap.level,
    snap.level,
  ])
  const seats = new Map<number, number>()
  const calls: Record<string, string> = {}
  const kontra = [0, 0, 0, 0, 0, 0]
  for (const slot of snap.current.actions as number[]) {
    const seat = t.toAct()
    if (seat === 0) t.apply(slot)
    else expect(JSON.parse(t.botStep()).slot).toBe(slot)
    if (slot >= 90 && slot <= 143) seats.set(slot - 90, seat)
    let label: string | null = null
    if (slot <= 16 || (slot >= 77 && slot <= 81)) label = slotLabel(slot)
    else if (slot >= 82 && slot <= 87) label = kontraLabel(slot - 82, kontra[slot - 82]++)
    if (label && seat !== 0) calls[String(seat)] = label
  }
  t.free()
  return { seats, calls, snap }
}

async function userStep(page: Page, pick: Picker): Promise<boolean> {
  const { slots, discard, confirm } = await enabledSlots(page)
  if (discard && confirm) {
    await press(page, '[data-test=discard-confirm]')
    return true
  }
  if (!slots.length) return false
  const slot = slots[pick.index(slots.length)]
  const scope = discard ? '[data-test=hand]' : '[data-test=table]'
  await press(page, `${scope} button[data-slot="${slot}"]:not([disabled])`)
  return true
}

for (const [i, s] of (
  FILE.sessions as { seed: string; level: 'rules' | 'random'; deals: { entries: number[]; actions: number[] }[] }[]
).entries()) {
  test(`criterion 63, session ${i + 1} (seed ${s.seed}, ${s.level})`, async ({ page }) => {
    test.setTimeout(600_000)
    page.on('pageerror', (e) => console.log('PAGEERROR', e.message.slice(0, 300)))
    await page.clock.install()
    await observe(page)
    await prepare(page, { seed: s.seed })
    await page.goto(BASE + '#/igra')
    await press(page, `[data-test=level-${s.level}]`)
    await page.clock.runFor(50)
    await press(page, '[data-test=start]')
    await page.locator('[data-test=table]').waitFor()
    const pick = new Picker(s.seed)
    for (let d = 0; d < FILE.deals; d++) {
      // A time limit, not a count of rounds: on a busy machine the worker's
      // replies take real time while the page's clock is held.
      const deadline = Date.now() + 240_000
      while (Date.now() < deadline && !(await page.locator('[data-test=result]').count())) {
        const acted = await userStep(page, pick)
        await page.clock.runFor(acted ? 50 : 700)
        if (!acted) await page.waitForTimeout(10)
      }
      // SC-05 with the engine's entries.
      for (let seat = 0; seat < 4; seat++) {
        await expect(page.locator(`[data-test=lines-${seat}] [data-test=entry] .num`)).toHaveText(signed(s.deals[d].entries[seat]))
      }
      // Criterion 34: cards and calls at the seats the engine names.
      const facts = await engineFacts(page)
      // The same seeded choices as outside the browser: every action agrees.
      expect(facts.snap.seed).toBe(s.seed)
      expect(facts.snap.level).toBe(s.level)
      expect(facts.snap.current.actions, `deal ${d + 1}`).toEqual(s.deals[d].actions)
      const seen = await page.evaluate(() => (window as unknown as { seen: Seen }).seen)
      // Every played card was seen on the table, each at its seat.
      expect(new Set(seen.cards.map((c) => Number(c.card)))).toEqual(new Set(facts.seats.keys()))
      for (const c of seen.cards) {
        const seat = facts.seats.get(Number(c.card))
        expect(seat, `deal ${d + 1} card ${c.card}`).toBeDefined()
        expect(c.seat).toBe(String(seat))
        expect(c.pos).toBe(POSITION[seat!])
        expect(c.geo, `deal ${d + 1} card ${c.card} lies toward its seat`).toBe(POSITION[seat!])
      }
      for (const [seat, call] of Object.entries(facts.calls)) expect(seen.bubbles[seat], `deal ${d + 1} seat ${seat}`).toBe(call)
      await page.evaluate(() => ((window as unknown as { seen: Seen }).seen = { cards: [], bubbles: {} }))
      if (d + 1 < FILE.deals) {
        await press(page, '[data-test=next-deal]')
        await page.clock.runFor(50)
        // The worker's reply removes the result sheet; until then the loop
        // above would see the old result and stop at once (a WebKit race,
        // as in table.spec.ts).
        for (let i = 0; i < 200 && (await page.locator('[data-test=result]').count()); i++) await page.clock.runFor(50)
        await expect(page.locator('[data-test=result]')).toHaveCount(0)
      }
    }
  })
}
