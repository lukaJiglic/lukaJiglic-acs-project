<!-- One card, inlined from src/assets/cards (reading 6): the text uses the app's font. -->
<script setup lang="ts">
import { computed } from 'vue'
import { cardLabel } from '../game/cards'

const raw = import.meta.glob('../../../assets/cards/svg/*.svg', { query: '?raw', import: 'default', eager: true }) as Record<
  string,
  string
>
const byIndex: Record<number, string> = {}
for (const [path, svg] of Object.entries(raw)) {
  byIndex[Number(path.split('/').pop()!.slice(0, 2))] = svg
}

const props = defineProps<{ card: number }>()
const label = computed(() => cardLabel(props.card))
/** The picture's own title is the card's name in the app's language (spec 053). */
const svg = computed(() => (byIndex[props.card] ?? '').replace(/<title>[^<]*<\/title>/, `<title>${label.value}</title>`))
</script>

<template>
  <!-- eslint-disable-next-line vue/no-v-html -- the card files are this repository's own generated SVGs -->
  <span class="card-face" role="img" :aria-label="label" :data-card="card" v-html="svg"></span>
</template>

<style scoped>
.card-face {
  display: block;
  width: 100%;
  aspect-ratio: 2 / 3;
  border-radius: 7%;
  box-shadow: var(--shadow-card);
}

.card-face :deep(svg) {
  display: block;
  width: 100%;
  height: 100%;
}
</style>
