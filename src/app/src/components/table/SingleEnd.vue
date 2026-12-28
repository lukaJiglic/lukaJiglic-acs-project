<!-- What follows a finished single deal (spec 050), in the place of the
     session table: no next deal and no totals (reading 1). -->
<script setup lang="ts">
import { computed } from 'vue'
import { signed, t } from '../../i18n'
import type { Single } from '../../stores/game'

const props = defineProps<{ single: Single; entry: number }>()
const emit = defineEmits<{ again: []; done: [] }>()

const whatIf = computed(() => props.single.kind === 'whatIf')
const againText = computed(() => t(whatIf.value ? 'whatIf.again' : 'single.again'))
const doneText = computed(() => t(whatIf.value ? 'single.back' : 'single.home'))
const line = computed(() => (props.single.kind === 'whatIf' ? t('whatIf.line', { before: signed(props.single.before), after: signed(props.entry) }) : ''))
</script>

<template>
  <section class="end">
    <template v-if="whatIf">
      <p class="then num" data-test="what-if-line">{{ line }}</p>
      <p class="note" data-test="luck">{{ t('single.luck') }}</p>
    </template>
    <div class="actions">
      <!-- A day is dealt once (criterion 8). -->
      <button v-if="single.kind === 'daily'" type="button" class="btn btn-primary" data-test="single-done" @click="emit('done')">{{ t('single.done') }}</button>
      <template v-else>
        <button type="button" class="btn btn-primary" data-test="single-again" @click="emit('again')">
          {{ againText }}
        </button>
        <button type="button" class="btn btn-secondary" data-test="single-done" @click="emit('done')">
          {{ doneText }}
        </button>
      </template>
    </div>
  </section>
</template>

<style scoped>
.end {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.then {
  font-size: var(--t-l);
  font-weight: 700;
}

.note {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.actions .btn {
  flex: 1;
}
</style>
