<!-- "Vadba licitiranja" (spec 051, criteria 5 to 8): ten hands, one bid
     each, and the agent's word on it. -->
<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import LessonBoard from '../components/lesson/LessonBoard.vue'
import LessonCard from '../components/lesson/LessonCard.vue'
import ExplainPanel from '../components/table/ExplainPanel.vue'
import { answerText } from '../explain/banner'
import { label, ownMove, percent } from '../explain/clauses'
import { gradeWord } from '../explain/grades'
import { RARE } from '../explain/judge'
import { t } from '../i18n'
import { goBack } from '../lib/router'
import { HANDS, useBiddingStore, useRounds, type BidAnswer } from '../stores/bidding'
import { useGameStore } from '../stores/game'

/** The agent's bids shown, the most likely first. */
const SHARES = 3
/** Earlier rounds shown at the end. */
const BEFORE = 5

const game = useGameStore()
const store = useBiddingStore()
const rounds = useRounds()

watch(
  () => !!game.client && game.model.state === 'ready',
  (ready) => {
    if (ready) void store.start()
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  if (game.client) store.leave()
})

const wait = computed(() => t(game.model.state === 'failed' ? 'bidding.noModel' : 'model.loading'))
/** The hand on the page: the one asked, or the one looked at. */
const table = computed(() => store.shown?.table ?? store.table)
const stage = computed(() => (store.shown ? 'answered' : store.phase === 'ask' ? 'ask' : 'idle'))
const count = computed(() => t('bidding.count', { n: (store.phase === 'look' ? store.lookedAt : store.at) + 1, all: HANDS }))
const feedback = computed(() => (store.shown ? answerText(store.shown.judgement, store.shown.verdict) : ''))
const grade = computed(() => (store.shown ? t('bidding.grade', { grade: gradeWord(store.shown.verdict) }) : ''))
const shares = computed(() => {
  const e = store.shown?.judgement.explanation
  if (!e) return []
  return [...e.actions]
    .filter((a) => a.pi >= RARE || a.slot === e.choice)
    .sort((a, b) => b.pi - a.pi)
    .slice(0, SHARES)
    .map((a) => ({ slot: a.slot, name: label(e, a.slot), share: percent(a.pi) }))
})
const nextWord = computed(() => t(store.phase === 'look' ? 'bidding.toEnd' : store.at + 1 === HANDS ? 'bidding.finish' : 'bidding.next'))

const result = computed(() => t('bidding.result', { n: store.good, all: HANDS }))
const row = (hand: number, a: BidAnswer) =>
  t('bidding.row', { n: hand, own: ownMove(a.judgement), agent: label(a.judgement.explanation, a.judgement.explanation.choice) })
/** The rounds before this one, the latest first. */
const before = computed(() => rounds.value.slice(0, -1).slice(-BEFORE).reverse().map((r) => r.good).join(', '))

/** The end takes the focus: the button that had it is gone. */
const end = ref<HTMLElement | null>(null)
watch(end, (el) => el?.focus())

const whyOpen = ref(false)
const own = computed(() => store.shown?.judgement.steps.map((s) => s.slot))
async function closeWhy() {
  whyOpen.value = false
  await nextTick()
  document.querySelector<HTMLElement>('[data-test=bid-why]')?.focus()
}
function next() {
  whyOpen.value = false
  void store.next()
}
const back = () => goBack('learn')
</script>

