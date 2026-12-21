<!-- The card of a lesson (spec 028): the question, the answer's feedback, or the point. -->
<script setup lang="ts">
import { onMounted, ref } from 'vue'

defineProps<{ name: string }>()

// The focus goes to the card, so a keyboard and a screen reader land on it.
const root = ref<HTMLElement | null>(null)
onMounted(() => root.value?.focus({ preventScroll: true }))
</script>

<template>
  <section ref="root" class="card" :data-test="`lesson-${name}`" tabindex="-1" aria-live="polite">
    <slot />
  </section>
</template>

<style scoped>
/* White on the navy table, as the coach's banner (template C3-B). */
.card {
  margin: 8px 6px 4px;
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
  font-size: var(--t-m);
  line-height: 1.35;
}

.card:focus {
  outline: none;
}

.card :slotted(p) {
  margin: 0;
}

.card :slotted(.soft) {
  font-size: var(--t-s);
  color: var(--text-soft);
}
</style>
