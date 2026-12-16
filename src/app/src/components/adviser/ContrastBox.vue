<!-- The agent's move beside the learner's intended one, and the question
     what was really played (spec 029, criterion 7; D17, D104). -->
<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { t } from '../../i18n'

const props = defineProps<{ text: string; discard: boolean; busy?: boolean }>()
const emit = defineEmits<{ own: []; agent: []; why: []; back: [] }>()

const other = computed(() => t(props.discard ? 'adviser.real.otherDiscard' : 'adviser.real.other'))

// A keyboard and a screen reader land on the answer.
const root = ref<HTMLElement | null>(null)
onMounted(() => root.value?.focus({ preventScroll: true }))
</script>

<template>
  <section ref="root" class="contrast" data-test="contrast" tabindex="-1" aria-labelledby="contrast-text">
    <p id="contrast-text" class="text" data-test="contrast-text">{{ text }}</p>
    <p class="ask">{{ t('adviser.real') }}</p>
    <div class="actions">
      <button type="button" class="btn btn-primary" data-test="real-own" :disabled="busy" @click="emit('own')">{{ t('adviser.real.own') }}</button>
      <button type="button" class="btn btn-secondary" data-test="real-agent" :disabled="busy" @click="emit('agent')">{{ t('adviser.real.agent') }}</button>
    </div>
    <p class="soft">{{ other }}</p>
    <div class="links">
      <button type="button" class="link" data-test="contrast-why" @click="emit('why')">{{ t('explain.why') }}</button>
      <button type="button" class="link" data-test="contrast-back" :disabled="busy" @click="emit('back')">{{ t('adviser.real.back') }}</button>
    </div>
  </section>
</template>

<style scoped>
/* White on the navy table, as the coach's banner (template C3-B). */
.contrast {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 8px 6px 4px;
  padding: 12px 12px 4px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

.contrast:focus {
  outline: none;
}

.text {
  line-height: 1.35;
}

.ask {
  font-weight: 700;
}

.soft {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.actions {
  display: flex;
  gap: 8px;
}

.actions .btn {
  flex: 1 1 0;
  padding: 0 8px;
}

.links {
  display: flex;
  gap: 24px;
}
</style>
