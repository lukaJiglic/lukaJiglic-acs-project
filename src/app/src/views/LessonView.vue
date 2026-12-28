<!-- A lesson (spec 028): the table plays a stored deal to a step, a card
     asks, and after the answer the deal goes on with the stored move. The
     look is that of the table in Play (SC-03). -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import DigitPad from '../components/lesson/DigitPad.vue'
import LessonBoard from '../components/lesson/LessonBoard.vue'
import LessonCard from '../components/lesson/LessonCard.vue'
import LessonDots from '../components/lesson/LessonDots.vue'
import PlayedCards from '../components/lesson/PlayedCards.vue'
import { answerText } from '../explain/banner'
import { label } from '../explain/clauses'
import { t } from '../i18n'
import { lessonOf, lessonText } from '../lib/lessons'
import { goBack } from '../lib/router'
import { useGameStore } from '../stores/game'
import { useLessonStore } from '../stores/lesson'

const props = defineProps<{ id: string }>()

const game = useGameStore()
const lesson = useLessonStore()

const file = computed(() => lessonOf(props.id))
const say = (key: string) => lessonText(props.id, key)
const title = computed(() => say('naslov'))
const table = computed(() => lesson.table)
const view = computed(() => table.value?.view ?? null)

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
/** The cards seen so far, to count from. */
const seen = ref(false)
watch(
  () => [lesson.phase, lesson.at],
  () => {
    seen.value = false
  },
)

const move = computed(() => (lesson.answer?.ask === 'move' ? lesson.answer : null))
const number = computed(() => (lesson.answer?.ask === 'taroksOut' ? lesson.answer : null))
const feedback = computed(() => (move.value ? answerText(move.value.judgement, move.value.verdict) : ''))
/** D320: said when the deal goes on with another move than the learner's. */
const stored = computed(() => {
  const m = move.value
  return m && m.stored !== null && m.slot !== m.stored ? t('lesson.stored', { b: label(m.judgement.explanation, m.stored) }) : ''
})
const stage = computed(() => (lesson.phase === 'ask' && step.value?.ask === 'move' ? 'ask' : move.value ? 'answered' : 'idle'))
/** Between a question and its answer the lifted card stays. */
const turn = computed(() => `${lesson.at}-${lesson.phase === 'answered' ? 'ask' : lesson.phase}`)
/** After the answer the agent's move is marked on the table. */
const marks = computed(() => move.value?.judgement.steps.map((s) => s.choice) ?? [])
const counted = computed(() => {
  const n = number.value
  if (!n) return ''
  return n.own === n.out ? t('lesson.right', { n: n.out }) : t('lesson.wrong', { n: n.out, own: n.own })
})

function answer(slots: number[]) {
  void lesson.play(slots[0])
}
const next = () => lesson.next(file.value!)
const again = () => lesson.start(file.value!)
const back = () => goBack('learn')
const nextWord = computed(() => t(lesson.at === lesson.steps.length - 1 ? 'lesson.end' : 'lesson.next'))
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
  <template v-else>
    <LessonBoard
      :title="title"
      :table="table"
      :can-act="lesson.canAct"
      :stage="stage"
      level="net"
      :marks="marks"
      :pause="lesson.pause"
      :turn="turn"
      @act="answer"
      @back="back"
    >
      <template #head>
        <LessonDots v-if="lesson.steps.length" :at="lesson.at + 1" :all="lesson.steps.length" :done="lesson.phase === 'done'" />
      </template>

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

      <template #foot>
        <div v-if="lesson.phase === 'failed'" class="foot">
          <p class="notice" role="alert" data-test="lesson-failed">{{ t('lesson.failed') }}</p>
          <button type="button" class="btn btn-primary" @click="again">{{ t('lesson.restart') }}</button>
        </div>
        <div v-else-if="lesson.phase === 'playing' && !lesson.skip" class="foot">
          <button type="button" class="btn btn-secondary" data-test="lesson-skip" @click="lesson.skip = true">{{ t('lesson.skip') }}</button>
        </div>
      </template>
    </LessonBoard>
    <PlayedCards v-if="seen && view" :view="view" @close="seen = false" />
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
</style>
