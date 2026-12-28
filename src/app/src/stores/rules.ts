// The rules chosen on SC-07 (spec 036, criteria 22 and 23): one store for
// this concern. They are kept in localStorage between visits and apply to
// the next session; a live session keeps its own rules (reading 1).
import { useStorage } from '@vueuse/core'
import { defineStore } from 'pinia'
import { computed } from 'vue'
import { presetLabel } from '../i18n/rules'
import {
  DEFAULT_RULES,
  greyedBy,
  PRESETS,
  presetOf,
  ROWS,
  rulesText,
  storedChoice,
  type EngineToggle,
  type PresetName,
  type RuleValues,
} from '../lib/rules'

export const RULES_KEY = 'tarok.rules'

export const useRulesStore = defineStore('rules', () => {
  const stored = useStorage<RuleValues>(RULES_KEY, { ...DEFAULT_RULES }, localStorage, { flush: 'sync' })
  const values = computed<RuleValues>(() => storedChoice(stored.value))
  const preset = computed(() => presetOf(values.value))
  const label = computed(() => presetLabel(preset.value))
  const text = computed(() => rulesText(values.value))
  const isDefault = computed(() => preset.value === 'default')

  function setPreset(name: PresetName) {
    stored.value = { ...PRESETS[name] }
  }

  /** The rules of a code (spec 050, criterion 14). */
  function setValues(next: RuleValues) {
    stored.value = { ...next }
  }

  /** Why a toggle cannot be changed now, or null. */
  function greyed(id: string): string | null {
    return greyedBy(id, values.value)
  }

  /** Sets a T0 toggle or the switch; later toggles, greyed ones and unknown letters are refused. */
  function set(id: string, letter: string) {
    const row = ROWS[id]
    if (!row || row.kind !== 't0' || greyed(id)) return
    if (!row.options.some((o) => o.letter === letter)) return
    stored.value = { ...values.value, [id as EngineToggle]: letter }
  }

  return { values, preset, label, text, isDefault, setPreset, setValues, greyed, set }
})
