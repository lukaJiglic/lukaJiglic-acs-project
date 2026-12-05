<!-- A bot seat (criterion 36): level, cards left, tricks taken, marks, the last call as a bubble. -->
<script setup lang="ts">
import { computed } from 'vue'
import CardFace from '../CardFace.vue'
import { lastSay } from '../../game/bubbles'
import { t, type Key } from '../../i18n'
import type { UserView } from '../../engine/types'

const props = defineProps<{ seat: number; view: UserView; level: 'random' | 'rules' | 'net' }>()

// The calls stay until the first card is played, so a call that starts the
// play at once (a forehand's klop) is still seen.
const playing = computed(
  () => props.view.phase === 'over' || (props.view.phase === 'play' && (props.view.tricks.length > 0 || props.view.current.length > 0)),
)
const bubble = computed(() => (playing.value ? null : lastSay(props.view, props.seat)))
const declarer = computed(() => props.view.declarer === props.seat)
// The partner mark only once the engine makes the partner public (berač has none).
const partner = computed(() => props.view.partner === props.seat)
const dealer = computed(() => props.view.dealer === props.seat)
const forehand = computed(() => props.view.forehand === props.seat && props.view.phase === 'bidding')
</script>

<template>
  <div class="seat" :data-test="`seat-${seat}`" :class="{ active: view.toAct === seat }">
    <div class="name">
      <span class="who">{{ t(`seat.${seat}` as Key) }}</span>
      <span class="level">{{ t(`level.short.${level}` as Key) }}</span>
    </div>
    <div class="counts">
      <span data-test="cards-left">{{ t('table.cardsLeft', { n: view.handSizes[seat] }) }}</span>
      <span data-test="tricks-taken">{{ t('table.tricksTaken', { n: view.tricksTaken[seat] }) }}</span>
    </div>
    <div class="marks">
      <span v-if="declarer" class="mark declarer" data-test="mark-declarer">{{ t('table.declarer') }}</span>
      <span v-if="partner" class="mark partner" data-test="mark-partner">{{ t('table.partner') }}</span>
      <span v-if="dealer" class="mark" data-test="mark-dealer">{{ t('table.dealer') }}</span>
      <span v-if="forehand" class="mark" data-test="mark-forehand">{{ t('table.forehand') }}</span>
    </div>
    <div v-if="declarer && view.shownDiscards.length" class="shown" data-test="shown-discards">
      <span v-for="c in view.shownDiscards" :key="c" class="mini"><CardFace :card="c" /></span>
    </div>
    <span v-if="bubble" class="bubble" data-test="bubble">{{ bubble }}</span>
  </div>
</template>

<style scoped>
.seat {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  max-width: 132px;
  padding: 6px 8px;
  border: 1px solid var(--ink-10);
  border-radius: 8px;
  background: var(--chalk);
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--ink);
}

.seat.active {
  border-color: var(--clay);
  box-shadow: var(--shadow-clay-small);
}

.name {
  display: flex;
  justify-content: space-between;
  gap: 6px;
}

.who {
  font-family: var(--font-display);
  font-weight: 700;
  font-size: 14px;
  color: var(--carbon);
}

.level,
.counts {
  color: var(--stone);
}

.counts {
  display: flex;
  flex-wrap: wrap;
  column-gap: 6px;
}

.name {
  flex-wrap: wrap;
}

.marks {
  display: flex;
  flex-wrap: wrap;
  gap: 3px;
  min-height: 0;
}

.mark {
  padding: 0 5px;
  border-radius: 999px;
  border: 1px solid var(--ink-20);
  font-size: 10px;
}

.mark.declarer {
  background: var(--carbon);
  color: var(--chalk);
  border-color: var(--carbon);
}

.mark.partner {
  background: var(--sage);
  color: var(--chalk);
  border-color: var(--sage);
}

.shown {
  display: flex;
  gap: 2px;
}

.mini {
  width: 22px;
}

.bubble {
  align-self: flex-start;
  margin-top: 2px;
  padding: 2px 8px;
  border-radius: 10px;
  background: var(--parchment);
  border: 1px solid var(--ink-20);
  font-size: 12px;
  color: var(--carbon);
}
</style>
