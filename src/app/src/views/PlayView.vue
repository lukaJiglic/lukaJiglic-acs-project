<!-- SC-03 in Play mode: the setup sheet (criterion 33; SC-08, spec 022; the steps of Agent, spec 032), then the table. -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import LevelChoice from '../components/LevelChoice.vue'
import PageBar from '../components/PageBar.vue'
import StrictnessChoice from '../components/StrictnessChoice.vue'
import TableView from '../components/table/TableView.vue'
import { t } from '../i18n'
import { useLevelChoice } from '../lib/level-choice'
import { dropSeed, navigate, openedHere, seed } from '../lib/router'
import { useSettings } from '../lib/settings'
import { useGameStore } from '../stores/game'
import { useRulesStore } from '../stores/rules'
import { useTableStore } from '../stores/table'

/** `coached`: the sheet of "Vodena igra" (spec 026, criterion 10). */
const props = defineProps<{ coached?: boolean }>()

const game = useGameStore()
const table = useTableStore()
const rules = useRulesStore()
const starting = ref(false)
let gone = false
const { strictness } = useSettings()
const { netReady, temperature } = useLevelChoice()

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
const mine = computed(() => !seeded.value && !!game.live && !game.single && !!game.live.info.coach === !!props.coached)
const storedIsMine = () => !!game.resumable && (game.resumable.mode === 'coached') === !!props.coached
const title = computed(() => t(props.coached ? 'mode.coached' : 'setup.title'))
const coachState = computed(() => t(game.model.state === 'failed' ? 'coach.noModel' : 'model.loading'))
/** The coach is the model itself: without it there is no coached play (spec 026, reading 8). */
const canStart = computed(() => !!game.client && (!props.coached || netReady.value))
watch(
  () => game.initialised,
  async (ready) => {
    // A single deal that was left (spec 050): the session comes back under it.
    if (game.single) await game.closeSingle()
    if (gone) return
    if (mine.value && !game.live!.info.ended) void game.resume()
    else if (ready && !game.live && !seeded.value && storedIsMine() && (direct || game.resumeRequested)) void game.resume()
    game.resumeRequested = false
  },
  { immediate: true },
)

// Leaving the page stops the bots, also those of a "Začni" that is still
// under way, and ends a "Nadaljuj" that waits for the model.
onBeforeUnmount(() => {
  gone = true
  game.leaveTable()
})

async function start() {
  starting.value = true
  try {
    const coach = props.coached ? strictness.value : undefined
    await game.start(table.level, temperature.value, rules.text, coach, seeded.value ?? undefined)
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
        <LevelChoice />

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

        <button type="button" class="btn btn-primary start" data-test="start" :disabled="starting || !canStart" @click="start">
          {{ t('setup.start') }}
        </button>
        <!-- Below the button; its line stays when the text goes, so that nothing moves. -->
        <div v-if="coached" class="note model" role="status"><span v-if="!netReady" data-test="coach-no-model">{{ coachState }}</span></div>
      </section>
    </main>
  </div>
</template>

<style scoped>
.model {
  min-height: 1lh;
}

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
