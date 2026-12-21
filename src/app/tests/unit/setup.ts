// Shared test setup: a fake IndexedDB, matchMedia, a clean localStorage.
import 'fake-indexeddb/auto'
import { beforeEach } from 'vitest'

let reduced = false

/** Switch prefers-reduced-motion for the next matchMedia calls. */
export function setReducedMotion(on: boolean): void {
  reduced = on
}

/** The rule cards (spec 028) off: the bots would wait for a tap that a test does not make. */
export function noRuleCards(): void {
  localStorage.setItem('tarok.settings', JSON.stringify({ ruleCards: false }))
}

if (typeof window !== 'undefined') Object.defineProperty(window, 'matchMedia', {
  configurable: true,
  value: (query: string) => ({
    matches: query.includes('prefers-reduced-motion') ? reduced : false,
    media: query,
    onchange: null,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
    dispatchEvent: () => false,
  }),
})

beforeEach(() => {
  if (typeof window === 'undefined') return
  localStorage.clear()
  noRuleCards()
  window.location.hash = ''
})
