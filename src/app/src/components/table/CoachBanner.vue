<!-- The banner of coached play (spec 026, criteria 12 to 14). It stands in
     the place of the strip while the user's action is held. -->
<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { t } from '../../i18n'

defineProps<{ text: string }>()
const emit = defineEmits<{ back: []; play: []; why: [] }>()

// The focus goes to the banner, so a keyboard and a screen reader land on
// it. Esc takes the move back: the safe answer.
const root = ref<HTMLElement | null>(null)
onMounted(() => root.value?.focus({ preventScroll: true }))
</script>

<template>
  <section ref="root" class="coach" data-test="coach-banner" role="alertdialog" aria-labelledby="coach-text" tabindex="-1" @keydown.esc="emit('back')">
    <p id="coach-text" class="text" data-test="coach-text">{{ text }}</p>
    <div class="actions">
      <button type="button" class="btn btn-primary" data-test="coach-back" @click="emit('back')">{{ t('coach.takeBack') }}</button>
      <button type="button" class="btn btn-secondary" data-test="coach-play" @click="emit('play')">{{ t('coach.playAnyway') }}</button>
      <button type="button" class="btn btn-secondary" data-test="coach-why" @click="emit('why')">{{ t('explain.why') }}</button>
    </div>
  </section>
</template>

<style scoped>
/* White on the navy table, like the explanation's sheet (template C3-B). */
.coach {
  margin: 8px 6px 4px;
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

.coach:focus {
  outline: none;
}

.text {
  margin: 0;
  font-size: var(--t-m);
  line-height: 1.35;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.actions .btn {
  flex: 1 1 auto;
  padding: 0 10px;
  white-space: nowrap;
}
</style>
