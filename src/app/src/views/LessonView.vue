<!-- A lesson (spec 028): the table plays a stored deal to a step, a card
     asks, and after the answer the deal goes on with the stored move. The
     look is that of the table in Play (SC-03). -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import DigitPad from '../components/lesson/DigitPad.vue'
import LessonCard from '../components/lesson/LessonCard.vue'
import LessonDots from '../components/lesson/LessonDots.vue'
import PlayedCards from '../components/lesson/PlayedCards.vue'
import ActionBar from '../components/table/ActionBar.vue'
import HandView from '../components/table/HandView.vue'
import SeatBox from '../components/table/SeatBox.vue'
import TrickArea from '../components/table/TrickArea.vue'
import CardFace from '../components/CardFace.vue'
import { answerText } from '../explain/banner'
import { label } from '../explain/clauses'
import { SLOT } from '../game/slots'
import { t, type Key } from '../i18n'
import { lessonOf, lessonText } from '../lib/lessons'
import { goBack } from '../lib/router'
import { useSettings } from '../lib/settings'
import { useGameStore } from '../stores/game'
import { useLessonStore } from '../stores/lesson'

const props = defineProps<{ id: string }>()

const game = useGameStore()
const lesson = useLessonStore()
const { confirmPlay } = useSettings()

const file = computed(() => lessonOf(props.id))
const say = (key: string) => lessonText(props.id, key)
const title = computed(() => say('naslov'))
const table = computed(() => lesson.table)
const view = computed(() => table.value?.view ?? null)

/** The first line of the shelf: the contract, the called king and the declarer. */
const contract = computed(() => {
  const v = view.value
  if (!v || v.contract === null) return t('table.contractNone')
  const parts = [t(`contract.${v.contract}` as Key)]
  if (v.calledKing !== null) parts.push(t(`king.${(v.calledKing - 29) / 8}` as Key))
  if (v.declarer !== null) parts.push(t('lesson.declarer', { who: t(`seat.${v.declarer}` as Key) }))
  return parts.join(' · ')
})

// Without the model there is no agent to answer: the lesson waits for it.
const modelState = computed(() => game.model.state)
watch(
  () => file.value && game.client && modelState.value === 'ready',
  (ready) => {
    if (ready) void lesson.start(file.value!)
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  if (game.client) lesson.leave()
})

const wait = computed(() => {
  if (!file.value) return t('lesson.unknown')
  return t(modelState.value === 'failed' ? 'lesson.noModel' : 'model.loading')
})

const step = computed(() => lesson.step)
const question = computed(() => (step.value ? say(`vprašanje ${step.value.n}`) : ''))
const sentence = computed(() => (step.value ? say(`odgovor ${step.value.n}`) : ''))
const point = computed(() => say('poanta'))
const lifted = ref<number | null>(null)
const lastTrick = ref(false)
/** The cards seen so far, to count from. */
const seen = ref(false)
watch(
  () => [lesson.phase, lesson.at],
  () => {
    if (lesson.phase !== 'answered') lifted.value = null
    lastTrick.value = false
    seen.value = false
  },
)

const move = computed(() => (lesson.answer?.ask === 'move' ? lesson.answer : null))
const number = computed(() => (lesson.answer?.ask === 'taroksOut' ? lesson.answer : null))
const feedback = computed(() => (move.value ? answerText(move.value.judgement, move.value.verdict) : ''))
/** D320: said when the deal goes on with another move than the learner's. */
const stored = computed(() => {
  const m = move.value
  return m && m.slot !== m.stored ? t('lesson.stored', { b: label(m.judgement.explanation, m.stored) }) : ''
})
/** After the answer the agent's move is marked on the table. */
const marks = computed(() => move.value?.judgement.steps.map((s) => s.choice) ?? [])
const counted = computed(() => {
  const n = number.value
  if (!n) return ''
  return n.own === n.out ? t('lesson.right', { n: n.out }) : t('lesson.wrong', { n: n.out, own: n.own })
})

