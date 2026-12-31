<!-- "Igra dneva" (spec 050, criteria 7 to 9): one deal a day, the user's
     entry beside the agent's on the same cards, and the last seven days. -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import TableView from '../components/table/TableView.vue'
import { shownDate } from '../game/strength'
import { signed, t } from '../i18n'
import { navigate, query } from '../lib/router'
import { DAYS, dayIn, lastDays } from '../lib/single'
import { useToday } from '../lib/today'
import { useDailyStore, type DayResult } from '../stores/daily'
import { storedSingles, useGameStore } from '../stores/game'

const game = useGameStore()
const daily = useDailyStore()

const now = useToday()
const days = computed(() => lastDays(now.value, DAYS))
const day = computed(() => dayIn(query.value, now.value))
const keyOf = (d: string) => `daily-${d}`
const mine = computed(() => game.single?.kind === 'daily' && game.single.key === keyOf(day.value))
const result = computed<DayResult | undefined>(() => daily.results[day.value])
const busy = ref(true)
let gone = false

/** The days that were begun and not finished, by their key. */
const begun = ref<string[]>([])
async function readBegun() {
  begun.value = (await storedSingles()).flatMap((s) => (s.single?.kind === 'daily' ? [s.single.key] : []))
}

game.sit()
watch(
  () => [game.initialised, day.value] as const,
  async ([ready, wanted]) => {
    if (!ready) return
    busy.value = true
    if (mine.value) game.driveIfSeated()
    else {
      if (game.single) await game.closeSingle()
      await readBegun()
      if (!gone && !daily.results[wanted] && begun.value.includes(keyOf(wanted))) await game.resumeSingle(keyOf(wanted))
    }
    if (wanted === day.value) busy.value = false
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  gone = true
  game.leaveTable()
})

// The deal is over: the day has its result (criterion 8).
watch(
  () => (mine.value && game.live?.isOver ? game.live.result?.entries[0] : undefined),
  (own) => {
    if (own !== undefined) daily.finish(day.value, own)
  },
  { immediate: true },
)
// The agent plays each listed day once the user has, one after another.
watch(
  () => [game.model.state === 'ready', days.value.filter((d) => daily.results[d]?.agent === null).join()] as const,
  ([ready, open]) => {
    if (!ready || !open) return
    for (const d of open.split(',')) daily.agentFor(d).catch((err: unknown) => console.warn(err))
  },
  { immediate: true },
)

const modelText = computed(() => (game.model.state === 'ready' ? '' : t(game.model.state === 'failed' ? 'model.failed' : 'model.loading')))
const dayName = (d: string) => (d === days.value[0] ? `${shownDate(d)} · ${t('daily.today')}` : shownDate(d))
/** What the big line says while the agent's deal is not there yet. */
const agentText = (r: DayResult) => {
  if (r.agent !== null) return signed(r.agent)
  return t(game.model.state === 'failed' ? 'daily.agentNone' : 'daily.agentPlays')
}

const isBegun = (d: string) => begun.value.includes(keyOf(d))
const stateText = (d: string) => t(isBegun(d) ? 'daily.started' : 'daily.missed')
const playText = (d: string) => t(isBegun(d) ? 'daily.resume' : 'daily.play')

async function play() {
  if (busy.value) return
  busy.value = true
  try {
    const d = day.value
    const deal = await daily.dealOf(d)
    if (!gone) await game.openSingle({ kind: 'daily', key: keyOf(d), day: d }, deal)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <TableView v-if="mine" @done="game.closeSingle()" />
  <div v-else>
    <PageBar :title="t('mode.daily')" />
    <main class="column page" data-test="page">
      <p v-if="game.notice" class="notice" data-test="notice">{{ t(game.notice) }}</p>
      <section class="day" data-test="day">
        <h2>{{ dayName(day) }}</h2>
        <template v-if="result">
          <p>{{ t('daily.done') }}</p>
          <dl class="entries num">
            <dt>{{ t('daily.own') }}</dt>
            <dd data-test="daily-own" :class="{ neg: result.own < 0 }">{{ signed(result.own) }}</dd>
            <dt>{{ t('daily.agent') }}</dt>
            <dd data-test="daily-agent" role="status" :class="{ neg: (result.agent ?? 0) < 0, open: result.agent === null }">{{ agentText(result) }}</dd>
          </dl>
          <p class="soft" data-test="luck">{{ t('single.luck') }}</p>
        </template>
        <template v-else>
          <p>{{ t('daily.text') }}</p>
          <button type="button" class="btn btn-primary" data-test="daily-play" :disabled="busy || game.model.state !== 'ready'" @click="play">{{ t('daily.play') }}</button>
          <!-- Its line stays when the text goes, so that nothing moves. -->
          <div class="soft model" role="status"><span v-if="modelText" data-test="daily-no-model">{{ modelText }}</span></div>
        </template>
      </section>

      <section>
        <h2>{{ t('daily.week') }}</h2>
        <ul class="week">
          <li v-for="d in days" :key="d" data-test="day-row" :data-day="d">
            <span class="date num">{{ dayName(d) }}</span>
            <span v-if="daily.results[d]" class="scores num">
              <span :class="{ neg: daily.results[d].own < 0 }">{{ signed(daily.results[d].own) }}</span>
              <span v-if="daily.results[d].agent !== null" class="soft">{{ t('daily.agentShort', { entry: signed(daily.results[d].agent) }) }}</span>
            </span>
            <template v-else>
              <span class="soft">{{ stateText(d) }}</span>
              <button v-if="d !== day" type="button" class="link" data-test="day-play" @click="navigate('daily', null, `dan=${d}`)">
                {{ playText(d) }}
              </button>
            </template>
          </li>
        </ul>
      </section>
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 24px;
  padding-top: 16px;
  padding-bottom: 32px;
}

.notice,
.day {
  padding: 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.notice {
  font-size: var(--t-s);
}

.day {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

h2 {
  font-size: var(--t-l);
}

.soft {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.model {
  min-height: 1lh;
}

.entries {
  display: grid;
  grid-template-columns: 1fr auto;
  align-items: baseline;
  gap: 4px 16px;
  margin: 0;
}

.entries dd {
  margin: 0;
  font-size: var(--t-l);
  font-weight: 700;
  text-align: right;
}

.entries .open {
  font-size: var(--t-s);
  font-weight: 400;
}

.week {
  margin: 8px 0 0;
  padding: 0;
  list-style: none;
}

.week li {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: var(--button);
  border-bottom: 1px solid var(--line);
}

.date {
  flex: 1;
}

.scores {
  display: flex;
  align-items: baseline;
  gap: 12px;
}
</style>
