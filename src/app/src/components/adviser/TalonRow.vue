<!-- The talon of a real table (spec 029, A-5): the cards entered so far in
     their packets; then each packet is a button for the one taken. -->
<script setup lang="ts">
import { computed } from 'vue'
import CardFace from '../CardFace.vue'
import { SLOT } from '../../game/slots'
import { t } from '../../i18n'

const props = defineProps<{
  cards: readonly number[]
  size: number
  /** The packets that can be taken now. */
  slots: readonly number[]
  busy?: boolean
  marks?: readonly number[]
  own?: readonly number[]
}>()
const emit = defineEmits<{ packet: [slot: number] }>()

const packets = computed(() =>
  Array.from({ length: 6 / props.size }, (_, i) => ({
    slot: SLOT.packet(i),
    n: i + 1,
    cards: Array.from({ length: props.size }, (_, k) => props.cards[i * props.size + k] ?? null),
  })),
)
const tag = (slot: number) =>
  [props.marks?.includes(slot) ? t('explain.mark') : '', props.own?.includes(slot) ? t('coach.own') : ''].filter(Boolean).join(' · ')
</script>

<template>
  <div class="talon" data-test="talon">
    <button
      v-for="p in packets"
      :key="p.slot"
      type="button"
      class="packet"
      :class="{ on: slots.includes(p.slot), agent: marks?.includes(p.slot) }"
      :data-slot="p.slot"
      :disabled="busy || !slots.includes(p.slot)"
      :aria-label="t('packet', { n: p.n })"
      @click="emit('packet', p.slot)"
    >
      <span class="cards">
        <template v-for="(c, k) in p.cards" :key="k">
          <span v-if="c !== null" class="card"><CardFace :card="c" /></span>
          <span v-else class="card empty" data-test="talon-empty"></span>
        </template>
      </span>
      <span v-if="tag(p.slot)" class="tag" data-test="packet-tag">{{ tag(p.slot) }}</span>
    </button>
  </div>
</template>

<style scoped>
.talon {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 6px;
  padding: 0 6px 8px;
}

.packet {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  min-width: var(--target);
  padding: 4px;
  border: 0;
  border-radius: var(--r-m);
  background: transparent;
  color: var(--on-navy);
  font-size: var(--t-s);
  cursor: pointer;
}

.packet:disabled {
  cursor: default;
}

.packet.on {
  background: var(--navy-up);
  box-shadow: inset 0 0 0 2px var(--gold);
}

.packet.agent {
  outline: 3px solid var(--on-navy);
  outline-offset: 1px;
}

.cards {
  display: flex;
  gap: 2px;
}

.card {
  width: 36px;
}

.card.empty {
  height: 54px;
  border: 1px dashed var(--slot);
  border-radius: var(--r-s);
}
</style>