function tap(card: number) {
  const slot = SLOT.play(card)
  if (!lesson.canAct || !table.value!.legal.includes(slot)) return
  if (!confirmPlay.value || lifted.value === card) answer([slot])
  else lifted.value = card
}
function answer(slots: number[]) {
  void lesson.play(slots[0])
}
const next = () => lesson.next(file.value!)
const again = () => lesson.start(file.value!)
const back = () => goBack('learn')
const nextWord = computed(() => t(lesson.at === lesson.steps.length - 1 ? 'lesson.end' : 'lesson.next'))
const lastCards = computed(() => view.value?.tricks[view.value.tricks.length - 1] ?? null)
</script>

<template>
  <div v-if="!file || modelState !== 'ready'">
    <PageBar :title="title || t('lesson.badge')" />
    <main class="column page" data-test="page">
      <p class="notice" data-test="lesson-wait">{{ wait }}</p>
      <button v-if="file && modelState === 'failed'" type="button" class="btn btn-primary retry" data-test="lesson-retry" @click="game.loadModel()">
        {{ t('lesson.retry') }}
      </button>
    </main>
  </div>
  <div v-else class="table" data-test="lesson">
    <header class="status on-navy">
      <button type="button" class="icon" data-test="back" :aria-label="t('nav.back')" @click="back">←</button>
      <h1 class="title" data-test="lesson-title">{{ title }}</h1>
      <LessonDots v-if="lesson.steps.length" :at="lesson.at + 1" :all="lesson.steps.length" :done="lesson.phase === 'done'" />
    </header>

    <div class="felt" data-test="page">
      <div v-if="view && table" class="board on-navy">
        <div class="seat-top"><SeatBox :seat="2" :view="view" level="net" /></div>
        <div class="middle">
          <SeatBox :seat="1" :view="view" level="net" />
          <TrickArea :view="view" :pause="lesson.pause" :legal="table.legal" :can-act="lesson.canAct" :marks="marks" @packet="(s) => answer([s])" />
          <SeatBox :seat="3" :view="view" level="net" />
        </div>

        <div class="shelf">
          <p class="strip" data-test="lesson-contract">{{ contract }}</p>
          <LessonCard v-if="lesson.phase === 'ask' && step" :key="`ask-${step.n}`" name="question">
            <p>{{ question }}</p>
            <template v-if="step.ask === 'taroksOut'">
              <button type="button" class="seen" data-test="lesson-seen" @click="seen = true">{{ t('lesson.seen') }}</button>
              <DigitPad @number="lesson.count" />
            </template>
          </LessonCard>
          <LessonCard v-else-if="lesson.phase === 'answered' && step" :key="`answer-${step.n}`" name="answer">
            <p v-if="number" data-test="lesson-count">{{ counted }}</p>
            <p v-if="number" class="soft">{{ t('lesson.count', { hand: number.hand, played: number.played, other: number.other }) }}</p>
            <p v-if="move" data-test="lesson-agent">{{ feedback }}</p>
            <p data-test="lesson-sentence">{{ sentence }}</p>
            <p v-if="stored" class="soft" data-test="lesson-stored">{{ stored }}</p>
            <button type="button" class="btn btn-primary" data-test="lesson-next" @click="next">{{ nextWord }}</button>
          </LessonCard>
          <LessonCard v-else-if="lesson.phase === 'done'" key="done" name="point">
            <p>{{ point }}</p>
            <button type="button" class="btn btn-primary" data-test="lesson-back" @click="back">{{ t('lesson.back') }}</button>
            <button type="button" class="btn btn-secondary" data-test="lesson-again" @click="again">{{ t('lesson.restart') }}</button>
          </LessonCard>
          <p v-else-if="lesson.phase === 'playing'" class="strip" data-test="lesson-playing">{{ t('lesson.playing') }}</p>

          <HandView
            :hand="view.hand"
            :mode="view.phase === 'play' && (lesson.canAct || move) ? 'play' : 'none'"
            :legal="table.legal"
            :can-act="lesson.canAct"
            :lifted="lifted"
            :tray="[]"
            :marks="marks"
            @tap="tap"
          />
        </div>
      </div>

      <div v-if="lesson.phase === 'failed'" class="foot">
        <p class="notice" role="alert" data-test="lesson-failed">{{ t('lesson.failed') }}</p>
        <button type="button" class="btn btn-primary" @click="again">{{ t('lesson.restart') }}</button>
      </div>
      <div v-else-if="lesson.phase === 'playing' && !lesson.skip" class="foot">
        <button type="button" class="btn btn-secondary" data-test="lesson-skip" @click="lesson.skip = true">{{ t('lesson.skip') }}</button>
      </div>
      <ActionBar
        v-else-if="view && table && lesson.phase === 'ask' && step?.ask === 'move'"
        :view="view"
        :legal="table.legal"
        :can-act="lesson.canAct"
        :confirm-play="confirmPlay"
        :lifted="lifted"
        :tray="[]"
        :said="false"
        @act="answer"
        @play="lifted !== null && answer([SLOT.play(lifted)])"
        @last-trick="lastTrick = true"
      />
    </div>

    <PlayedCards v-if="seen && view" :view="view" @close="seen = false" />
    <div v-if="lastTrick && lastCards" class="sheet" data-test="last-trick-sheet" @click="lastTrick = false">
      <h2>{{ t('table.lastTrick') }}</h2>
      <div class="last">
        <div v-for="(c, k) in lastCards.cards" :key="c" class="last-card" :class="{ win: (lastCards.leader + k) % 4 === lastCards.winner }">
          <CardFace :card="c" />
          <span>{{ t(`seat.${(lastCards.leader + k) % 4}` as Key) }}</span>
        </div>
      </div>
      <button type="button" class="btn btn-secondary">{{ t('table.close') }}</button>
    </div>
  </div>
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

