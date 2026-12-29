// The choice of the bots' level (criterion 33; spec 022, spec 032): on the
// setup sheet, and for a deal from a link (spec 050).
import { computed } from 'vue'
import { stepOf, type Step } from '../game/strength'
import { useGameStore } from '../stores/game'
import { useTableStore, type Level } from '../stores/table'
import { useSettings } from './settings'

export function useLevelChoice() {
  const game = useGameStore()
  const table = useTableStore()
  const { netTemperature, chosenLevel } = useSettings()

  /** The step of the level Agent, kept in local storage; the strongest by default (D219). */
  const chosen = computed(() => stepOf(netTemperature.value))
  const temperature = computed(() => chosen.value.temperature_hundredths)

  /** The trained level can be picked once its model is loaded (D64: "Začni" never waits). */
  const netReady = computed(() => game.model.state === 'ready')
  const available = (id: Level) => id !== 'net' || netReady.value

  /**
   * D188 B: the trained level is preselected once the model is loaded, unless
   * the user picked another, here or on "Stopnje" (spec 030); before that
   * Pravila stands in for it.
   */
  function preselect(ready: boolean) {
    if (!table.levelPicked) table.level = chosenLevel.value || 'net'
    if (!ready && table.level === 'net') table.level = 'rules'
  }

  function pick(id: Level) {
    if (!available(id)) return
    table.level = id
    table.levelPicked = true
  }

  /** A step also picks the level Agent. */
  function pickStep(step: Step) {
    if (!netReady.value) return
    netTemperature.value = step.temperature_hundredths
    pick('net')
  }

  const stepPressed = (step: Step) => table.level === 'net' && chosen.value === step

  return { temperature, netReady, available, preselect, pick, pickStep, stepPressed }
}
