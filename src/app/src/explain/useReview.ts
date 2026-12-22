// What a deal's review needs from the model: "Zakaj?" at a decision (spec
// 025, criterion 22) and the grades of the user's decisions (spec 026,
// criterion 24: computed from the record, kept only in this page).
import { computed, ref, watch, type Ref } from 'vue'
import type { Explanation } from '../engine/types'
import { useGameStore } from '../stores/game'
import { dealGrades, type DealGrades } from './judge'

/** The grades already computed in this page, by record. */
const known = new Map<string, DealGrades>()
const KNOWN = 200

export async function gradesOf(record: string): Promise<DealGrades> {
  const old = known.get(record)
  if (old) return old
  const grades = dealGrades(await useGameStore().judgeRecord(record))
  if (known.size >= KNOWN) known.delete(known.keys().next().value!)
  known.set(record, grades)
  return grades
}

export function useGrades(record: Ref<string | null>) {
  const status = ref<'loading' | 'ready' | 'failed'>('loading')
  const grades = ref<DealGrades | null>(null)
  watch(
    record,
    async (r) => {
      grades.value = null
      status.value = 'loading'
      if (!r) return
      let next: DealGrades | null = null
      try {
        next = await gradesOf(r)
      } catch (err) {
        console.warn(err)
      }
      if (record.value !== r) return
      grades.value = next
      status.value = next ? 'ready' : 'failed'
    },
    { immediate: true },
  )
  return { status, grades }
}

export function useWhy(grades: () => DealGrades | null) {
  const game = useGameStore()
  const why = ref<{ decision: number; status: 'loading' | 'ready' | 'failed'; explanation: Explanation | null } | null>(null)
  /** The record the panel was opened on. */
  let of = ''
  let from: HTMLElement | null = null
  /** The user's own move there, to mark next to the agent's. */
  const own = computed(() => {
    const at = why.value?.decision ?? -1
    // A discard is one grade over several decisions, one per card.
    return grades()
      ?.list.find((g) => at >= g.decision && at < g.decision + g.judgement.steps.length)
      ?.judgement.steps.map((s) => s.slot)
  })
  async function ask(record: string, decision: number) {
    from = document.activeElement as HTMLElement | null
    of = record
    why.value = { decision, status: 'loading', explanation: null }
    const mine = why.value
    let next: typeof why.value
    try {
      next = { decision, status: 'ready', explanation: await game.explainRecord(record, decision) }
    } catch (err) {
      console.warn(err)
      next = { decision, status: 'failed', explanation: null }
    }
    if (why.value === mine) why.value = next
  }
  function close() {
    why.value = null
    from?.focus()
  }
  /** The numbers of spec 027 for the decision the panel shows. */
  const numbers = (choice: number, wanted?: number) => game.whyRecord(of, why.value!.decision, choice, wanted)
  return { why, own, ask, close, numbers }
}