<template>
  <div v-if="game.model.state !== 'ready' || store.phase === 'end' || !table">
    <PageBar :title="t('bidding.title')" />
    <main class="column page" data-test="page">
      <p v-if="game.model.state !== 'ready'" class="notice" role="status" data-test="bidding-wait">{{ wait }}</p>
      <template v-else-if="store.phase === 'end'">
        <h2 ref="end" tabindex="-1" data-test="bid-result">{{ result }}</h2>
        <p class="soft">{{ t('bidding.counted') }}</p>
        <section v-if="store.others.length" class="others">
          <h3>{{ t('bidding.others') }}</h3>
          <button v-for="o in store.others" :key="o.hand" type="button" class="row" data-test="bid-other" @click="store.look(o.hand - 1)">
            {{ row(o.hand, o.answer) }}
          </button>
        </section>
        <p v-if="before" class="soft num" data-test="bid-before">{{ t('bidding.before', { list: before }) }}</p>
        <button type="button" class="btn btn-primary" data-test="bid-again" @click="store.start()">{{ t('bidding.again') }}</button>
        <button type="button" class="btn btn-secondary" data-test="bid-back" @click="back">{{ t('lesson.back') }}</button>
      </template>
      <template v-else-if="store.phase === 'failed'">
        <p class="notice" role="alert" data-test="bidding-failed">{{ t('bidding.failed') }}</p>
        <button type="button" class="btn btn-primary" @click="store.start()">{{ t('bidding.again') }}</button>
      </template>
    </main>
  </div>
  <template v-else>
    <LessonBoard
      :title="t('bidding.title')"
      :table="table"
      :can-act="store.canAct"
      :stage="stage"
      level="net"
      :turn="store.at"
      @act="(slots) => store.bid(slots[0])"
      @back="back"
    >
      <template #head>
        <span class="count" data-test="bid-count">{{ count }}</span>
      </template>

      <LessonCard v-if="stage === 'ask'" :key="`ask-${store.at}`" name="question">
        <p>{{ t('adviser.own.bidding') }}</p>
      </LessonCard>
      <LessonCard v-else-if="store.shown" key="answer" name="answer">
        <p data-test="bid-agent">{{ feedback }}</p>
        <p data-test="bid-grade">{{ grade }}</p>
        <dl class="shares">
          <div v-for="s in shares" :key="s.slot" data-test="bid-share">
            <dt>{{ s.name }}</dt>
            <dd class="num">{{ s.share }}</dd>
          </div>
        </dl>
        <button type="button" class="btn btn-secondary" data-test="bid-why" @click="whyOpen = true">{{ t('explain.why') }}</button>
        <button type="button" class="btn btn-primary" data-test="bid-next" @click="next">{{ nextWord }}</button>
      </LessonCard>

      <template #foot>
        <div v-if="store.phase === 'failed'" class="foot">
          <p class="notice" role="alert" data-test="bidding-failed">{{ t('bidding.failed') }}</p>
          <button type="button" class="btn btn-primary" @click="store.start()">{{ t('bidding.again') }}</button>
        </div>
      </template>
    </LessonBoard>
    <ExplainPanel
      v-if="whyOpen && store.shown"
      mode="review"
      status="ready"
      :explanation="store.shown.judgement.explanation"
      :signals="game.signals"
      :own="own"
      :why="store.why"
      @close="closeWhy"
    />
  </template>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 16px;
  padding-bottom: 32px;
}

.notice {
  margin: 0;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}

h2 {
  font-size: var(--t-xl);
}

/* It takes the focus for a screen reader; it is no control. */
h2:focus {
  outline: none;
}

h3 {
  padding: 8px 4px 4px;
  font-size: var(--t-m);
}

.soft {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.others {
  display: flex;
  flex-direction: column;
}

.row {
  min-height: var(--button);
  padding: 8px 4px;
  border: 0;
  border-bottom: 1px solid var(--line);
  background: none;
  text-align: left;
  cursor: pointer;
}

.row:hover {
  background: var(--tint);
}

.row::after {
  content: ' ›';
}

.count {
  padding: 0 8px;
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}

/* The agent's bids and how often it says each. */
.shares {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 16px;
  margin: 0;
  font-size: var(--t-s);
}

.shares div {
  display: flex;
  gap: 6px;
}

.shares dd {
  margin: 0;
  font-weight: 700;
}

.foot {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 6px 16px;
}
</style>
