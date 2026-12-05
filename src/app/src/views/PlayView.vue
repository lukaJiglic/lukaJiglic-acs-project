<!-- SC-03 in Play mode: the setup sheet (criterion 33; SC-08, spec 022), then the table. -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import TableView from '../components/table/TableView.vue'
import { strengthLine } from '../game/strength'
import { t } from '../i18n'
import { openedHere } from '../lib/router'
import { useGameStore } from '../stores/game'
import { useTableStore, type Level } from '../stores/table'

const game = useGameStore()
const table = useTableStore()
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
const line = strengthLine()

/** The trained level can be picked once its model is loaded (D64: "Začni" never waits). */
const netReady = computed(() => game.model.state === 'ready')
const available = (id: Level) => id !== 'net' || netReady.value
const netState = computed(() => t(game.model.state === 'failed' ? 'model.failed' : 'model.loading'))

// D188 B: the trained level is preselected once the model is loaded, unless
// the user picked another; before that Pravila is.
watch(
  netReady,
  (ready) => {
    if (ready && !table.levelPicked) table.level = 'net'
    if (!ready && table.level === 'net') table.level = 'rules'
  },
  { immediate: true },
)

function pick(id: Level) {
  if (!available(id)) return
  table.level = id
  table.levelPicked = true
}

// The session goes on after a return from Settings, after "Nadaljuj" on
// Home, and after a reload of the table (criteria 29, 49). The Igra tile
// opens the setup sheet.
const direct = openedHere()
watch(
  () => game.initialised,
  (ready) => {
    if (game.live && !game.live.info.ended) void game.resume()
    else if (ready && !game.live && game.resumable && (direct || game.resumeRequested)) void game.resume()
    game.resumeRequested = false
  },
  { immediate: true },
)

// Leaving the page ends a "Nadaljuj" that still waits for the model.
onBeforeUnmount(() => {
  if (game.waitingModel) game.stop()
})

async function start() {
  starting.value = true
  try {
    await game.start(table.level)
  } finally {
    starting.value = false
  }
}
</script>

<template>
  <TableView v-if="game.live" />
  <div v-else>
    <PageBar :title="t('setup.title')" />
    <main class="column page" data-test="page">
      <p v-if="game.notice" class="notice" data-test="notice">{{ t(game.notice) }}</p>
      <!-- Spec 022, criterion 13: the session waits for the model; the bots do not act. -->
      <p v-if="game.waitingModel" class="notice" data-test="model-wait">{{ t('model.loading') }}</p>
      <section v-else class="sheet" data-test="setup">
        <h2>{{ t('setup.level') }}</h2>
        <div class="levels">
          <button
            v-for="level in levels"
            :key="level.id"
            type="button"
            class="level"
            :data-test="`level-${level.id}`"
            :aria-pressed="table.level === level.id ? 'true' : 'false'"
            :disabled="!available(level.id)"
            @click="pick(level.id)"
          >
            <span class="level-title">{{ t(level.title) }}</span>
            <span class="level-text">{{ t(level.text) }}</span>
            <template v-if="level.id === 'net'">
              <span v-if="netReady" class="level-line" data-test="level-net-line">{{ line }}</span>
              <span v-else class="level-line" data-test="level-net-state">{{ netState }}</span>
            </template>
          </button>
        </div>

        <div class="rules">
          <span class="rules-label">{{ t('setup.rules') }}</span>
          <span class="rules-value" data-test="rules-line">{{ t('setup.rulesDefault') }}</span>
        </div>
        <p class="note">{{ t('setup.rulesFixed') }}</p>

        <button type="button" class="start" data-test="start" :disabled="starting || !game.client" @click="start">
          {{ t('setup.start') }}
        </button>
      </section>
    </main>
  </div>
</template>

<style scoped>
.page {
  padding-top: 8px;
  padding-bottom: 32px;
}

.notice {
  margin: 0 0 10px;
  font-size: 14px;
  color: var(--fired-clay);
}

.sheet {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 18px 16px;
  border: 1px solid var(--ink-10);
  border-radius: var(--radius);
  background: var(--chalk);
  box-shadow: var(--shadow-clay-small);
}

h2 {
  font-size: 19px;
}

.levels {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.level {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 12px 14px;
  text-align: left;
  border: 1px solid var(--ink-20);
  border-radius: 8px;
  background: transparent;
  cursor: pointer;
}

.level[aria-pressed='true'] {
  border: 2px solid var(--carbon);
  padding: 11px 13px;
  background: var(--parchment);
}

.level-title {
  font-family: var(--font-display);
  font-weight: 700;
  font-size: 18px;
  color: var(--carbon);
}

.level-text {
  font-size: 14px;
}

.level-line {
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--stone);
}

.level:disabled {
  cursor: default;
  opacity: 0.6;
}

.rules {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  padding-top: 10px;
  border-top: 1px solid var(--ink-10);
}

.rules-label {
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--stone);
}

.rules-value {
  font-family: var(--font-mono);
  font-size: 14px;
}

.note {
  margin: 0;
  font-size: 13px;
  color: var(--stone);
}

.start {
  min-height: 48px;
  border: 0;
  border-radius: 8px;
  background: var(--clay);
  color: var(--chalk);
  font-family: var(--font-mono);
  font-weight: 700;
  font-size: 15px;
  cursor: pointer;
  box-shadow: var(--shadow-clay-small);
}

.start:disabled {
  background: var(--ink-20);
  color: var(--stone);
  box-shadow: none;
  cursor: default;
}
</style>
