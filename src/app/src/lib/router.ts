// Hash routes (spec 019, reading 5): GitHub Pages has no fallback for deep
// links, and a hash route reloads offline without a 404 trick.
import { ref } from 'vue'

export type RouteName = 'home' | 'learn' | 'coached' | 'reviews' | 'play' | 'adviser' | 'settings' | 'rules' | 'sessionRules'

// SC-07 (spec 036, criterion 23): the rules for the next session, and the
// live session's rules, read-only, from the table menu.
const HASHES: Record<RouteName, string> = {
  home: '#/',
  // SC-02 (spec 026): the hub, "Vodena igra" and "Pregledi".
  learn: '#/ucenje',
  coached: '#/vodena-igra',
  reviews: '#/pregledi',
  play: '#/igra',
  // SC-03 in Adviser mode (spec 029).
  adviser: '#/svetovalec',
  settings: '#/nastavitve',
  rules: '#/pravila',
  sessionRules: '#/pravila-seje',
}

export function resolveRoute(hash: string): RouteName {
  const found = (Object.keys(HASHES) as RouteName[]).find((name) => HASHES[name] === hash)
  return found ?? 'home'
}

/** The current route; follows the hash. */
export const route = ref<RouteName>(resolveRoute(window.location.hash))

window.addEventListener('hashchange', () => {
  route.value = resolveRoute(window.location.hash)
})

/** Steps taken inside the app, so "back" can return through history. */
let depth = 0

export function navigate(name: RouteName): void {
  depth += 1
  window.location.hash = HASHES[name]
  route.value = name
}

/** True when the page was opened at its route (a reload, a link), not reached inside the app. */
export function openedHere(): boolean {
  return depth === 0
}

/** The back button of a page: one step back, or Home when the app was opened here. */
export function goBack(): void {
  if (depth > 0) {
    depth -= 1
    window.history.back()
  } else {
    window.location.replace(HASHES.home)
    route.value = 'home'
  }
}
