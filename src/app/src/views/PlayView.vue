<!-- SC-03 in Play mode: the setup sheet (criterion 33; SC-08, spec 022; the steps of Agent, spec 032), then the table. -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import StrictnessChoice from '../components/StrictnessChoice.vue'
import TableView from '../components/table/TableView.vue'
import { shownTemperature, stepLine, stepName, stepOf, STEPS, type Step } from '../game/strength'
import { t } from '../i18n'
import { dropSeed, navigate, openedHere, seed } from '../lib/router'
import { useSettings } from '../lib/settings'
import { useGameStore } from '../stores/game'
import { useRulesStore } from '../stores/rules'
import { useTableStore, type Level } from '../stores/table'

/** `coached`: the sheet of "Vodena igra" (spec 026, criterion 10). */
const props = defineProps<{ coached?: boolean }>()

const game = useGameStore()
const table = useTableStore()
const rules = useRulesStore()
const starting = ref(false)
const levels: {
  id: Level
  title: 'level.random' | 'level.rules' | 'level.net'
  text: 'level.random.text' | 'level.rules.text' | 'level.net.text'
}[] = [
  { id: 'random', title: 'level.random', text: 'level.random.text' },
  { id: 'rules', title: 'level.rules', text: 'level.rules.text' },
  { id: 'net', title: 'level.net', text: 'level.net.text' },
]
const { netTemperature, chosenLevel, strictness } = useSettings()

/** The step of the level Agent, kept in local storage; the strongest by default (D219). */
const chosen = computed(() => stepOf(netTemperature.value))
const shown = (step: Step) => t('level.net.shown', { t: shownTemperature(step) })

/** The trained level can be picked once its model is loaded (D64: "Začni" never waits). */
const netReady = computed(() => game.model.state === 'ready')
const available = (id: Level) => id !== 'net' || netReady.value
const netState = computed(() => t(game.model.state === 'failed' ? 'model.failed' : 'model.loading'))

// D188 B: the trained level is preselected once the model is loaded, unless
// the user picked another, here or on "Stopnje" (spec 030); before that
// Pravila stands in for it.
watch(
  netReady,
  (ready) => {
    if (!table.levelPicked) table.level = chosenLevel.value || 'net'
    if (!ready && table.level === 'net') table.level = 'rules'
  },
  { immediate: true },
)

function pick(id: Level) {
  if (!available(id)) return
  table.level = id
  table.levelPicked = true
}

/** A step also picks the level Agent. */
function pickStep(step: Step) {
  if (!netReady.value) return
  netTemperature.value = step.temperature_hundredths
  pick('net')
}

const stepPressed = (step: Step) => table.level === 'net' && chosen.value === step

// The session goes on after a return from Settings, after "Nadaljuj" on
// Home, and after a reload of the table (criteria 29, 49). The Igra tile
// opens the setup sheet.
const direct = openedHere()
game.sit()
/** The address asks for a new session with this seed (spec 030, criterion 4): the sheet shows. */
const seeded = computed(() => seed.value)
// The bots wait while the sheet shows. If the address is taken back (the back
// button), the session goes on. Sync, so a "Začni" that drops the seed is
// seen as still starting.
watch(
  seeded,
  (now) => {
    if (now) game.stop()
    else if (mine.value && !starting.value) void game.resume()
  },
  { flush: 'sync' },
)
/** The live session belongs to this page: a coached one to "Vodena igra", another to "Igra". */
const mine = computed(() => !seeded.value && !!game.live && !!game.live.info.coach === !!props.coached)
const storedIsMine = () => !!game.resumable && (game.resumable.mode === 'coached') === !!props.coached
const title = computed(() => t(props.coached ? 'mode.coached' : 'setup.title'))
const coachState = computed(() => t(game.model.state === 'failed' ? 'coach.noModel' : 'model.loading'))
/** The coach is the model itself: without it there is no coached play (spec 026, reading 8). */
const canStart = computed(() => !!game.client && (!props.coached || netReady.value))
watch(
  () => game.initialised,
  (ready) => {
    if (mine.value && !game.live!.info.ended) void game.resume()
    else if (ready && !game.live && !seeded.value && storedIsMine() && (direct || game.resumeRequested)) void game.resume()
    game.resumeRequested = false
  },
  { immediate: true },
)

// Leaving the page stops the bots, also those of a "Začni" that is still
// under way, and ends a "Nadaljuj" that waits for the model.
onBeforeUnmount(() => game.leaveTable())

async function start() {
  starting.value = true
  try {
    const coach = props.coached ? strictness.value : undefined
    await game.start(table.level, chosen.value.temperature_hundredths, rules.text, coach, seeded.value ?? undefined)
    if (seeded.value) dropSeed()
  } finally {
    starting.value = false
  }
}
</script>

