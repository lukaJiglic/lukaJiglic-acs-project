<!-- The grade of one of the user's decisions (spec 026, criterion 20): a
     badge with a sign, the word and the points. The sign and the word carry
     the grade; no colour does alone. -->
<script setup lang="ts">
import { computed } from 'vue'
import type { Verdict } from '../../explain/judge'
import { gradeSign, gradeWord, lossText } from '../../explain/grades'

const props = defineProps<{ verdict: Verdict }>()
const word = computed(() => gradeWord(props.verdict))
const sign = computed(() => gradeSign(props.verdict))
const loss = computed(() => lossText(props.verdict))
</script>

<template>
  <span class="grade" :class="verdict.grade ?? 'none'" data-test="grade" :data-grade="verdict.grade ?? ''">
    <span class="dot" aria-hidden="true">{{ sign }}</span>
    <span class="word">{{ word }}</span>
    <span v-if="loss" class="loss" data-test="grade-loss">{{ loss }}</span>
  </span>
</template>

<style scoped>
.grade {
  display: inline-flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 2px 6px;
  font-size: var(--t-s);
  line-height: 1.2;
}

.dot {
  display: inline-grid;
  place-items: center;
  min-width: 22px;
  height: 22px;
  padding: 0 3px;
  border-radius: 11px;
  background: var(--tint);
  box-shadow: inset 0 0 0 1px var(--navy);
  font-weight: 700;
}

.best .dot,
.mistake .dot,
.blunder .dot {
  background: var(--navy);
  color: var(--on-navy);
}

.mistake .word,
.blunder .word {
  font-weight: 700;
}

.loss {
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
</style>
