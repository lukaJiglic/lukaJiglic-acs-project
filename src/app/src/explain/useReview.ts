// What a deal's review needs from the model: "Zakaj?" at a decision (spec
// 025, criterion 22) and the grades of the user's decisions (spec 026,
// criterion 24: computed from the record, kept only in this page).
import { computed, ref, watch, type Ref } from 'vue'
import type { Explanation } from '../engine/types'
import { useGameStore } from '../stores/game'
import { navigate } from '../lib/router'
import { whatIfDeal } from '../lib/single'
import type { Level } from '../stores/table'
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
  const why = ref<{ record: string; decision: number; status: 'loading' | 'ready' | 'failed'; explanation: Explanation | null } | null>(null)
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
    why.value = { record, decision, status: 'loading', explanation: null }
    const mine = why.value
    let next: typeof why.value
    try {
      next = { record, decision, status: 'ready', explanation: await game.explainRecord(record, decision) }
    } catch (err) {
      console.warn(err)
      next = { record, decision, status: 'failed', explanation: null }
    }
    if (why.value === mine) why.value = next
  }
  function close() {
    why.value = null
    from?.focus()
  }
  /** The numbers of spec 027 for the decision the panel shows. */
  const numbers = (choice: number, wanted?: number) => game.whyRecord(why.value!.record, why.value!.decision, choice, wanted)
  return { why, own, ask, close, numbers }
}

/** What "Igraj od tu" needs of the deal under review: its bots and the user's entry. */
export interface PlayedDeal {
  level: Level
  temperature: number
  entry: number
}

/**
 * "Igraj od tu" beside "Zakaj?" (spec 050, criteria 10 and 12): there at the
 * user's own decisions of a dealt game.
 */
export function useWhatIf(why: Ref<{ record: string; decision: number } | null>, played: () => PlayedDeal | null) {
  const game = useGameStore()
  const deal = computed(() => {
    const at = why.value
    const of = played()
    return at && of ? whatIfDeal(at.record, at.decision, of.level, of.temperature) : null
  })
  /** Said when the engine cannot replay the deal up to there. */
  const refused = ref(false)
  watch(why, () => (refused.value = false))
  /** True when the deal lies on the table and its page is open. */
  async function playFrom(): Promise<boolean> {
    const again = deal.value
    if (!again) return false
    if (await game.openSingle({ kind: 'whatIf', key: 'whatIf', again, before: played()!.entry }, again)) {
      navigate('whatIf')
      return true
    }
    // Said beside the button, and on no other page.
    game.notice = null
    refused.value = true
    return false
  }
  return { playable: computed(() => deal.value !== null), refused, playFrom }
}