<template>
  <TableView v-if="mine" />
  <div v-else>
    <PageBar :title="title" />
    <main class="column page" data-test="page">
      <p v-if="game.notice" class="notice" data-test="notice">{{ t(game.notice) }}</p>
      <!-- Spec 022, criterion 13: the session waits for the model; the bots do not act. -->
      <p v-if="game.waitingModel" class="notice" data-test="model-wait">{{ t('model.loading') }}</p>
      <section v-else class="sheet" data-test="setup">
        <template v-if="coached">
          <p data-test="coach-intro">{{ t('coach.intro') }}</p>
          <h2>{{ t('coach.strictness') }}</h2>
          <StrictnessChoice />
        </template>
        <p v-if="seeded" class="note" data-test="seed-line">{{ t('setup.seed', { seed: seeded }) }}</p>
        <h2>{{ t('setup.level') }}</h2>
        <div class="levels">
          <template v-for="level in levels" :key="level.id">
            <button
              type="button"
              class="level"
              :data-test="`level-${level.id}`"
              :aria-pressed="table.level === level.id ? 'true' : 'false'"
              :disabled="!available(level.id)"
              @click="pick(level.id)"
            >
              <span class="level-title">{{ t(level.title) }}</span>
              <span class="level-text">{{ t(level.text) }}</span>
              <span v-if="level.id === 'net' && !netReady" class="level-line" data-test="level-net-state">{{ netState }}</span>
            </button>
            <!-- Spec 032, criterion 29: the steps of Agent, each with its measured line. -->
            <div
              v-if="level.id === 'net' && netReady"
              class="steps"
              role="group"
              :aria-label="t('level.net.steps')"
              data-test="net-steps"
            >
              <button
                v-for="step in STEPS"
                :key="step.temperature_hundredths"
                type="button"
                class="step"
                :data-test="`step-${step.temperature_hundredths}`"
                :aria-pressed="stepPressed(step) ? 'true' : 'false'"
                @click="pickStep(step)"
              >
                <span class="step-head">
                  <span class="step-name" data-test="step-name">{{ stepName(step) }}</span>
                  <span class="step-shown" data-test="step-shown">{{ shown(step) }}</span>
                </span>
                <span class="level-line" data-test="step-line">{{ stepLine(step) }}</span>
              </button>
            </div>
          </template>
        </div>

        <!-- Spec 030, criterion 3: SC-08. -->
        <button type="button" class="link about" data-test="levels-open" @click="navigate('levels')">{{ t('setup.levelsLink') }}</button>

        <!-- Spec 036, criterion 24: the level lines are measured on the Default. -->
        <p v-if="!rules.isDefault" class="note" data-test="levels-default">{{ t('setup.levelsDefault') }}</p>

        <!-- Spec 036, criterion 23: the rules line opens SC-07. -->
        <button type="button" class="rules" data-test="rules-open" @click="navigate('rules')">
          <span class="rules-label">{{ t('setup.rules') }}</span>
          <span class="rules-value" data-test="rules-line">{{ rules.label }}</span>
        </button>
        <p class="note" data-test="rules-note">{{ t('setup.rulesNext') }}</p>

        <p v-if="coached && !netReady" class="note" data-test="coach-no-model">{{ coachState }}</p>
        <button type="button" class="btn btn-primary start" data-test="start" :disabled="starting || !canStart" @click="start">
          {{ t('setup.start') }}
        </button>
      </section>
    </main>
  </div>
</template>

<style scoped>
/* Spec 035, criterion 12 and template C3-B: no box around the setup;
   space first, then tint for the choices, then a line for the rules. */
.page {
  padding-top: 16px;
  padding-bottom: 32px;
}

.notice {
  margin: 0 0 12px;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}

.sheet {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

h2 {
  font-size: var(--t-l);
}

.levels {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

/* A choice: a tint panel; the chosen one is white with a navy ring
   (aria-pressed and the ring, not colour alone). */
.level,
.step {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-height: var(--target);
  text-align: left;
  border: 0;
  border-radius: var(--r-m);
  background: var(--tint);
  color: var(--text);
  cursor: pointer;
}

.level {
  padding: 12px 16px;
}

.step {
  padding: 8px 16px;
}

.level:hover:not(:disabled),
.step:hover {
  background: var(--line);
}

.level:active:not(:disabled),
.step:active {
  background: var(--line);
  opacity: 1;
  transform: translateY(1px);
}

.level[aria-pressed='true'],
.step[aria-pressed='true'] {
  background: var(--ground);
  box-shadow: inset 0 0 0 2px var(--navy);
}

.level:disabled {
  cursor: default;
  color: var(--text-soft);
}

.level-title {
  font-weight: 700;
  font-size: var(--t-l);
  line-height: 1.2;
}

.level-text {
  font-size: var(--t-s);
}

.level-line {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.steps {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-left: 16px;
  padding-left: 12px;
  border-left: 2px solid var(--line);
}

.step-head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 12px;
}

.step-name {
  font-weight: 700;
  font-size: var(--t-m);
}

.step-shown {
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}

.rules {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 12px;
  min-height: var(--target);
  padding: 12px 0 0;
  border: 0;
  border-top: 1px solid var(--line);
  background: none;
  color: var(--text);
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.rules-value::after {
  content: ' ›';
}

.rules:hover .rules-value {
  text-decoration: underline;
}

.rules-label {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.rules-value {
  font-size: var(--t-m);
  font-weight: 700;
}

.about {
  align-self: flex-start;
}

.note {
  margin: 0;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.start {
  width: 100%;
  margin-top: 8px;
}
</style>
