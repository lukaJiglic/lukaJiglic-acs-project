<!-- What each seat writes, line by line (SC-05; also in "Računalo", spec 052).
     Every number is one of the score parts of the result. -->
<script setup lang="ts">
import type { DealResult } from '../../engine/types'
import { resultLines } from '../../game/result'
import { signed, t, type Key } from '../../i18n'

defineProps<{ result: DealResult }>()
const lineText = (l: ReturnType<typeof resultLines>[number]) => t(l.key, l.params)
</script>

<template>
  <div class="seats">
    <div v-for="s in [0, 1, 2, 3]" :key="s" class="seat-lines" :data-test="`lines-${s}`">
      <h3>
        {{ t(`seat.${s}` as Key) }}
        <span v-if="result.doubled[s]" class="radelc" data-test="radelc">{{ t('result.radelc') }}</span>
      </h3>
      <ul>
        <li v-for="l in resultLines(result, s)" :key="l.key" data-test="line">
          <span>{{ lineText(l) }}</span><span class="num" :class="{ neg: l.value < 0 }">{{ signed(l.value) }}</span>
        </li>
      </ul>
      <p class="entry" data-test="entry">
        <span>{{ t('result.entry') }}</span><span class="num" :class="{ neg: result.entries[s] < 0 }">{{ signed(result.entries[s]) }}</span>
      </p>
    </div>
  </div>
</template>

<style scoped>
.seats {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.seat-lines {
  padding: 8px 12px;
  border-radius: var(--r-m);
  background: var(--tint);
}

h3 {
  font-size: var(--t-m);
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 4px;
}

.radelc {
  font-size: var(--t-s);
  font-weight: 400;
  color: var(--text-soft);
}

ul {
  list-style: none;
  margin: 4px 0;
  padding: 0;
  font-size: var(--t-s);
}

li,
.entry {
  display: flex;
  justify-content: space-between;
  gap: 8px;
}

.entry {
  margin: 0;
  padding-top: 4px;
  border-top: 1px solid var(--line);
  font-weight: 700;
  font-size: var(--t-m);
}
</style>
