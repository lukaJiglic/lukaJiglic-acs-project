// A small i18n layer (D40): t(key, params). Slovenian only in this slice
// (D176 G); the English file comes with the English pass.
import { ref } from 'vue'
import { sl } from './sl'

export type Key = keyof typeof sl

/**
 * The names the learner gave the seats 1 to 3 at a real table (spec 029,
 * A-1). Set while the adviser is open, so every sentence uses them.
 */
export const seatNames = ref<readonly string[]>([])

/** The text of a key, with {name} parameters filled in. */
export function t(key: Key, params?: Record<string, string | number>): string {
  const text: string = (seatNames.value.length && /^seat\.[1-3]$/.test(key) && seatNames.value[Number(key.slice(5)) - 1]) || sl[key]
  if (!params) return text
  return text.replace(/\{(\w+)\}/g, (m, name: string) => (name in params ? String(params[name]) : m))
}

/** A signed score for the session sheet and the "Nadaljuj" card: +35, −70, 0. */
export function signed(n: number): string {
  if (n > 0) return `+${n}`
  if (n < 0) return `−${Math.abs(n)}`
  return '0'
}
