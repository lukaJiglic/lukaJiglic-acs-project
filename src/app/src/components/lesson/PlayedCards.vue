<!-- What the learner has seen of the deal so far (spec 028): the finished
     tricks, the talon that was left and the cards laid away. The number that
     a lesson asks for can be counted from here. -->
<script setup lang="ts">
import { computed } from 'vue'
import type { UserView } from '../../engine/types'
import { says } from '../../game/bubbles'
import { t, type Key } from '../../i18n'
import CardFace from '../CardFace.vue'

const props = defineProps<{
  view: UserView
  /** The bids and announcements too (spec 051, criterion 2). */
  said?: boolean
}>()
const emit = defineEmits<{ close: [] }>()

const left = computed(() => {
  const { talon, packetSize, takenPacket } = props.view
  if (!talon) return []
  if (packetSize === null || takenPacket === null) return talon
  return talon.filter((_, i) => Math.floor(i / packetSize) !== takenPacket)
})
const calls = computed(() => (props.said ? says(props.view).map((s) => t('review.bid', { seat: t(`seat.${s.seat}` as Key), contract: s.text })) : []))
const laid = computed(() => [...new Set([...props.view.ownDiscards, ...props.view.shownDiscards])])
const groups = computed(() =>
  [
    { id: 'tricks', title: t('lesson.seen.tricks'), cards: props.view.tricks.flatMap((x) => x.cards) },
    { id: 'talon', title: t('lesson.seen.talon'), cards: left.value },
    { id: 'laid', title: t('lesson.seen.laid'), cards: laid.value },
  ].filter((g) => g.cards.length > 0),
)
</script>

<template>
  <div class="sheet" role="dialog" :aria-label="t('lesson.seen')" data-test="seen-sheet">
    <section v-if="calls.length" data-test="seen-said">
      <h2>{{ t('puzzles.said') }}</h2>
      <ul class="calls">
        <li v-for="(c, k) in calls" :key="k">{{ c }}</li>
      </ul>
    </section>
    <section v-for="g in groups" :key="g.id" :data-test="`seen-${g.id}`">
      <h2>{{ g.title }}</h2>
      <div class="cards"><CardFace v-for="c in g.cards" :key="c" :card="c" /></div>
    </section>
    <button type="button" class="btn btn-secondary close" data-test="seen-close" @click="emit('close')">{{ t('table.close') }}</button>
  </div>
</template>

<style scoped>
.calls {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 16px;
  margin: 0;
  padding: 0;
  list-style: none;
  font-size: var(--t-s);
}

.sheet {
  position: fixed;
  inset: auto 0 0 0;
  z-index: 30;
  max-width: var(--column);
  max-height: 85dvh;
  overflow-y: auto;
  margin: 0 auto;
  padding: 16px 16px 0;
  border-radius: var(--r-l) var(--r-l) 0 0;
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

.sheet h2 {
  padding: 0 0 6px;
  font-size: var(--t-m);
}

/* Eight in a row: two tricks. */
.cards {
  display: grid;
  grid-template-columns: repeat(8, minmax(0, 1fr));
  gap: 4px;
  padding-bottom: 14px;
}

.close {
  position: sticky;
  bottom: 12px;
  width: 100%;
  margin-bottom: 12px;
}
</style>
