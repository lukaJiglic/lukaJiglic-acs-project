<!-- SC-08, the levels (spec 030, criteria 1 to 3). The measured lines are
     those of the setup sheet, from models/<model>/strength.json; no number is
     typed here. -->
<script setup lang="ts">
import { computed } from 'vue'
import PageBar from '../components/PageBar.vue'
import { stepLine, stepName, stepOf, STEPS, type Step } from '../game/strength'
import { t, type Key } from '../i18n'
import { useSettings } from '../lib/settings'
import { useRulesStore } from '../stores/rules'
import { useTableStore, type Level } from '../stores/table'

interface Row {
  id: string
  level: Level
  name: string
  about: Key
  step: Step | null
}

const plain = (level: 'random' | 'rules'): Row => ({ id: level, level, name: t(`level.${level}`), about: `level.${level}.text`, step: null })

/** The weakest first: the network's steps from the highest T down. */
const steps: Row[] = [...STEPS].reverse().map((step) => ({
  id: `net-${step.temperature_hundredths}`,
  level: 'net',
  name: stepName(step),
  about: step.name.replace('level.net.step.', 'levels.about.') as Key,
  step,
}))

const groups: { heading: Key | null; rows: Row[] }[] = [
  { heading: null, rows: [plain('random'), plain('rules')] },
  { heading: 'levels.net', rows: steps },
]

const { chosenLevel, netTemperature, chooseLevel } = useSettings()
const table = useTableStore()
const rules = useRulesStore()

/** What the next setup sheet will have marked: a level tapped there, else the
 * choice made here, else the agent (D188 B). */
const chosen = computed(() => {
  const level = table.levelPicked ? table.level : chosenLevel.value || 'net'
  return level === 'net' ? `net-${stepOf(netTemperature.value).temperature_hundredths}` : level
})

/** The default of the next setup sheet; a session under way stays as it is (criterion 2). */
function pick(row: Row): void {
  chooseLevel(row.level, row.step?.temperature_hundredths)
  table.levelPicked = false
}
</script>

<template>
  <PageBar :title="t('levels.title')" />
  <main class="column page" data-test="page">
    <p class="intro">{{ t('levels.intro') }}</p>
    <section v-for="(group, g) in groups" :key="g" class="group">
      <h2 v-if="group.heading">{{ t(group.heading) }}</h2>
      <ul>
        <li v-for="row in group.rows" :key="row.id" class="level" :class="{ chosen: chosen === row.id }" data-test="level-row" :data-level="row.id">
          <div class="text">
            <h3 data-test="level-name">{{ row.name }}</h3>
            <p class="about" data-test="level-about">{{ t(row.about) }}</p>
            <p v-if="row.step" class="measure num" data-test="level-measure">{{ stepLine(row.step) }}</p>
          </div>
          <button type="button" class="btn btn-secondary pick" data-test="level-pick" :aria-pressed="chosen === row.id ? 'true' : 'false'" @click="pick(row)">
            {{ chosen === row.id ? t('levels.picked') : t('levels.pick') }}
          </button>
        </li>
      </ul>
    </section>
    <!-- Spec 036, criterion 24: the lines are measured on the Default. -->
    <p v-if="!rules.isDefault" class="note">{{ t('setup.levelsDefault') }}</p>
  </main>
</template>

<style scoped>
/* Template C3-B (spec 035): no boxes around the page; tint for a choice, and
   the chosen one white with a navy ring, with its word on the button. */
.page {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding-top: 16px;
  padding-bottom: 32px;
}

.intro,
.about,
.measure,
.note {
  margin: 0;
}

.group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

h2 {
  font-size: var(--t-l);
}

h3 {
  font-size: var(--t-l);
  line-height: 1.2;
}

ul {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.level {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 8px 12px;
  align-items: center;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.level.chosen {
  background: var(--ground);
  box-shadow: inset 0 0 0 2px var(--navy);
}

.text {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.about {
  font-size: var(--t-s);
}

.measure,
.note {
  font-size: var(--t-s);
  color: var(--text-soft);
}
</style>
