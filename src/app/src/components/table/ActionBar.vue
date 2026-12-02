<!-- The action bar (criteria 40 to 43): bids, the king call, the discard
     tray, announcements and kontra, "Igraj". Every control carries the slot
     it sends; only the engine's legal slots are enabled (criterion 4). -->
<script setup lang="ts">
import { computed } from 'vue'
import CardFace from '../CardFace.vue'
import { KINGS } from '../../game/cards'
import { SLOT, slotLabel } from '../../game/slots'
import { t } from '../../i18n'
import type { UserView } from '../../engine/types'

const props = defineProps<{
  view: UserView
  legal: number[]
  canAct: boolean
  confirmPlay: boolean
  lifted: number | null
  tray: number[]
  /** The user has said something in this turn of the round. */
  said: boolean
}>()
const emit = defineEmits<{ act: [slots: number[]]; untray: [card: number]; play: []; lastTrick: [] }>()

// The ladder of D92 / SC-03 T-2: pass and the Default contracts (odprti berač
// and barvni valat are pinned off, D44, and never shown).
const LADDER = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12]
const phase = computed(() => props.view.phase)
const on = (slot: number) => props.canAct && props.legal.includes(slot)

const ownKing = (suit: number) => props.view.hand.includes(KINGS[suit])
const need = computed(() => props.view.packetSize ?? 0)

/** T-5: the legal announcements and kontras; "done" last. */
const roundSlots = computed(() => props.legal.filter((s) => (s >= 77 && s <= 87) || s === SLOT.barvniValat))

</script>

<template>
  <div class="bar" data-test="action-bar">
    <template v-if="phase === 'bidding' || phase === 'contractChoice'">
      <div class="grid" data-test="ladder">
        <button
          v-for="s in LADDER"
          :key="s"
          type="button"
          class="btn"
          :class="{ pass: s === 0 }"
          :data-slot="s"
          :disabled="!on(s)"
          @click="emit('act', [s])"
        >
          {{ slotLabel(s) }}
        </button>
      </div>
    </template>

    <template v-else-if="phase === 'kingCall'">
      <div class="grid four" data-test="kings">
        <button
          v-for="suit in [0, 1, 2, 3]"
          :key="suit"
          type="button"
          class="btn"
          :data-slot="SLOT.king(suit)"
          :disabled="!on(SLOT.king(suit))"
          @click="emit('act', [SLOT.king(suit)])"
        >
          {{ slotLabel(SLOT.king(suit)) }}
          <span v-if="ownKing(suit)" class="own" data-test="own-king">{{ t('table.ownKing') }}</span>
        </button>
      </div>
    </template>

    <template v-else-if="phase === 'discard' && view.declarer === 0">
      <div class="tray" data-test="tray">
        <span class="tray-label">{{ t('table.discard', { n: need }) }}</span>
        <button
          v-for="c in tray"
          :key="c"
          type="button"
          class="tray-card"
          :aria-label="t('table.discardTray')"
          @click="emit('untray', c)"
        >
          <CardFace :card="c" />
        </button>
        <button
          type="button"
          class="btn primary"
          data-test="discard-confirm"
          :disabled="!canAct || tray.length !== need"
          @click="emit('act', tray.map(SLOT.discard))"
        >
          {{ t('table.confirm') }}
        </button>
      </div>
    </template>

    <template v-else-if="phase === 'announcements' && view.toAct === 0">
      <div class="grid" data-test="announcements">
        <button
          v-for="s in roundSlots"
          :key="s"
          type="button"
          class="btn"
          :data-slot="s"
          :disabled="!on(s)"
          @click="emit('act', [s])"
        >
          {{ slotLabel(s, s >= 82 ? view.kontra[s - 82] : 0) }}
        </button>
        <button
          type="button"
          class="btn primary"
          :data-slot="SLOT.done"
          :disabled="!on(SLOT.done)"
          @click="emit('act', [SLOT.done])"
        >
          {{ said ? t('announce.done') : t('announce.none') }}
        </button>
      </div>
    </template>

    <template v-else-if="phase === 'play'">
      <div class="play-row">
        <button type="button" class="btn" data-test="last-trick" :disabled="view.tricks.length === 0" @click="emit('lastTrick')">
          {{ t('table.lastTrick') }}
        </button>
        <button
          v-if="confirmPlay"
          type="button"
          class="btn primary"
          data-test="play"
          :data-slot="lifted !== null ? SLOT.play(lifted) : undefined"
          :disabled="!canAct || lifted === null || !legal.includes(SLOT.play(lifted))"
          @click="emit('play')"
        >
          {{ t('table.play') }}
        </button>
      </div>
    </template>
  </div>
</template>

<style scoped>
.bar {
  padding: 6px 8px 10px;
  min-height: 64px;
}

.grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 6px;
}

.grid.four {
  grid-template-columns: repeat(2, 1fr);
}

.btn {
  min-height: 44px;
  padding: 4px 6px;
  border: 1px solid var(--ink-20);
  border-radius: 8px;
  background: var(--chalk);
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--carbon);
  cursor: pointer;
}

.btn:disabled {
  color: var(--stone);
  background: var(--parchment);
  opacity: 0.6;
  cursor: default;
}

.btn.pass,
.btn.primary {
  background: var(--carbon);
  color: var(--chalk);
  border-color: var(--carbon);
}

.btn.primary:not(:disabled) {
  background: var(--clay);
  border-color: var(--clay);
  box-shadow: var(--shadow-clay-small);
}

.own {
  display: block;
  font-size: 10px;
  color: var(--fired-clay);
}

.tray {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.tray-label {
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--stone);
}

.tray-card {
  width: 44px;
  padding: 0;
  border: 0;
  background: none;
  cursor: pointer;
}

.play-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}
</style>
