// Hash routes (spec 019, reading 5): GitHub Pages has no fallback for deep
// links, and a hash route reloads offline without a 404 trick.
import { ref } from 'vue'

export type RouteName = 'home' | 'learn' | 'coached' | 'reviews' | 'play' | 'adviser' | 'settings' | 'rules' | 'sessionRules' | 'lesson'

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
  // A lesson (spec 028); its name follows the slash.
  lesson: '#/lekcija/',
}

/** The name of the lesson in the hash, or ''. */
const lessonIn = (hash: string) => (hash.startsWith(HASHES.lesson) ? hash.slice(HASHES.lesson.length) : '')

export function resolveRoute(hash: string): RouteName {
  if (lessonIn(hash)) return 'lesson'
  const found = (Object.keys(HASHES) as RouteName[]).find((name) => HASHES[name] === hash)
  return found ?? 'home'
}

/** The current route; follows the hash. */
export const route = ref<RouteName>(resolveRoute(window.location.hash))

/** The lesson of the route 'lesson'. */
export const lessonId = ref(lessonIn(window.location.hash))

window.addEventListener('hashchange', () => {
  route.value = resolveRoute(window.location.hash)
  lessonId.value = lessonIn(window.location.hash)
})

/** Steps taken inside the app, so "back" can return through history. */
let depth = 0

/** The place on the page that `navigate` was asked for, or null: SC-07 scrolls to it, and for a lesson it is its name (spec 028). */
export const place = ref<string | null>(null)

export function navigate(name: RouteName, at: string | null = null): void {
  depth += 1
  place.value = at
  const id = name === 'lesson' ? (at ?? '') : ''
  window.location.hash = HASHES[name] + id
  lessonId.value = id
  route.value = name
}

/** True when the page was opened at its route (a reload, a link), not reached inside the app. */
export function openedHere(): boolean {
  return depth === 0
}

/** The back button of a page: one step back, or `fallback` (Home) when the app was opened here. */
export function goBack(fallback: RouteName = 'home'): void {
  if (depth > 0) {
    depth -= 1
    window.history.back()
  } else {
    window.location.replace(HASHES[fallback])
    route.value = fallback
  }
}
