<!-- The head of the review (spec 026, criteria 21 and 22): mistakes and
     blunders, the points shown, the rare moves, and the key moments. -->
<script setup lang="ts">
import { computed } from 'vue'
import { inPoints } from '../../explain/clauses'
import { momentText } from '../../explain/grades'
import type { DealGrades } from '../../explain/judge'
import { t } from '../../i18n'

const props = defineProps<{ status: 'loading' | 'ready' | 'failed'; grades: DealGrades | null }>()
const emit = defineEmits<{ moment: [decision: number] }>()

const points = computed(() => t('grade.points', { n: inPoints(props.grades?.points ?? 0).replace('+', '') }))
/** With rare moves only there is no sum: their own line says why. */
const hasPoints = computed(() => !!props.grades && (props.grades.points > 0 || !props.grades.rare))
const statusText = computed(() => t(props.status === 'failed' ? 'grade.failed' : 'grade.loading'))
</script>

<template>
  <section class="grades" data-test="grades">
    <h3>{{ t('grade.title') }}</h3>
    <p v-if="!grades" class="quiet" data-test="grades-status" role="status">{{ statusText }}</p>
    <template v-else>
      <p class="main" data-test="grades-mistakes">{{ t('grade.mistakes', { n: grades.mistakes, m: grades.blunders }) }}</p>
      <p v-if="hasPoints" data-test="grades-points">{{ points }}</p>
      <p v-if="grades.rare" data-test="grades-rare">{{ t('grade.rareCount', { n: grades.rare }) }}</p>
      <p class="quiet">{{ t('grade.estimate') }}</p>
      <template v-if="grades.key.length">
        <h4>{{ t('grade.key') }}</h4>
        <ul>
          <li v-for="g in grades.key" :key="g.decision">
            <button type="button" class="moment" data-test="moment" :data-moment="g.decision" @click="emit('moment', g.decision)">
              <span>{{ momentText(g) }}</span>
            </button>
          </li>
        </ul>
      </template>
    </template>
  </section>
</template>

<style scoped>
.grades {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}

h3 {
  font-size: var(--t-m);
}

h4 {
  margin: 8px 0 0;
  font-size: var(--t-s);
}

.main {
  font-weight: 700;
}

.quiet {
  color: var(--text-soft);
}

ul {
  margin: 0;
  padding: 0;
  list-style: none;
}

.moment {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  min-height: var(--target);
  padding: 4px 0;
  border: 0;
  border-top: 1px solid var(--line);
  background: none;
  text-align: left;
  cursor: pointer;
}

.moment::after {
  content: '›';
}

.moment:hover span {
  text-decoration: underline;
  text-underline-offset: 3px;
}
</style>
