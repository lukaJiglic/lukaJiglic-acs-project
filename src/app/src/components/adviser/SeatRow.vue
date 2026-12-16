<!-- The four seats of a real table in one row (spec 029): the name, the
     marks, the tricks, and what the seat said or played last. The seat that
     is asked about is ringed. -->
<script setup lang="ts">
import { computed } from 'vue'
import CardFace from '../CardFace.vue'
import { lastSay } from '../../game/bubbles'
import { t, type Key } from '../../i18n'
import type { UserView } from '../../engine/types'

const props = defineProps<{ view: UserView; /** The seat to act, or null. */ turn: number | null }>()

const started = computed(() => props.view.tricks.length > 0 || props.view.current.length > 0)
/** The open trick; right after one is full, that trick, until the next card. */
const last = computed(() => (props.view.current.length ? null : (props.view.tricks[props.view.tricks.length - 1] ?? null)))
const cardOf = (seat: number): number | null => {
  const tr = last.value
  if (tr) return tr.cards[(seat - tr.leader + 4) % 4]
  return props.view.current.find((p) => p.seat === seat)?.card ?? null
}
const say = (seat: number) => (started.value ? null : lastSay(props.view, seat))
const marks = (seat: number) => {
  const v = props.view
  const out: { id: string; text: string; strong?: boolean }[] = []
  if (v.declarer === seat) out.push({ id: 'declarer', text: t('table.declarer'), strong: true })
  if (v.partner === seat || (seat === 0 && v.userIsPartner)) out.push({ id: 'partner', text: t('table.partner'), strong: true })
  if (!started.value && v.dealer === seat) out.push({ id: 'dealer', text: t('table.dealer') })
  if (v.phase === 'bidding' && v.forehand === seat) out.push({ id: 'forehand', text: t('table.forehand') })
  return out
}
const name = (seat: number) => t(`seat.${seat}` as Key)
</script>

<template>
  <ul class="seats" data-test="seats">
    <li v-for="s in [0, 1, 2, 3]" :key="s" class="seat" :class="{ turn: turn === s, won: last?.winner === s }" :data-test="`seat-${s}`" :aria-current="turn === s ? 'true' : undefined">
      <span class="who">{{ name(s) }}</span>
      <span v-for="m in marks(s)" :key="m.id" class="mark" :class="{ strong: m.strong }" :data-test="`mark-${m.id}`">{{ m.text }}</span>
      <span v-if="started" class="line" data-test="tricks-taken">{{ t('table.tricksTaken', { n: view.tricksTaken[s] }) }}</span>
      <span v-if="cardOf(s) !== null" class="card" :class="{ past: last }" data-test="seat-card"><CardFace :card="cardOf(s)!" /></span>
      <span v-else-if="say(s)" class="say" data-test="bubble">{{ say(s) }}</span>
      <span v-else-if="started" class="slot"></span>
    </li>
  </ul>
</template>

<style scoped>
.seats {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 4px;
  margin: 0;
  padding: 8px 6px;
  list-style: none;
}

.seat {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  min-height: 104px;
  padding: 6px 2px;
  border-radius: var(--r-m);
  font-size: var(--t-s);
  line-height: 1.2;
  color: var(--on-navy-soft);
  text-align: center;
}

.who {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--on-navy);
  font-weight: 700;
}

/* Who is asked about: gold and a ring, as the turn at the table. */
.seat.turn {
  background: var(--navy-up);
  box-shadow: inset 0 0 0 2px var(--gold);
}

.seat.turn .who {
  color: var(--gold);
}

.mark {
  padding: 0 6px;
  border-radius: var(--r-s);
  background: var(--navy-up);
}

.mark.strong {
  background: var(--on-navy);
  color: var(--text);
  font-weight: 700;
}

.say {
  color: var(--on-navy);
}

/* On one line, whatever marks stand above. */
.card,
.slot {
  width: 42px;
  margin-top: auto;
}

.slot {
  height: 63px;
  border: 1px dashed var(--slot);
  border-radius: var(--r-s);
}

/* The trick before: it waits for the next card. */
.card.past {
  opacity: 0.6;
}

.seat.won .card.past {
  opacity: 1;
}

.seat.won .card :deep(.card-face) {
  outline: 2px solid var(--on-navy);
  outline-offset: 2px;
}
</style>
