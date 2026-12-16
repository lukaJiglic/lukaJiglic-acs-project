<!-- All 54 cards on one screen (spec 029, criteria 8 and 9; A-2): taroks in
     rows of 8, 8 and 6, then a row per suit, high to low as in the hand. A
     dimmed card can be tapped too: the engine then says why it does not fit. -->
<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { cardLabel, cardMark, isTarok, suitOf } from '../../game/cards'
import { PIP_BOX, PIPS } from '../../game/pips'
import { t } from '../../i18n'

const props = defineProps<{
  /** The cards that fit here. */
  on: readonly number[]
  /** The cards chosen so far. */
  picked?: readonly number[]
  /** The suit that was led, −1 for taroks; left out when none was. */
  led?: number | null
  busy?: boolean
}>()
const emit = defineEmits<{ tap: [card: number] }>()

const down = (from: number, n: number) => Array.from({ length: n }, (_, k) => from - k)
/** Each row with its suit, −1 for taroks. */
const ROWS = [
  { suit: -1, cards: down(21, 8) },
  { suit: -1, cards: down(13, 8) },
  { suit: -1, cards: down(5, 6) },
  ...[0, 1, 2, 3].map((suit) => ({ suit, cards: down(29 + 8 * suit, 8) })),
]

const fits = (card: number) => props.on.includes(card)
const chosen = (card: number) => props.picked?.includes(card) ?? false
const spoken = (card: number) => (fits(card) || chosen(card) ? cardLabel(card) : t('adviser.card.dim', { x: cardLabel(card) }))

// The grid opens on the suit that was led (criterion 9).
const root = ref<HTMLElement | null>(null)
watch(
  () => props.led,
  async (led) => {
    if (led === null || led === undefined) return
    await nextTick()
    for (const row of root.value?.querySelectorAll('.row.led') ?? []) row.scrollIntoView?.({ block: 'nearest' })
  },
  { immediate: true },
)
</script>

<template>
  <div ref="root" class="card-grid" data-test="card-grid">
    <div v-for="(row, r) in ROWS" :key="r" class="row" :class="{ led: led === row.suit }" :data-suit="row.suit">
      <button
        v-for="card in row.cards"
        :key="card"
        type="button"
        class="cell"
        :class="{ dim: !fits(card) && !chosen(card), picked: chosen(card), red: suitOf(card) === 0 || suitOf(card) === 1 }"
        :data-card="card"
        :data-on="fits(card) ? 'true' : 'false'"
        :aria-label="spoken(card)"
        :aria-pressed="picked ? (chosen(card) ? 'true' : 'false') : undefined"
        :disabled="busy"
        @click="emit('tap', card)"
      >
        <span class="mark" :class="{ long: isTarok(card) }" aria-hidden="true">{{ cardMark(card) }}</span>
        <svg v-if="!isTarok(card)" class="pip" :viewBox="PIP_BOX" aria-hidden="true"><path :d="PIPS[suitOf(card)]" fill="currentColor" /></svg>
      </button>
    </div>
  </div>
</template>

<style scoped>
/* Eight cells of 40 px or more at 360 px; seven rows of 42 px (criterion 8). */
.card-grid {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 0 4px;
}

.row {
  display: grid;
  grid-template-columns: repeat(8, minmax(0, 1fr));
  gap: 4px;
  border-radius: var(--r-s);
}

/* The suit that was led: a navy ring around the row. */
.row.led {
  outline: 2px solid var(--navy);
  outline-offset: 1px;
}

.cell {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 2px;
  min-width: 0;
  height: 42px;
  padding: 0;
  border: 0;
  border-radius: var(--r-s);
  background: var(--tint);
  box-shadow: inset 0 0 0 1px var(--slot);
  color: var(--text);
  font-size: var(--t-m);
  font-weight: 700;
  line-height: 1;
  cursor: pointer;
}

.cell.red {
  color: var(--red);
}

.mark.long {
  font-size: var(--t-s);
}

.pip {
  flex: none;
  width: 14px;
  height: 14px;
}

.cell:hover:not(:disabled) {
  background: var(--line);
}

/* It does not fit here: no ring, no ground. */
.cell.dim {
  background: none;
  box-shadow: none;
  opacity: 0.45;
}

.cell.picked {
  background: var(--navy);
  box-shadow: none;
  color: var(--on-navy);
}

.cell.picked:hover:not(:disabled) {
  background: var(--navy-up);
}

.cell:disabled {
  cursor: default;
}
</style>
