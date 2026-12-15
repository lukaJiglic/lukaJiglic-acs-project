<!-- The action bar (criteria 40 to 43): bids, the king call, the discard
     tray, announcements and kontra, "Igraj". Every control carries the slot
     it sends; only the engine's legal slots are enabled (criterion 4).
     At most one primary button at a time (spec 035, criterion 8). -->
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
  /** The slots the agent would choose (spec 025, criterion 16). */
  marks?: number[]
  /** The session's rules have odprti berač and barvni valat (the switch S6). */
  extraContracts?: boolean
}>()
const emit = defineEmits<{ act: [slots: number[]]; untray: [card: number]; play: []; lastTrick: [] }>()

// The ladder of D92 / SC-03 T-2: pass and the Default contracts; with the
// switch on also odprti berač (spec 037, criterion 13). Barvni valat is a
// raise, never a bid (S7 a).
const LADDER = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12]
const LADDER_EXTRA = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, SLOT.bid(9), 12]
const ladder = computed(() => (props.extraContracts ? LADDER_EXTRA : LADDER))
const phase = computed(() => props.view.phase)
const on = (slot: number) => props.canAct && props.legal.includes(slot)

const marked = (slot: number) => (props.marks ?? []).includes(slot)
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
          v-for="s in ladder"
          :key="s"
          type="button"
          class="btn btn-secondary"
          :class="{ pass: s === 0, agent: marked(s) }"
          :data-slot="s"
          :disabled="!on(s)"
          @click="emit('act', [s])"
        >
          {{ slotLabel(s) }}
          <span v-if="marked(s)" class="agent-word" data-test="agent-tag">{{ t('explain.mark') }}</span>
        </button>
      </div>
    </template>

    <template v-else-if="phase === 'kingCall'">
      <div class="grid four" data-test="kings">
        <button
          v-for="suit in [0, 1, 2, 3]"
          :key="suit"
          type="button"
          class="btn btn-secondary"
          :class="{ agent: marked(SLOT.king(suit)) }"
          :data-slot="SLOT.king(suit)"
          :disabled="!on(SLOT.king(suit))"
          @click="emit('act', [SLOT.king(suit)])"
        >
          {{ slotLabel(SLOT.king(suit)) }}
          <span v-if="ownKing(suit)" class="own" data-test="own-king">{{ t('table.ownKing') }}</span>
          <span v-if="marked(SLOT.king(suit))" class="agent-word" data-test="agent-tag">{{ t('explain.mark') }}</span>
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
          :disabled="!canAct"
          @click="emit('untray', c)"
        >
          <CardFace :card="c" />
        </button>
        <button
          type="button"
          class="btn btn-primary"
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
          class="btn btn-secondary"
          :class="{ agent: marked(s) }"
          :data-slot="s"
          :disabled="!on(s)"
          @click="emit('act', [s])"
        >
          {{ slotLabel(s, s >= 82 ? view.kontra[s - 82] : 0) }}
          <span v-if="marked(s)" class="agent-word" data-test="agent-tag">{{ t('explain.mark') }}</span>
        </button>
        <button
          type="button"
          class="btn btn-primary"
          :class="{ agent: marked(SLOT.done) }"
          :data-slot="SLOT.done"
          :disabled="!on(SLOT.done)"
          @click="emit('act', [SLOT.done])"
        >
          {{ said ? t('announce.done') : t('announce.none') }}
          <span v-if="marked(SLOT.done)" class="agent-word" data-test="agent-tag">{{ t('explain.mark') }}</span>
        </button>
      </div>
    </template>

    <template v-else-if="phase === 'play'">
      <div class="play-row">
        <button type="button" class="btn btn-secondary" data-test="last-trick" :disabled="view.tricks.length === 0" @click="emit('lastTrick')">
          {{ t('table.lastTrick') }}
        </button>
        <button
          v-if="confirmPlay"
          type="button"
          class="btn btn-primary"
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
/* The action bar sits below the table on white (template C3-B). */
.bar {
  padding: 12px 6px 16px;
  min-height: 76px;
}

.grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
}

.grid.four {
  grid-template-columns: repeat(2, 1fr);
}

/* Four buttons in a row: smaller side padding and the small size, so that
   the longer contract names fit. */
.grid .btn {
  min-width: 0;
  padding: 4px 6px;
  font-size: var(--t-s);
  line-height: 1.15;
  text-align: center;
}

.grid.four .btn {
  flex-direction: column;
  gap: 0;
  font-size: var(--t-m);
}

.own {
  display: block;
  font-size: var(--t-s);
  font-weight: 400;
  color: var(--text-soft);
}

.btn:disabled .own {
  color: inherit;
}

/* The agent's choice (spec 025, criterion 16): a ring apart from the button, and the word. */
.grid .btn.agent {
  flex-direction: column;
  gap: 0;
  outline: 3px solid var(--navy);
  outline-offset: 2px;
}

/* Keyboard focus wins over the agent's ring; the word stays. */
.grid .btn.agent:focus-visible {
  outline-color: var(--gold-dark);
}

.agent-word {
  font-size: var(--t-s);
  font-weight: 400;
}

.tray {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.tray-label {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.tray-card {
  width: 44px;
  padding: 0;
  border: 0;
  border-radius: var(--r-s);
  background: none;
  cursor: pointer;
}

.play-row {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 12px;
}
</style>
