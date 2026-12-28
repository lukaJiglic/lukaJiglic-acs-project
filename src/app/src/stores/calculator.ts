// "Računalo" (spec 052): the form, the names, the radelci and the evening's
// record, kept in localStorage so that a reload loses nothing.
import { useStorage } from '@vueuse/core'
import { defineStore } from 'pinia'
import { computed } from 'vue'
import type { CalculatorAnswer, CalculatorSheet, DealResult } from '../engine/types'
import { freshForm, sheetOf, totalsOf, withChoice, type BonusForm, type BonusName, type CalculatorForm, type CalculatorRow } from '../lib/calculator'
import { useGameStore } from './game'
import { useRulesStore } from './rules'

export const CALCULATOR_KEY = 'tarok.calculator'
/** Raised when the shape below changes: an older one is not read. */
const VERSION = 1
/** More than anybody has at a table. */
export const MOST_RADELCI = 9

interface Kept {
  v: number
  /** The names of the seats 1 to 3; empty ones keep the seat's own. */
  names: string[]
  radelci: number[]
  form: CalculatorForm
  rows: CalculatorRow[]
}

const fresh = (): Kept => ({ v: VERSION, names: ['', '', ''], radelci: [0, 0, 0, 0], form: freshForm(), rows: [] })

/** What this device holds may be of an older version or damaged. */
function isWhole(k: Kept | null): boolean {
  const lists = [k?.names, k?.radelci, k?.rows, k?.form?.klop]
  return k?.v === VERSION && lists.every(Array.isArray) && !!k.form.bonuses && k.names.length === 3 && k.radelci.length === 4
}

export const useCalculatorStore = defineStore('calculator', () => {
  const stored = useStorage<Kept>(CALCULATOR_KEY, fresh(), localStorage, { flush: 'sync' })
  if (!isWhole(stored.value)) stored.value = fresh()
  const game = useGameStore()
  const rules = useRulesStore()

  const names = computed(() => stored.value.names)
  const radelci = computed(() => stored.value.radelci)
  const form = computed(() => stored.value.form)
  const rows = computed(() => stored.value.rows)
  const totals = computed(() => totalsOf(rows.value))
  const filled = computed(() => sheetOf(form.value, rules.values, radelci.value))

  const keep = (change: Partial<Kept>) => (stored.value = { ...stored.value, ...change })
  const put = <T>(list: readonly T[], at: number, value: T) => list.map((x, k) => (k === at ? value : x))

  function choose(choice: Partial<CalculatorForm>) {
    keep({ form: withChoice(form.value, choice) })
  }
  function chooseBonus(name: BonusName, change: Partial<BonusForm>) {
    const bonus = { ...form.value.bonuses[name], ...change }
    // A bonus nobody announced has no kontra.
    if (bonus.by === null) bonus.kontra = 0
    choose({ bonuses: { ...form.value.bonuses, [name]: bonus } })
  }
  const setKlop = (seat: number, points: number | null) => choose({ klop: put(form.value.klop, seat, points) })
  const setName = (seat: number, name: string) => keep({ names: put(names.value, seat - 1, name) })
  const setRadelci = (seat: number, n: number) => keep({ radelci: put(radelci.value, seat, Math.max(0, n > MOST_RADELCI ? Math.min(n, radelci.value[seat]) : n)) })

  /** What each seat writes for a sheet, or what of it cannot be. */
  const reckon = (sheet: CalculatorSheet) => game.request<CalculatorAnswer>({ kind: 'calculate', sheet })

  /** "Nova igra": the names, the rules and the radelci stay (criterion 7). */
  const clear = () => keep({ form: freshForm() })
  /** "Dodaj v zapis": the deal is a row, the radelci are those after it. */
  function add(result: DealResult) {
    if (result.contract === null) return
    const row: CalculatorRow = { contract: result.contract, declarer: result.declarer, entries: [...result.entries], before: [...result.radelciBefore] }
    keep({ rows: [...rows.value, row], radelci: [...result.radelciAfter], form: freshForm() })
  }
  /** Takes the last row back, with its radelci. */
  function undo() {
    const last = rows.value.at(-1)
    if (last) keep({ rows: rows.value.slice(0, -1), radelci: last.before })
  }
  /** The evening is over: no rows and no radelci; the names stay. */
  const wipe = () => keep({ rows: [], radelci: [0, 0, 0, 0] })

  return { names, radelci, form, rows, totals, filled, choose, chooseBonus, setKlop, setName, setRadelci, reckon, clear, add, undo, wipe }
})
