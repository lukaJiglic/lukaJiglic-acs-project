<!-- SC-02 "Pregledi" (spec 026, criterion 23): the finished deals of the
     stored sessions, newest first, with the contract, the entry and the
     mistakes. A tap opens the review. -->
<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import ExplainPanel from '../components/table/ExplainPanel.vue'
import ResultView from '../components/table/ResultView.vue'
import type { DealGrades } from '../explain/judge'
import { gradesOf, useGrades, useWhatIf, useWhy } from '../explain/useReview'
import { signed, t, type Key } from '../i18n'
import { eveningDeals, storedDeals, type StoredDeal } from '../lib/deals'
import { dayText } from '../lib/single'
import { keptEvenings } from '../stores/adviser'
import { keptRecords, useGameStore, type ReviewOutcome } from '../stores/game'

/** Deals shown at first and with each "Pokaži starejše". */
const PAGE = 20

const game = useGameStore()
const deals = ref<StoredDeal[] | null>(null)
const shown = ref(PAGE)
const visible = computed(() => deals.value?.slice(0, shown.value) ?? [])
const explainable = computed(() => game.model.state !== 'failed')

/** The mistakes in the list, by the deal's id; null where they could not be computed. */
const graded = ref<Record<string, DealGrades | null>>({})
let left = false
let grading = false

/** One deal at a time, the newest first (criterion 24: nothing is stored). */
async function gradeVisible() {
  if (grading) return
  grading = true
  try {
    await game.modelSettled()
    for (;;) {
      const next = visible.value.find((d) => !(d.id in graded.value))
      if (!next || left || !explainable.value) return
      const found = await gradesOf(next.record).catch(() => null)
      graded.value = { ...graded.value, [next.id]: found }
    }
  } finally {
    grading = false
  }
}
watch(visible, gradeVisible)
onBeforeUnmount(() => (left = true))
onMounted(async () => {
  const { kept, current } = await keptRecords()
  // Sessions of play and evenings at a real table (spec 029), newest first.
  deals.value = [...storedDeals(kept, current), ...eveningDeals(await keptEvenings())].sort((a, b) => b.savedAt - a.savedAt)
})

const title = (d: StoredDeal) =>
  d.single ? t(`contract.${d.contract ?? 0}` as Key) : t('reviews.deal', { contract: t(`contract.${d.contract ?? 0}` as Key), n: d.deal })
const sessionName = (d: StoredDeal) => {
  if (d.entered) return t('adviser.evening', { n: d.session })
  if (d.single) return d.single.day ? `${t('mode.daily')} · ${dayText(d.single.day)}` : t('mode.shared')
  const name = d.session === 0 ? t('reviews.current') : t('reviews.session', { n: d.session })
  return d.coached ? `${name} · ${t('mode.coached')}` : name
}
function mistakes(d: StoredDeal): string {
  if (!explainable.value) return ''
  if (!(d.id in graded.value)) return t('reviews.grading')
  const g = graded.value[d.id]
  return g ? t('grade.mistakes', { n: g.mistakes, m: g.blunders }) : t('grade.failed')
}

// The review of one deal.
const open = ref<{ deal: StoredDeal; outcome: ReviewOutcome | null } | null>(null)
async function show(deal: StoredDeal) {
  open.value = { deal, outcome: null }
  let outcome: ReviewOutcome
  try {
    outcome = await game.review(deal.record)
  } catch (err) {
    console.warn(err)
    outcome = { kind: 'failed' }
  }
  if (open.value?.deal.id === deal.id) open.value = { deal, outcome }
}
const review = computed(() => (open.value?.outcome?.kind === 'review' ? open.value.outcome.review : null))
const { status: gradeStatus, grades } = useGrades(computed(() => (review.value ? open.value!.deal.record : null)))
const { why, own, ask, close, numbers } = useWhy(() => grades.value)
const { playable, refused, playFrom } = useWhatIf(why, () => open.value?.deal ?? null)
const statusText = computed(() => {
  const kind = open.value?.outcome?.kind
  return t(kind === 'unavailable' ? 'review.unavailable' : kind === 'failed' ? 'review.error' : 'review.loading')
})
function explain(decision: number) {
  if (open.value) void ask(open.value.deal.record, decision)
}
function closeDeal() {
  why.value = null
  open.value = null
}
</script>

<template>
  <div>
    <PageBar :title="t('learn.reviews.title')" />
    <main class="column page" data-test="page">
      <p v-if="!explainable" class="quiet" data-test="reviews-no-model">{{ t('reviews.noModel') }}</p>
      <p v-if="deals === null" class="quiet" role="status">{{ t('reviews.loading') }}</p>
      <p v-else-if="!deals.length" class="quiet" data-test="reviews-none">{{ t('reviews.none') }}</p>
      <ul v-else class="list">
        <li v-for="d in visible" :key="d.id">
          <button type="button" class="deal" data-test="review-row" @click="show(d)">
            <span class="title">{{ title(d) }}</span>
            <span class="entry num" :class="{ neg: d.entry < 0 }">{{ signed(d.entry) }}</span>
            <span class="line">{{ sessionName(d) }}</span>
            <span class="line" data-test="review-mistakes">{{ mistakes(d) }}</span>
          </button>
        </li>
      </ul>
      <button v-if="deals && deals.length > shown" type="button" class="btn btn-secondary" data-test="reviews-more" @click="shown += PAGE">
        {{ t('reviews.more') }}
      </button>
    </main>

    <div v-if="open" class="sheet" data-test="review-sheet">
      <h2>{{ title(open.deal) }}</h2>
      <ResultView
        v-if="review"
        :result="review.result"
        :review="review"
        status="ready"
        :tricks-played="review.tricks.length"
        :hints="open.deal.hints"
        :coached="open.deal.coached"
        :explainable="explainable"
        :grade-status="explainable ? gradeStatus : undefined"
        :grades="grades"
        @why="explain"
      />
      <p v-else class="quiet" data-test="review-sheet-status">{{ statusText }}</p>
      <button type="button" class="btn btn-secondary" data-test="review-sheet-close" @click="closeDeal">{{ t('table.close') }}</button>
    </div>

    <ExplainPanel
      v-if="why"
      :key="why.decision"
      mode="review"
      :status="why.status"
      :explanation="why.explanation"
      :signals="game.signals"
      :own="own"
      :why="numbers"
      :playable="playable"
      :refused="refused"
      @play="playFrom"
      @close="close"
    />
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 8px;
  padding-bottom: 32px;
}

.quiet {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.list {
  margin: 0;
  padding: 0;
  list-style: none;
}

.deal {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 2px 12px;
  width: 100%;
  padding: 12px 4px;
  border: 0;
  border-bottom: 1px solid var(--line);
  background: none;
  text-align: left;
  cursor: pointer;
}

.deal:hover {
  background: var(--tint);
}

.title {
  font-weight: 700;
}

.entry {
  font-weight: 700;
  text-align: right;
}

.line {
  grid-column: 1 / -1;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.sheet {
  position: fixed;
  inset: auto 0 0;
  z-index: 30;
  max-height: 92dvh;
  overflow-y: auto;
  max-width: var(--column);
  margin: 0 auto;
  padding: 16px 16px 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  border-radius: var(--r-l) var(--r-l) 0 0;
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

h2 {
  font-size: var(--t-l);
}
</style>
