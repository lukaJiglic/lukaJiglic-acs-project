// The texts of the rules screen in the chosen language (spec 053). The
// Slovenian ones are in lib/rules.ts, which the script of the lesson texts
// reads too; the English ones are in rules-en.ts.
import { greyedBy, optionLabel, PRESET_LABELS, type PresetName, type RuleGroup, type RuleValues, type ToggleRow } from '../lib/rules'
import { english } from './index'
import { GROUPS_EN, NO_RADELCI_EN, PRESETS_EN, ROWS_EN } from './rules-en'

export const presetLabel = (name: PresetName | 'custom'): string => (english() ? PRESETS_EN : PRESET_LABELS)[name]
export const groupTitle = (group: RuleGroup): string => (english() ? GROUPS_EN[group.id] : group.title)
export const rowName = (row: ToggleRow): string => (english() ? ROWS_EN[row.id] : row).name
export const rowLine = (row: ToggleRow): string => (english() ? ROWS_EN[row.id] : row).line

/** The label of a row's letter. */
export const optionText = (id: string, letter: string): string => (english() ? ROWS_EN[id]?.options[letter] : undefined) ?? optionLabel(id, letter)

/** Why a toggle cannot be changed now (D48), or null. */
export function greyedText(id: string, values: RuleValues): string | null {
  const why = greyedBy(id, values)
  return why && english() ? NO_RADELCI_EN : why
}
