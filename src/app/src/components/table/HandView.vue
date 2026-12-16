<!-- The user's hand (criteria 37, 38; D92): taroks above, suits below,
     sorted; playable cards raised and ringed in gold, the others dimmed
     (spec 035, criterion 9). Each card keeps a tap strip of at least 26 px,
     where its index shows. -->
<script setup lang="ts">
import { useElementSize } from '@vueuse/core'
import { computed, ref } from 'vue'
import CardFace from '../CardFace.vue'
import { cardLabel, handLayout, sortHand } from '../../game/cards'
import { SLOT } from '../../game/slots'
import { t } from '../../i18n'

const props = defineProps<{
  hand: number[]
  /** play: a tap plays or lifts; discard: a tap moves to the tray; none: shown only. */
  mode: 'play' | 'discard' | 'none'
  legal: number[]
  canAct: boolean
  lifted: number | null
  tray: number[]
  /** The slots the agent would choose (spec 025, criterion 16). */
  marks?: number[]
  /** A card that is not legal can be tapped too: the adviser says why (spec 029). */
  any?: boolean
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
const marked = (card: number) => {
  const s = slotOf(card)
  return s !== null && (props.marks ?? []).includes(s)
}

/** The card's name; the agent's choice is said too. */
const spoken = (card: number) => (marked(card) ? `${cardLabel(card)}, ${t('explain.mark')}` : cardLabel(card))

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
        :class="{
          dim: mode !== 'none' && !legal.includes(slotOf(card) ?? -1),
          legal: enabled(card),
          lifted: lifted === card,
          agent: marked(card),
        }"
        :style="{ marginLeft: k === 0 ? '0px' : `${step(row.length) - cardW}px` }"
        :data-card="card"
        :data-slot="slotOf(card) ?? undefined"
        :disabled="any ? !canAct : !enabled(card)"
        :aria-label="spoken(card)"
        :aria-pressed="lifted === card ? 'true' : undefined"
        @click="emit('tap', card)"
      >
        <CardFace :card="card" />
      </button>
      <!-- Outside the buttons: the next card would cover a word on the card. -->
      <template v-for="(card, k) in row" :key="`mark-${card}`">
        <span
          v-if="marked(card)"
          class="agent-tag"
          data-test="agent-tag"
          aria-hidden="true"
          :style="{ left: `${k * step(row.length)}px` }"
        >{{ t('explain.mark') }}</span>
      </template>
    </div>
  </div>
</template>

<style scoped>
/* The hand lies on the navy shelf of the table (template C3-B). The side
   padding stays small: a row of 12 cards needs 338 px at 360 px (criterion 38). */
.hand {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px 4px 8px;
  min-width: 0;
}

.row {
  position: relative;
  display: flex;
  align-items: flex-end;
  min-height: calc(var(--card-w) * 1.5);
}

.hand-card {
  flex: none;
  width: var(--card-w);
  padding: 0;
  border: 0;
  border-radius: var(--r-s);
  background: none;
  cursor: pointer;
  transition: translate 0.12s ease;
}

.hand-card:disabled {
  cursor: default;
}

.hand-card.dim {
  /* 0.6 keeps a navy index and a tarok numeral at 4.5:1 or more (spec 035 review). */
  opacity: 0.6;
}

/* Keyboard focus: a light ring further out, so it stays apart from the gold ring of a playable card. */
.hand-card:focus-visible {
  outline: 3px solid var(--on-navy);
  outline-offset: 6px;
}

/* Playable: raised and ringed (colour is never the only signal). */
.hand-card.legal {
  translate: 0 -8px;
}

.hand-card.legal :deep(.card-face) {
  box-shadow: 0 0 0 3px var(--gold), var(--shadow-lift);
}

/* The agent's choice (spec 025, criterion 16): a light ring around the gold
   one, and the word across the foot of the card. */
.hand-card.agent :deep(.card-face) {
  outline: 3px solid var(--on-navy);
  outline-offset: 3px;
}

.agent-tag {
  position: absolute;
  bottom: 2px;
  z-index: 2;
  padding: 0 4px;
  border-radius: var(--r-s);
  background: var(--navy);
  color: var(--on-navy);
  font-size: var(--t-s);
  font-weight: 700;
  line-height: 1.3;
  pointer-events: none;
}

/* The card picked with the first tap rises further. */
.hand-card.lifted {
  translate: 0 -20px;
}
</style>
