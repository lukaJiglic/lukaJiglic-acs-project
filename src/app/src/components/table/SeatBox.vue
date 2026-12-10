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
// The avatar shows the first letter of the seat's name (template C3-B).
const initial = computed(() => t(`seat.${props.seat}` as Key).charAt(0))
</script>

<template>
  <div class="seat" :data-test="`seat-${seat}`" :class="{ active: view.toAct === seat, partner }">
    <div class="name">
      <span class="av" aria-hidden="true">{{ initial }}</span>
      <span class="label">
        <span class="who">{{ t(`seat.${seat}` as Key) }}</span>
        <span class="level">{{ t(`level.short.${level}` as Key) }}</span>
      </span>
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
/* A seat on the navy table (template C3-B): a round avatar on --navy-up,
   the name, and soft lines below. The partner has a gold ring and a word. */
.seat {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  max-width: 140px;
  padding: 4px;
  font-size: var(--t-s);
  line-height: 1.2;
  color: var(--on-navy);
}

.name {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.av {
  flex: none;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-weight: 700;
  background: var(--navy-up);
  color: var(--on-navy);
  border: 2px solid transparent;
}

/* Whose turn: the avatar turns light (the strip says it in words too). */
.seat.active .av {
  background: var(--on-navy);
  color: var(--text);
}

.seat.partner .av {
  border-color: var(--gold);
}

.label {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.who {
  font-weight: 700;
}

.level,
.counts {
  color: var(--on-navy-soft);
}

.counts {
  display: flex;
  flex-wrap: wrap;
  column-gap: 8px;
}

/* The side seats stack the avatar over the name; the right one aligns right. */
[data-test='seat-1'] .name,
[data-test='seat-3'] .name {
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
}

[data-test='seat-3'] {
  align-items: flex-end;
  text-align: right;
}

[data-test='seat-3'] .name,
[data-test='seat-3'] .label {
  align-items: flex-end;
}

[data-test='seat-3'] .counts,
[data-test='seat-3'] .marks {
  justify-content: flex-end;
}

.marks {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.mark {
  padding: 0 6px;
  border-radius: var(--r-s);
  background: var(--navy-up);
  color: var(--on-navy-soft);
}

.mark.declarer {
  background: var(--on-navy);
  color: var(--text);
  font-weight: 700;
}

.mark.partner {
  color: var(--gold);
  font-weight: 700;
  box-shadow: inset 0 0 0 2px var(--gold);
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
  padding: 2px 8px;
  border-radius: var(--r-m);
  background: var(--on-navy);
  color: var(--text);
  font-weight: 700;
}

[data-test='seat-3'] .bubble {
  align-self: flex-end;
}
</style>
