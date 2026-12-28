// Settings in localStorage through VueUse (D58, criterion 52).
import { useStorage } from '@vueuse/core'
import { computed, type WritableComputedRef } from 'vue'
import { DEFAULT_STRICTNESS, STRICTNESS, type Strictness } from '../explain/judge'
import { DEFAULT_TEMPERATURE } from '../engine/protocol'
import { LANGUAGES, type Language } from '../i18n'
import { SPEED_ORDER, type Speed } from './speed'
import type { Level } from '../stores/table'

export interface Settings {
  speed: Speed
  confirmPlay: boolean
  installHintDismissed: boolean
  /** Set when the first session starts; the intro sentence then hides. */
  everStarted: boolean
  /** The temperature step of the level Agent, T in hundredths (spec 032, criterion 29). */
  netTemperature: number
  /** The level picked on "Stopnje" for the next sessions; empty keeps the app's own (spec 030). */
  chosenLevel: Level | ''
  /** How strict the coach is in the next coached session (spec 026). */
  strictness: Strictness
  /** The rule cards on the table (spec 028, reading 6). Turned on again, all are shown again. */
  ruleCards: boolean
  /** The rule cards already shown on this device, by id. */
  seenCards: string[]
  /** The language of the texts (spec 053). */
  language: Language
}

export const SETTINGS_KEY = 'tarok.settings'
const DEFAULTS: Settings = { speed: 'normalno', confirmPlay: true, installHintDismissed: false, everStarted: false, netTemperature: DEFAULT_TEMPERATURE, chosenLevel: '', strictness: DEFAULT_STRICTNESS, ruleCards: true, seenCards: [], language: 'sl' }

/** A stored value of an older version falls back to the default. */
function valid<K extends keyof Settings>(k: K, v: Settings[K]): Settings[K] {
  if (k === 'speed') return (SPEED_ORDER.includes(v as Speed) ? v : DEFAULTS.speed) as Settings[K]
  if (k === 'chosenLevel') return (['random', 'rules', 'net'].includes(v as string) ? v : '') as Settings[K]
  if (k === 'strictness') return (STRICTNESS.includes(v as Strictness) ? v : DEFAULTS.strictness) as Settings[K]
  if (k === 'language') return (LANGUAGES.includes(v as Language) ? v : DEFAULTS.language) as Settings[K]
  if (k === 'seenCards') return (Array.isArray(v) ? v : DEFAULTS.seenCards) as Settings[K]
  return typeof v === typeof DEFAULTS[k] ? v : DEFAULTS[k]
}

type SettingRefs = { [K in keyof Settings]: WritableComputedRef<Settings[K]> } & {
  /** The choice of "Stopnje" (spec 030): the level and, for the agent, its step. */
  chooseLevel: (level: Level, temperature?: number) => void
}

/** One ref per setting. Instances with the same key stay in sync (VueUse). */
export function useSettings(): SettingRefs {
  const state = useStorage<Settings>(SETTINGS_KEY, { ...DEFAULTS }, localStorage, { mergeDefaults: true, flush: 'sync' })
  const field = <K extends keyof Settings>(k: K) =>
    computed<Settings[K]>({
      get: () => valid(k, state.value[k]),
      set: (v) => {
        state.value = { ...state.value, [k]: v }
      },
    })
  return {
    speed: field('speed'),
    confirmPlay: field('confirmPlay'),
    installHintDismissed: field('installHintDismissed'),
    everStarted: field('everStarted'),
    netTemperature: field('netTemperature'),
    chosenLevel: field('chosenLevel'),
    // One write: the storage drops a second write in the same tick.
    chooseLevel: (level, temperature) => {
      state.value = { ...state.value, chosenLevel: level, ...(temperature === undefined ? {} : { netTemperature: temperature }) }
    },
    strictness: field('strictness'),
    ruleCards: computed({
      get: () => valid('ruleCards', state.value.ruleCards),
      set: (on) => {
        state.value = { ...state.value, ruleCards: on, seenCards: on ? [] : state.value.seenCards }
      },
    }),
    seenCards: field('seenCards'),
    language: field('language'),
  }
}
