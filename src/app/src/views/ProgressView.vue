<!-- "Napredek" (spec 051, criteria 9 to 11): the deals against the bots, the
     mean entry and the mistakes, over time and by phase. -->
<script setup lang="ts">
import { computed } from 'vue'
import PageBar from '../components/PageBar.vue'
import ProgressChart from '../components/ProgressChart.vue'
import { useStudy } from '../explain/useStudy'
import { decimal } from '../game/strength'
import { t, type Key } from '../i18n'
import { blockName } from '../lib/study'
import { useGameStore } from '../stores/game'

const game = useGameStore()
const { deals, progress, left, ungraded } = useStudy()

const number = (x: number | null) => (x === null ? '–' : decimal(x))
/** A mean of points: +4,5 or −12,0. */
const mean = (x: number | null) => (x === null ? '–' : decimal(x, true))
const tiles = computed(() => [
  { id: 'deals', name: t('progress.deals'), value: String(progress.value.deals) },
  { id: 'mean', name: t('progress.mean'), value: mean(progress.value.mean) },
  { id: 'mistakes', name: t('progress.mistakes'), value: number(progress.value.mistakes) },
  { id: 'blunders', name: t('progress.blunders'), value: number(progress.value.blunders) },
])
const note = computed(() => {
  if (left.value) return t('progress.grading', { n: left.value })
  if (!ungraded.value) return ''
  return game.model.state === 'failed' ? t('progress.noModel') : t('progress.ungraded', { n: ungraded.value })
})
/** The latest first, as the deals in Pregledi. */
const rows = computed(() =>
  [...progress.value.blocks].reverse().map((b) => ({
    to: b.to,
    name: blockName(b),
    mean: mean(b.mean),
    mistakes: number(b.mistakes),
    blunders: number(b.blunders),
    both: number(b.graded ? b.mistakes! + b.blunders! : null),
  })),
)
const phases = computed(() =>
  progress.value.phases.map((p) => ({
    id: p.phase,
    name: t(`progress.phase.${p.phase}` as Key),
    mistakes: number(progress.value.graded ? p.mistakes : null),
    blunders: number(progress.value.graded ? p.blunders : null),
  })),
)
</script>

<template>
  <div>
    <PageBar :title="t('progress.title')" />
    <main class="column page" data-test="page">
      <p v-if="deals === null" class="soft" role="status">{{ t('reviews.loading') }}</p>
      <p v-else-if="!progress.deals" class="notice" data-test="progress-none">{{ t('progress.none') }}</p>
      <template v-else>
        <dl class="tiles">
          <div v-for="x in tiles" :key="x.id" :data-test="`progress-${x.id}`">
            <dt>{{ x.name }}</dt>
            <dd class="num">{{ x.value }}</dd>
          </div>
        </dl>
        <p v-if="progress.few" class="notice" data-test="progress-few">{{ t('progress.few') }}</p>
        <p v-if="note" class="soft" role="status" data-test="progress-note">{{ note }}</p>

        <section>
          <h2>{{ t('progress.chart') }}</h2>
          <p class="soft">{{ t('progress.chartNote') }}</p>
          <ProgressChart :blocks="progress.blocks" />
          <table data-test="progress-table">
            <thead>
              <tr>
                <th scope="col">{{ t('progress.deals') }}</th>
                <th scope="col">{{ t('progress.meanShort') }}</th>
                <th scope="col">{{ t('progress.mistakesShort') }}</th>
                <th scope="col">{{ t('progress.blundersShort') }}</th>
                <th scope="col">{{ t('progress.both') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="r in rows" :key="r.to">
                <th scope="row">{{ r.name }}</th>
                <td>{{ r.mean }}</td>
                <td>{{ r.mistakes }}</td>
                <td>{{ r.blunders }}</td>
                <td>{{ r.both }}</td>
              </tr>
            </tbody>
          </table>
        </section>

        <section>
          <h2>{{ t('progress.phases') }}</h2>
          <table>
            <thead>
              <tr>
                <th scope="col">{{ t('progress.phase') }}</th>
                <th scope="col">{{ t('progress.mistakesShort') }}</th>
                <th scope="col">{{ t('progress.blundersShort') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="p in phases" :key="p.id" data-test="progress-phase">
                <th scope="row">{{ p.name }}</th>
                <td>{{ p.mistakes }}</td>
                <td>{{ p.blunders }}</td>
              </tr>
            </tbody>
          </table>
        </section>
        <p class="soft">{{ t('progress.what') }}</p>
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

.tiles {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  margin: 0;
}

.tiles div {
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

dt {
  font-size: var(--t-s);
  color: var(--text-soft);
}

dd {
  margin: 0;
  font-size: var(--t-xl);
  font-weight: 700;
}

.notice {
  margin: 0;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}

.soft {
  font-size: var(--t-s);
  color: var(--text-soft);
}

h2 {
  font-size: var(--t-l);
}

section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

table {
  width: 100%;
  border-collapse: collapse;
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}

th,
td {
  padding: 8px 4px;
  border-bottom: 1px solid var(--line);
  text-align: right;
}

th:first-child {
  text-align: left;
}

tbody th {
  font-weight: 400;
}
</style>
