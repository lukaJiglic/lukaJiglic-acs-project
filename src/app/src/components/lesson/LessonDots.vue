<!-- The progress of a lesson (spec 028, criterion 5): a dot per step, said in words too. -->
<script setup lang="ts">
import { t } from '../../i18n'

/** `at` counts from 1; all dots are full when the lesson is done. */
defineProps<{ at: number; all: number; done: boolean }>()
</script>

<template>
  <span class="dots" role="img" :aria-label="t('lesson.dots', { n: at, all })" data-test="lesson-dots">
    <span v-for="n in all" :key="n" class="dot" :class="{ full: done || n < at, now: !done && n === at }"></span>
  </span>
</template>

<style scoped>
.dots {
  display: flex;
  gap: 6px;
  padding: 0 12px;
}

.dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  border: 2px solid var(--on-navy-soft);
}

.dot.full {
  background: var(--on-navy-soft);
}

.dot.now {
  border-color: var(--gold);
  background: var(--gold);
}
</style>
