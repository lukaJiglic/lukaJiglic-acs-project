// The table's UI state (criterion 27): what is lifted, the discard tray,
// which sheet is open. Nothing here is game state; that lives in the game
// store and the engine.
import { defineStore } from 'pinia'

export type Level = 'random' | 'rules' | 'net'

export const useTableStore = defineStore('table', {
  state: () => ({
    /** Level chosen on the setup sheet: Pravila until the model is loaded, then the network (D188 B). */
    level: 'rules' as Level,
    /** The user picked a level on the sheet; it is then kept. */
    levelPicked: false,
    /** The card index lifted by a first tap, or null. */
    lifted: null as number | null,
    /** Cards picked for the discard, in order. */
    tray: [] as number[],
    sessionSheetOpen: false,
    menuOpen: false,
    lastTrickOpen: false,
    confirmEnd: false,
    /** The user has said something in this turn of the round of announcements. */
    said: false,
  }),
  actions: {
    reset() {
      this.lifted = null
      this.tray = []
      this.menuOpen = false
      this.lastTrickOpen = false
      this.confirmEnd = false
      this.said = false
    },
  },
})