.retry {
  width: 100%;
  margin-top: 12px;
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

/* The table as in Play: a navy bar, the navy board, the actions on white. */
.table {
  position: relative;
  overflow-x: clip;
  max-width: var(--column);
  margin: 0 auto;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
}

.status {
  display: flex;
  align-items: center;
  gap: 4px;
  height: 52px;
  padding: 0 4px;
  background: var(--navy);
  color: var(--on-navy);
}

.icon {
  flex: none;
  width: var(--target);
  height: var(--target);
  border: 0;
  border-radius: var(--r-m);
  background: transparent;
  color: var(--on-navy);
  font-size: var(--t-l);
  cursor: pointer;
}

.icon:hover {
  background: var(--navy-up);
}

.title {
  flex: 1;
  min-width: 0;
  font-size: var(--t-m);
  font-weight: 700;
}

.felt {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  padding-top: 8px;
}

.board {
  margin: 0 6px;
  border-radius: var(--r-l);
  background: var(--navy);
  color: var(--on-navy);
}

.seat-top {
  display: flex;
  justify-content: center;
  padding-top: 8px;
}

.middle {
  display: grid;
  grid-template-columns: 82px minmax(0, 1fr) 82px;
  align-items: center;
  gap: 4px;
  padding: 0 6px;
}

.shelf {
  margin-top: 8px;
  border-top: 1px solid var(--navy-up);
}

.strip {
  margin: 0;
  padding: 8px 10px 0;
  font-size: var(--t-s);
  color: var(--on-navy-soft);
}

.foot {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 6px 16px;
}

/* The last trick floats over the page: white, a shadow, no border. */
.sheet {
  position: fixed;
  inset: auto 0 0 0;
  z-index: 30;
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

.sheet h2 {
  font-size: var(--t-l);
}

.last {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
}

.last-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.last-card.win {
  color: var(--text);
  font-weight: 700;
}

.last-card.win :deep(.card-face) {
  outline: 3px solid var(--navy);
  outline-offset: 2px;
}
</style>
