<!-- A deal from a link (spec 050, criteria 3 and 5): the rules and the level
     first, then the table. -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import LevelChoice from '../components/LevelChoice.vue'
import PageBar from '../components/PageBar.vue'
import RuleChanges from '../components/RuleChanges.vue'
import TableView from '../components/table/TableView.vue'
import { t } from '../i18n'
import { useLevelChoice } from '../lib/level-choice'
import { navigate, query } from '../lib/router'
import { presetLabel } from '../i18n/rules'
import { DEFAULT_RULES, presetOf } from '../lib/rules'
import { dealOf, readShare, shareQuery } from '../lib/single'
import { useGameStore } from '../stores/game'
import { useTableStore } from '../stores/table'

const game = useGameStore()
const table = useTableStore()
const { temperature } = useLevelChoice()

const deal = computed(() => readShare(query.value))
/** The same link has the same key, whatever the order of its parts. */
const key = computed(() => (deal.value ? `shared-${shareQuery(deal.value)}` : ''))
const mine = computed(() => !!key.value && game.single?.kind === 'shared' && game.single.key === key.value)
const preset = computed(() => (deal.value ? presetOf(deal.value.rules) : 'default'))
const busy = ref(true)
let gone = false

game.sit()
/** A deal from this link that was begun goes on where it was. */
watch(
  () => [game.initialised, key.value] as const,
  async ([ready, wanted]) => {
    if (!ready) return
    busy.value = true
    if (mine.value) game.driveIfSeated()
    else {
      if (game.single) await game.closeSingle()
      if (!gone && wanted) await game.resumeSingle(wanted)
    }
    if (wanted === key.value) busy.value = false
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  gone = true
  game.leaveTable()
})

async function start() {
  if (!deal.value || busy.value) return
  busy.value = true
  try {
    await game.openSingle({ kind: 'shared', key: key.value }, dealOf(deal.value, table.level, temperature.value))
  } finally {
    busy.value = false
  }
}

/** The sheet once more: the same cards, perhaps at another level. */
async function again() {
  await game.dropSingle(key.value)
  await game.closeSingle()
}

async function home() {
  await game.closeSingle()
  navigate('home')
}
</script>

<template>
  <TableView v-if="mine" @again="again" @done="home" />
  <div v-else>
    <PageBar :title="t('mode.shared')" />
    <main class="column page" data-test="page">
      <p v-if="!deal" class="notice" data-test="shared-bad">{{ t('shared.bad') }}</p>
      <p v-else-if="game.waitingModel" class="notice" data-test="model-wait">{{ t('model.loading') }}</p>
      <template v-else>
        <p v-if="game.notice" class="notice" data-test="notice">{{ t(game.notice) }}</p>
        <p>{{ t('shared.text') }}</p>
        <section class="rules">
          <p class="rules-name" data-test="shared-rules">{{ t('shared.rules', { name: presetLabel(preset) }) }}</p>
          <template v-if="preset !== 'default'">
            <p class="soft">{{ t('shared.changes') }}</p>
            <RuleChanges :from="DEFAULT_RULES" :to="deal.rules" />
          </template>
        </section>
        <h2>{{ t('setup.level') }}</h2>
        <LevelChoice />
        <button type="button" class="btn btn-primary" data-test="start" :disabled="busy || !game.client" @click="start">{{ t('setup.start') }}</button>
      </template>
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding-top: 16px;
  padding-bottom: 32px;
}

.notice,
.rules {
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.notice {
  font-size: var(--t-s);
}

.rules {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.rules-name {
  font-weight: 700;
}

.soft {
  font-size: var(--t-s);
  color: var(--text-soft);
}

h2 {
  font-size: var(--t-l);
}
</style>
