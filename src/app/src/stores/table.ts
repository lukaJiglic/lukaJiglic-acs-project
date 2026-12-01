// The table's UI state (criterion 27): what is lifted, which sheet is open.
// Nothing here is game state; that lives in the game store and the engine.
import { defineStore } from 'pinia'

export type Level = 'random' | 'rules'

export const useTableStore = defineStore('table', {
  state: () => ({
    /** Level chosen on the setup sheet; Pravila is preselected (D24). */
    level: 'rules' as Level,
    /** The card index lifted by a first tap, or null. */
    lifted: null as number | null,
    sessionSheetOpen: false,
  }),
})
