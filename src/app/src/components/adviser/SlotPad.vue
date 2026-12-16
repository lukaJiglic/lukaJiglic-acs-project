<!-- What a seat says at a real table (spec 029, A-3, A-4, A-6): bids, the
     called king, announcements and kontras. The bids that do not fit are
     dimmed and can be tapped: the engine says why. Silence in the round of
     announcements is one tap (criterion 12). -->
<script setup lang="ts">
import { computed } from 'vue'
import { SLOT, slotLabel } from '../../game/slots'
import { t } from '../../i18n'
import type { UserView } from '../../engine/types'

const props = defineProps<{
  view: UserView
  slots: readonly number[]
  busy?: boolean
  /** The seat has said something in this turn of the round. */
  said?: boolean
  extraContracts?: boolean
  /** The agent's slots and the learner's intended ones. */
  marks?: readonly number[]
  own?: readonly number[]
  /** Another button on the screen is the primary one. */
  quiet?: boolean
}>()
const emit = defineEmits<{ act: [slot: number] }>()

const LADDER = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12]
const LADDER_EXTRA = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, SLOT.bid(9), 12]
const bidding = computed(() => props.view.phase === 'bidding')
const buttons = computed(() => {
  if (bidding.value) return props.extraContracts ? LADDER_EXTRA : LADDER
  return props.slots.filter((s) => s !== SLOT.done)
})
const done = computed(() => props.slots.includes(SLOT.done))
const fits = (s: number) => props.slots.includes(s)
const label = (s: number) => slotLabel(s, s >= SLOT.kontra(0) && s <= SLOT.kontra(5) ? props.view.kontra[s - SLOT.kontra(0)] : 0)
const tag = (s: number) =>
  [props.marks?.includes(s) ? t('explain.mark') : '', props.own?.includes(s) ? t('coach.own') : ''].filter(Boolean).join(' · ')
</script>

<template>
  <div class="pad" :class="{ two: view.phase === 'kingCall' }" data-test="slot-pad">
    <button
      v-if="done"
      type="button"
      class="btn wide"
      :class="[quiet ? 'btn-secondary' : 'btn-primary', { agent: marks?.includes(SLOT.done) }]"
      :data-slot="SLOT.done"
      :disabled="busy"
      @click="emit('act', SLOT.done)"
    >
      {{ said ? t('announce.done') : t('announce.none') }}
      <span v-if="tag(SLOT.done)" class="tag">{{ tag(SLOT.done) }}</span>
    </button>
    <button
      v-for="s in buttons"
      :key="s"
      type="button"
      class="btn btn-secondary"
      :class="{ dim: !fits(s), agent: marks?.includes(s) }"
      :data-slot="s"
      :data-on="fits(s) ? 'true' : 'false'"
      :disabled="busy"
      @click="emit('act', s)"
    >
      {{ label(s) }}
      <span v-if="tag(s)" class="tag">{{ tag(s) }}</span>
    </button>
  </div>
</template>

<style scoped>
.pad {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  padding: 0 6px;
}

.pad.two {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.pad .btn {
  flex-direction: column;
  gap: 0;
  min-width: 0;
  padding: 4px 6px;
  line-height: 1.15;
  text-align: center;
}

.wide {
  grid-column: 1 / -1;
}

.btn.dim {
  color: var(--text-soft);
  box-shadow: inset 0 0 0 1px var(--line);
  font-weight: 400;
}

.btn.agent {
  outline: 3px solid var(--navy);
  outline-offset: 2px;
}

.btn.agent:focus-visible {
  outline-color: var(--gold-dark);
}

.tag {
  font-size: var(--t-s);
  font-weight: 400;
}
</style>
