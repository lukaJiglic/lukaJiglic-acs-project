// The language of the app (spec 053, criterion 4): Slovenian unless English
// was chosen in "Nastavitve" or asked for by the address (reading 1).
import { watch } from 'vue'
import { language, LANGUAGES, type Language } from '../i18n'
import { useSettings } from './settings'

const PARAM = 'jezik'
const known = (x: string | null): Language | null => LANGUAGES.find((l) => l === x) ?? null

/**
 * The language of `?jezik=en`, before the hash or in it, and the address
 * without it. It is taken once: a later choice in the settings must hold
 * after a reload.
 */
export function languageIn(href: string): { asked: Language | null; rest: string } {
  const url = new URL(href)
  let asked = known(url.searchParams.get(PARAM))
  url.searchParams.delete(PARAM)
  const at = url.hash.indexOf('?')
  if (at >= 0) {
    const query = new URLSearchParams(url.hash.slice(at + 1))
    if (query.has(PARAM)) {
      asked = known(query.get(PARAM)) ?? asked
      query.delete(PARAM)
      const left = query.toString()
      url.hash = url.hash.slice(0, at) + (left ? `?${left}` : '')
    }
  }
  return { asked, rest: url.href }
}

/** Before the router reads the address: a language in it becomes the setting. */
export function takeLanguage(): void {
  const { asked, rest } = languageIn(location.href)
  if (!asked) return
  useSettings().language.value = asked
  history.replaceState(history.state, '', rest)
}

/** The texts and `<html lang>` follow the setting, at once. */
export function followLanguage(): void {
  watch(
    useSettings().language,
    (l) => {
      language.value = l
      document.documentElement.lang = l
    },
    { immediate: true, flush: 'sync' },
  )
}
