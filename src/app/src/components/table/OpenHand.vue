<!-- The open hand of odprti berač (spec 037, criterion 15; open point F):
     after trick 1 the declarer's cards lie face up for the rest of the deal,
     in one row across the table. The row is under the top seat, or under the
     trick on the side of a side seat, and names the seat. -->
<script setup lang="ts">
import { computed } from 'vue'
import CardFace from '../CardFace.vue'
import { sortHand } from '../../game/cards'
import { t, type Key } from '../../i18n'

const props = defineProps<{ seat: number; cards: number[] }>()

const sorted = computed(() => {
  const { taroks, suits } = sortHand(props.cards)
  return [...taroks, ...suits]
})
</script>

<template>
  <div class="open-hand" :class="`seat-${seat}`" data-test="open-hand" :data-seat="seat">
    <span class="label">{{ t('table.openHand', { who: t(`seat.${seat}` as Key) }) }}</span>
    <span class="cards">
      <span v-for="c in sorted" :key="c" class="card"><CardFace :card="c" /></span>
    </span>
  </div>
</template>

<style scoped>
.open-hand {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 8px 6px 0;
}

.open-hand.seat-1 {
  align-items: flex-start;
}

.open-hand.seat-3 {
  align-items: flex-end;
}

.label {
  font-size: var(--t-s);
  font-weight: 700;
  color: var(--gold);
}

/* Eleven cards in a row at 360 px: 28 px each with a 2 px gap. */
.cards {
  display: flex;
  gap: 2px;
  max-width: 100%;
}

.card {
  flex: 0 1 34px;
  min-width: 0;
  width: 34px;
}
</style>
