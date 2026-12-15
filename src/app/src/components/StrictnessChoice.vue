<!-- How strict the coach is (spec 026): blago, srednje, strogo. In Settings
     and on the setup sheet of "Vodena igra". -->
<script setup lang="ts">
import { STOP_POINTS, STRICTNESS } from '../explain/judge'
import { t, type Key } from '../i18n'
import { useSettings } from '../lib/settings'

const { strictness } = useSettings()
const name = (s: string) => t(`coach.${s}` as Key)
</script>

<template>
  <div class="strictness">
    <div class="segments" role="group" :aria-label="t('coach.strictness')">
      <button
        v-for="s in STRICTNESS"
        :key="s"
        type="button"
        class="segment"
        :data-test="`strictness-${s}`"
        :aria-pressed="strictness === s ? 'true' : 'false'"
        @click="strictness = s"
      >
        {{ name(s) }}
      </button>
    </div>
    <small class="hint" data-test="strictness-hint">{{ t('coach.strictness.hint', { n: STOP_POINTS[strictness] }) }}</small>
  </div>
</template>

<style scoped>
.strictness {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.segments {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 4px;
  padding: 4px;
  border-radius: var(--r-m);
  background: var(--ground);
  box-shadow: inset 0 0 0 1px var(--line);
}

.segment {
  min-height: var(--button);
  border: 0;
  border-radius: var(--r-s);
  background: transparent;
  color: var(--text);
  cursor: pointer;
}

.segment:hover {
  background: var(--tint);
}

.segment[aria-pressed='true'] {
  background: var(--navy);
  color: var(--on-navy);
  font-weight: 700;
}

.hint {
  font-size: var(--t-s);
  color: var(--text-soft);
}
</style>
