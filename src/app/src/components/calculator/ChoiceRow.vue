<!-- One question of "Računalo" with its answers side by side (spec 052). -->
<script setup lang="ts">
defineProps<{
  /** The name in `data-test`: `calc-<name>`, `calc-<name>-<k>`. */
  name: string
  label: string
  options: { value: string | number; label: string; chosen: boolean }[]
  columns: 2 | 3 | 4
  hint?: string
}>()
const emit = defineEmits<{ pick: [k: number] }>()
</script>

<template>
  <div class="ask" role="group" :aria-labelledby="`calc-${name}`" :aria-describedby="hint ? `calc-${name}-hint` : undefined" :data-test="`calc-${name}`">
    <p :id="`calc-${name}`" class="label">{{ label }}</p>
    <small v-if="hint" :id="`calc-${name}-hint`" class="hint">{{ hint }}</small>
    <div class="options" :style="{ '--columns': columns }">
      <button
        v-for="(o, k) in options"
        :key="o.value"
        type="button"
        class="option"
        :data-test="`calc-${name}-${o.value}`"
        :aria-pressed="o.chosen ? 'true' : 'false'"
        @click="emit('pick', k)"
      >
        {{ o.label }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.ask {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.label {
  margin: 0;
  font-weight: 700;
}

.hint {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.options {
  display: grid;
  grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
  gap: 4px;
  padding: 4px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.option {
  min-height: var(--button);
  min-width: 0;
  padding: 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  border: 0;
  border-radius: var(--r-s);
  background: transparent;
  color: var(--text);
  font-size: var(--t-s);
  cursor: pointer;
}

.option:hover {
  background: var(--line);
}

.option[aria-pressed='true'] {
  background: var(--navy);
  color: var(--on-navy);
  font-weight: 700;
}
</style>
