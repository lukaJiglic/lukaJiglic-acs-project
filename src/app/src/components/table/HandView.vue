<!-- The user's hand (criteria 37, 38; D92): taroks above, suits below,
     sorted; legal cards full strength, the others dimmed. Each card keeps a
     tap strip of at least 26 px, where its index shows. -->
<script setup lang="ts">
import { useElementSize } from '@vueuse/core'
import { computed, ref } from 'vue'
import CardFace from '../CardFace.vue'
import { cardLabel, handLayout, sortHand } from '../../game/cards'
import { SLOT } from '../../game/slots'

const props = defineProps<{
  hand: number[]
  /** play: a tap plays or lifts; discard: a tap moves to the tray; none: shown only. */
  mode: 'play' | 'discard' | 'none'
  legal: number[]
  canAct: boolean
  lifted: number | null
  tray: number[]
}>()
const emit = defineEmits<{ tap: [card: number] }>()

const box = ref<HTMLElement | null>(null)
const { width } = useElementSize(box)

/** A row of more than 12 cards (a declarer holding the talon) splits in two. */
const rows = computed(() => {
  const { taroks, suits } = sortHand(props.hand.filter((c) => !props.tray.includes(c)))
  const out: number[][] = []
  for (const row of [taroks, suits]) {
    if (row.length > 12) {
      const half = Math.ceil(row.length / 2)
      out.push(row.slice(0, half), row.slice(half))
    } else if (row.length) out.push(row)
  }
  return out
})

const inner = computed(() => (width.value || 344))
const cardW = computed(() => handLayout(inner.value, 12).cardW)
const step = (n: number) => handLayout(inner.value, n).step

function slotOf(card: number): number | null {
  if (props.mode === 'play') return SLOT.play(card)
  if (props.mode === 'discard') return SLOT.discard(card)
  return null
}
const enabled = (card: number) => {
  const s = slotOf(card)
  return props.canAct && s !== null && props.legal.includes(s)
}
</script>

<template>
  <div ref="box" class="hand" data-test="hand" :style="{ '--card-w': `${cardW}px` }">
    <div v-for="(row, r) in rows" :key="r" class="row" :data-test="`hand-row-${r}`">
      <button
        v-for="(card, k) in row"
        :key="card"
        type="button"
        class="hand-card"
        :class="{ dim: mode !== 'none' && !legal.includes(slotOf(card) ?? -1), lifted: lifted === card }"
        :style="{ marginLeft: k === 0 ? '0px' : `${step(row.length) - cardW}px` }"
        :data-card="card"
        :data-slot="slotOf(card) ?? undefined"
        :disabled="!enabled(card)"
        :aria-label="cardLabel(card)"
        :aria-pressed="lifted === card ? 'true' : undefined"
        @click="emit('tap', card)"
      >
        <CardFace :card="card" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.hand {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px 8px 4px;
  min-width: 0;
}

.row {
  display: flex;
  align-items: flex-end;
  min-height: calc(var(--card-w) * 1.5);
}

.hand-card {
  flex: none;
  width: var(--card-w);
  padding: 0;
  border: 0;
  background: none;
  cursor: pointer;
  transition: translate 0.12s ease;
}

.hand-card:disabled {
  cursor: default;
}

.hand-card.dim {
  filter: saturate(0.4) brightness(0.92);
  opacity: 0.55;
}

.hand-card.lifted {
  translate: 0 -12px;
}
</style>
