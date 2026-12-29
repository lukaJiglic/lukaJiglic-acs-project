// The stored deals and their grades for "Učenje", "Uganke" and "Napredek"
// (spec 051). Opening one of them lets the grades that are missing be computed.
import { computed, onMounted, ref } from 'vue'
import { storedDeals, type StoredDeal } from '../lib/deals'
import { progressOf, puzzlesOf } from '../lib/study'
import { keptRecords, useGameStore } from '../stores/game'
import { useGradesStore } from '../stores/grades'
import { usePuzzleMarks } from '../stores/puzzle'

export function useStudy() {
  const game = useGameStore()
  const grades = useGradesStore()
  const { marks } = usePuzzleMarks()
  /** Newest first; null until they are read. */
  const deals = ref<StoredDeal[] | null>(null)
  onMounted(async () => {
    const { kept, current } = await keptRecords()
    deals.value = storedDeals(kept, current)
    await grades.want(deals.value)
  })
  const puzzles = computed(() => puzzlesOf(deals.value ?? [], grades.byId, marks.value))
  const progress = computed(() => progressOf(deals.value ?? [], grades.byId))
  /** Deals still to be graded, while the model can do it. */
  const left = computed(() => (game.model.state === 'failed' ? 0 : (deals.value ?? []).filter((d) => !(d.id in grades.byId)).length))
  /** Deals without grades, whatever the reason. */
  const ungraded = computed(() => (deals.value ?? []).filter((d) => !grades.byId[d.id]).length)
  return { deals, puzzles, progress, left, ungraded }
}
