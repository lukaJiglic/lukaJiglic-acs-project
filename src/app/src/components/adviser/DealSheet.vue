<!-- A-8 (spec 029, criteria 13 to 15): the score and the review of the deal
     just entered, the evening's table, "Nova igra" and "Končaj sejo". A deal
     of the table opens its review. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import ExplainPanel from '../table/ExplainPanel.vue'
import ResultView from '../table/ResultView.vue'
import SessionTable from '../table/SessionTable.vue'
import { useGrades, useWhy } from '../../explain/useReview'
import { t } from '../../i18n'
import { useAdviserStore } from '../../stores/adviser'
import { useGameStore, type ReviewOutcome } from '../../stores/game'

defineProps<{ closable: boolean }>()
const emit = defineEmits<{ close: []; end: []; home: [] }>()

const adviser = useAdviserStore()
const game = useGameStore()
const live = computed(() => adviser.live!)
const over = computed(() => live.value.turn.kind === 'over')

/** The table of the evening, the deal just finished included. */
const info = computed(() => {
  const { rows, result, deal, totals, ended, radelci } = live.value
  const open = result && { deal, entries: result.entries, radelciAfter: result.radelciAfter, contract: result.contract, declarer: result.declarer }
  return { rows: open ? [...rows, open] : rows, totals, ended, radelci: result ? result.radelciAfter : radelci }
})

/** The deal shown: one opened in the table, else the one just finished. */
const opened = ref<number | null>(null)
const shown = computed(() => opened.value ?? (over.value ? live.value.deal : null))
watch(() => live.value.deal, () => (opened.value = null))

const outcome = ref<ReviewOutcome | null>(null)
const review = computed(() => (outcome.value?.kind === 'review' ? outcome.value.review : null))
const result = computed(() => review.value?.result ?? (opened.value === null ? live.value.result : null))
const status = computed(() => {
  const kind = outcome.value?.kind
  return review.value ? 'ready' : kind === 'review' || !kind ? 'loading' : kind
})
const explainable = computed(() => game.model.state !== 'failed')
const { status: gradeStatus, grades } = useGrades(computed(() => review.value?.result.record ?? null))
const { why, own, ask, close, numbers } = useWhy(() => grades.value)

watch(
  shown,
  async (deal) => {
    outcome.value = null
    why.value = null
    if (deal === null) return
    let next: ReviewOutcome
    try {
      next = await adviser.review(deal)
    } catch (err) {
      console.warn(err)
      next = { kind: 'failed' }
    }
    if (shown.value === deal) outcome.value = next
  },
  { immediate: true },
)
</script>

<template>
  <div class="sheet" data-test="deal-sheet">
    <h2 v-if="opened !== null">{{ t('review.title', { n: opened }) }}</h2>
    <ResultView
      v-if="result"
      :result="result"
      :review="review"
      :status="status"
      :tricks-played="review?.tricks.length ?? live.view?.tricks.length ?? 12"
      :explainable="explainable"
      :grade-status="explainable ? gradeStatus : undefined"
      :grades="grades"
      @why="(k) => ask(result!.record, k)"
    />
    <button v-if="opened !== null" type="button" class="btn btn-secondary" data-test="opened-close" @click="opened = null">{{ t('table.close') }}</button>

    <h2>{{ t('session.title') }}</h2>
    <SessionTable :info="info" @open="(deal) => (opened = deal)" />
    <div class="actions">
      <button v-if="live.ended" type="button" class="btn btn-primary" data-test="go-home" @click="emit('home')">{{ t('session.home') }}</button>
      <template v-else>
        <button v-if="over" type="button" class="btn btn-primary" data-test="next-deal" :disabled="adviser.busy" @click="adviser.next()">{{ t('adviser.next') }}</button>
        <button type="button" class="btn btn-secondary" data-test="end-session" @click="emit('end')">{{ t('session.end') }}</button>
        <button v-if="over" type="button" class="btn btn-secondary" data-test="sheet-undo" :disabled="adviser.busy" @click="adviser.undo()">{{ t('adviser.undo') }}</button>
        <button v-if="closable" type="button" class="btn btn-secondary" data-test="sheet-close" @click="emit('close')">{{ t('table.close') }}</button>
      </template>
    </div>

    <ExplainPanel v-if="why" :key="why.decision" mode="review" :status="why.status" :explanation="why.explanation" :signals="game.signals" :own="own" :why="numbers" @close="close" />
  </div>
</template>

<style scoped>
.sheet {
  position: fixed;
  inset: auto 0 0;
  z-index: 30;
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: var(--column);
  max-height: 88dvh;
  margin: 0 auto;
  padding: 16px 16px 20px;
  overflow-y: auto;
  border-radius: var(--r-l) var(--r-l) 0 0;
  background: var(--ground);
  box-shadow: var(--shadow-float);
}

h2 {
  font-size: var(--t-l);
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.actions .btn {
  flex: 1 1 auto;
}
</style>
