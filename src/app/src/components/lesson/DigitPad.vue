<!-- The pad for a number (spec 028, criterion 6a): the digits, "Briši" and "Potrdi". -->
<script setup lang="ts">
import { ref } from 'vue'
import { t } from '../../i18n'

const emit = defineEmits<{ number: [n: number] }>()

/** There are 22 taroks: two digits are enough. */
const DIGITS = 2
const typed = ref('')

function digit(d: number) {
  if (typed.value.length < DIGITS) typed.value = String(Number(typed.value + d))
}
function confirm() {
  if (typed.value) emit('number', Number(typed.value))
}
</script>

<template>
  <div class="pad" role="group" :aria-label="t('lesson.pad')" data-test="digit-pad">
    <button v-for="d in [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]" :key="d" type="button" class="btn btn-secondary" :data-test="`digit-${d}`" @click="digit(d)">
      {{ d }}
    </button>
    <output class="typed" data-test="typed" aria-live="polite">{{ typed || '–' }}</output>
    <button type="button" class="btn btn-secondary wide" data-test="digit-clear" :disabled="!typed" @click="typed = ''">{{ t('lesson.pad.clear') }}</button>
    <button type="button" class="btn btn-primary wide" data-test="digit-ok" :disabled="!typed" @click="confirm">{{ t('lesson.pad.ok') }}</button>
  </div>
</template>

<style scoped>
.pad {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 8px;
}

.typed {
  align-self: center;
  text-align: center;
  font-size: var(--t-l);
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}

.pad .btn {
  min-width: 0;
  padding: 0;
}

.wide {
  grid-column: span 2;
}
</style>
