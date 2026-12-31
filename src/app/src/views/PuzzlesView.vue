<!-- "Uganke" (spec 051, criteria 1 to 4): the learner's own mistakes, asked
     again at the table of a lesson, from what was known then. -->
<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import LessonBoard from '../components/lesson/LessonBoard.vue'
import LessonCard from '../components/lesson/LessonCard.vue'
import PlayedCards from '../components/lesson/PlayedCards.vue'
import ExplainPanel from '../components/table/ExplainPanel.vue'
import { answerText } from '../explain/banner'
import { label } from '../explain/clauses'
import { gradeWord } from '../explain/grades'
import { useStudy } from '../explain/useStudy'
import { useWhatIf } from '../explain/useReview'
import { t, type Key } from '../i18n'
import { SLOT } from '../game/slots'
import { goBack } from '../lib/router'
import { sharedOfRecord } from '../lib/single'
import { useGameStore } from '../stores/game'
import { usePuzzleStore } from '../stores/puzzle'

const game = useGameStore()
const store = usePuzzleStore()
const { deals, puzzles, left } = useStudy()

const ready = computed(() => !!game.client && game.model.state === 'ready')
// The first open one, once there is one; the one on the table stays there.
watch(
  () => (ready.value && !store.puzzle ? puzzles.value[0] : undefined),
  (next) => {
    if (next) void store.open(next)
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  if (game.client) store.leave()
})

const wait = computed(() => {
  if (game.model.state !== 'ready') return t(game.model.state === 'failed' ? 'puzzles.noModel' : 'model.loading')
  if (deals.value === null) return t('reviews.loading')
  return left.value ? t('puzzles.wait') : ''
})

const view = computed(() => store.table?.view ?? null)
/** Asked as at a real table: "Kaj bi rekel?", "Katero karto bi igral?" */
const question = computed(() => {
  const v = view.value
  if (!v) return ''
  return t(`adviser.own.${v.phase}` as Key, { n: v.phase === 'discard' ? (v.packetSize ?? 0) : v.tricks.length + 1 })
})
const stage = computed(() => (store.answer ? 'answered' : store.table && !store.failed ? 'ask' : 'idle'))
const marks = computed(() => {
  const j = store.answer?.judgement
  return j ? (j.ownSet?.map(SLOT.discard) ?? [j.explanation.choice]) : []
})

const feedback = computed(() => (store.answer ? answerText(store.answer.judgement, store.answer.verdict) : ''))
const outcome = computed(() => t(store.answer?.solved ? 'puzzles.solved' : 'puzzles.notYet'))
/** The move of that day and its grade (criterion 3). */
const then = computed(() => {
  const a = store.answer
  if (!a) return ''
  const { slots, grade, rare } = store.puzzle!.grade
  return t('puzzles.then', {
    b: [...slots].sort((x, y) => x - y).map((s) => label(a.judgement.explanation, s)).join(', '),
    grade: gradeWord({ kind: 'other', grade, rare, gap: 0, points: null }),
  })
})

/** "Odprti berač" is offered under the rules of that deal (S6). */
const extraContracts = computed(() => sharedOfRecord(store.puzzle?.deal.record ?? '')?.rules.S6 === 'a')

/** The bids and the cards so far: of this question only. */
const seen = ref(false)
watch(
  () => [store.puzzle?.key, store.answer],
  () => (seen.value = false),
)

const whyOpen = ref(false)
const own = computed(() => store.answer?.judgement.steps.map((s) => s.slot))
const numbers = (choice: number, wanted?: number) => game.whyRecord(store.puzzle!.deal.record, store.puzzle!.grade.decision, choice, wanted)
async function closeWhy() {
  whyOpen.value = false
  await nextTick()
  document.querySelector<HTMLElement>('[data-test=puzzle-why]')?.focus()
}

const { playable, refused, playFrom } = useWhatIf(
  computed(() => (store.answer ? { record: store.puzzle!.deal.record, decision: store.puzzle!.grade.decision } : null)),
  () => store.puzzle?.deal ?? null,
)

function next() {
  whyOpen.value = false
  store.clear()
}
const back = () => goBack('learn')
</script>

<template>
  <div v-if="!store.puzzle || (!store.table && !store.failed)">
    <PageBar :title="t('puzzles.title')" />
    <main class="column page" data-test="page">
      <p v-if="wait" class="notice" role="status" data-test="puzzles-wait">{{ wait }}</p>
      <p v-else-if="!store.puzzle" class="notice" role="status" data-test="puzzles-none">{{ t('puzzles.none') }}</p>
    </main>
  </div>
  <template v-else>
    <LessonBoard
      :title="t('puzzles.title')"
      :table="store.table"
      :can-act="store.canAct"
      :stage="stage"
      :level="store.puzzle.deal.level"
      :marks="marks"
      :extra-contracts="extraContracts"
      :turn="store.puzzle.key"
      @act="store.play"
      @back="back"
    >
      <template #head>
        <span class="count" data-test="puzzles-open">{{ t('puzzles.open', { n: puzzles.length }) }}</span>
      </template>

      <LessonCard v-if="stage === 'ask'" key="ask" name="question">
        <p>{{ question }}</p>
        <button type="button" class="seen" data-test="puzzle-seen" @click="seen = true">{{ t('puzzles.seen') }}</button>
      </LessonCard>
      <LessonCard v-else-if="store.answer" key="answer" name="answer">
        <p class="outcome" data-test="puzzle-verdict">{{ outcome }}</p>
        <p data-test="puzzle-agent">{{ feedback }}</p>
        <p class="soft" data-test="puzzle-then">{{ then }}</p>
        <div class="more">
          <button type="button" class="btn btn-secondary" data-test="puzzle-why" @click="whyOpen = true">{{ t('explain.why') }}</button>
          <button v-if="playable" type="button" class="btn btn-secondary" data-test="play-from" @click="playFrom">{{ t('whatIf.from') }}</button>
        </div>
        <p v-if="refused" class="soft" role="status" data-test="play-refused">{{ t('single.refused') }}</p>
        <button type="button" class="btn btn-primary" data-test="puzzle-next" @click="next">{{ t('puzzles.next') }}</button>
      </LessonCard>

      <template #foot>
        <div v-if="store.failed" class="foot">
          <p class="notice" role="alert" data-test="puzzle-failed">{{ t('puzzles.failed') }}</p>
          <button type="button" class="btn btn-primary" data-test="puzzle-next" @click="next">{{ t('puzzles.next') }}</button>
        </div>
      </template>
    </LessonBoard>
    <PlayedCards v-if="seen && view" :view="view" said @close="seen = false" />
    <ExplainPanel
      v-if="whyOpen && store.answer"
      mode="review"
      status="ready"
      :explanation="store.answer.judgement.explanation"
      :signals="game.signals"
      :own="own"
      :why="numbers"
      @close="closeWhy"
    />
  </template>
</template>

<style scoped>
.page {
  padding-top: 16px;
}

.notice {
  margin: 0;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}

.count {
  padding: 0 8px;
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}

/* A quiet link in the question's card. */
.seen {
  align-self: flex-start;
  min-height: var(--target);
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--text);
  font: inherit;
  font-weight: 700;
  text-decoration: underline;
  text-underline-offset: 3px;
  cursor: pointer;
}

.outcome {
  font-weight: 700;
}

.more {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
  gap: 8px;
}

.foot {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 6px 16px;
}
</style>
