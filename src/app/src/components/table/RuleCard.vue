<!-- A rule card on the table (spec 028, criterion 11; D101): what a rule
     says, when the learner first meets it. It stands in the place of the
     strip, above the hand, as the coach's banner does. -->
<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { t } from '../../i18n'

defineProps<{ title: string; sentences: string[] }>()
const emit = defineEmits<{ close: []; more: []; off: [] }>()

// The focus goes to the card, so a keyboard and a screen reader land on it.
// Not from a sheet or a menu that lies over the table.
const root = ref<HTMLElement | null>(null)
onMounted(() => {
  const at = document.activeElement
  if (!at || at === document.body || at.closest('[data-test=page]')) root.value?.focus({ preventScroll: true })
})
</script>

<template>
  <section ref="root" class="card" data-test="rule-card" role="dialog" aria-labelledby="rule-card-title" tabindex="-1" @keydown.esc="emit('close')">
    <h2 id="rule-card-title">{{ title }}</h2>
    <p v-for="s in sentences" :key="s">{{ s }}</p>
    <div class="actions">
      <button type="button" class="btn btn-primary" data-test="rule-card-close" @click="emit('close')">{{ t('table.close') }}</button>
      <button type="button" class="btn btn-secondary" data-test="rule-card-more" @click="emit('more')">{{ t('explain.more') }}</button>
      <button type="button" class="btn btn-secondary" data-test="rule-card-off" @click="emit('off')">{{ t('ruleCards.off') }}</button>
    </div>
  </section>
</template>

<style scoped>
/* White on the navy table, like the coach's banner (template C3-B). */
.card {
  margin: 8px 6px 4px;
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

.card:focus {
  outline: none;
}

h2 {
  font-size: var(--t-m);
}

p {
  margin: 0;
  font-size: var(--t-s);
  line-height: 1.35;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 4px;
}

.actions .btn {
  flex: 1 1 auto;
  padding: 0 10px;
  white-space: nowrap;
}

/* It slides in, unless the device asks for less motion. */
@media (prefers-reduced-motion: no-preference) {
  .card {
    animation: slide-in 180ms ease-out;
  }
}

@keyframes slide-in {
  from {
    transform: translateY(12px);
    opacity: 0;
  }
}
</style>
