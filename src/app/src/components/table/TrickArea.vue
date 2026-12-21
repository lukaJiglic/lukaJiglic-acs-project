<!-- The centre of the table (criteria 42, 44, 45): the talon in T-4, the trick in T-6 and T-7. -->
<script setup lang="ts">
import { gsap } from 'gsap'
import { computed, nextTick, ref, watch } from 'vue'
import CardFace from '../CardFace.vue'
import { positionOf, type Position } from '../../game/seats'
import { SLOT } from '../../game/slots'
import { t } from '../../i18n'
import { prefersReducedMotion } from '../../lib/motion'
import type { Pause } from '../../stores/game'
import type { UserView } from '../../engine/types'

const props = defineProps<{ view: UserView; pause: Pause | null; legal: number[]; canAct: boolean; marks?: number[]; hold?: boolean }>()
const emit = defineEmits<{ packet: [slot: number]; tap: [] }>()

/** The cards on the table: the paused finished trick, or the current one. */
const shown = computed(() => {
  if (props.pause) {
    const tr = props.pause.trick
    return tr.cards.map((card, k) => ({ seat: (tr.leader + k) % 4, card, lead: k === 0, winner: (tr.leader + k) % 4 === tr.winner }))
  }
  return props.view.current.map((p, k) => ({ ...p, lead: k === 0, winner: false }))
})
const gift = computed(() => props.pause?.trick.gift ?? null)

/** The places of the trick still empty in play: drawn as dashed outlines (template C3-B). */
const PLACES: Position[] = ['bottom', 'left', 'top', 'right']
const empty = computed(() => {
  if (props.pause || props.view.phase !== 'play') return []
  const taken = new Set(shown.value.map((c) => positionOf(c.seat)))
  return PLACES.filter((p) => !taken.has(p))
})

/** T-4: the talon in packets of the contract size, while the engine shows it. */
const packets = computed(() => {
  const talon = props.view.talon
  const size = props.view.packetSize
  if (!talon || !size || !['talonPick', 'discard'].includes(props.view.phase)) return []
  const out: { index: number; cards: number[] }[] = []
  for (let i = 0; i < 6 / size; i++) out.push({ index: i, cards: talon.slice(i * size, i * size + size) })
  return out
})
/** The packet the agent would take (spec 025, criterion 16). */
const marked = (index: number) => (props.marks ?? []).includes(SLOT.packet(index))
const packetName = (index: number) => t(marked(index) ? 'packet.agent' : 'packet', { n: index + 1 })

const showTalonLine = computed(() => props.view.phase === 'talonPick' && !props.view.talon)

const cardEls = ref<Record<string, HTMLElement | null>>({})

const AWAY: Record<Position, { x: number; y: number }> = {
  bottom: { x: 0, y: 120 },
  left: { x: -140, y: 0 },
  top: { x: 0, y: -120 },
  right: { x: 140, y: 0 },
}

// GSAP: a played card flies in from its seat; a finished trick goes to its winner.
watch(
  () => props.view.current.length,
  async (n, old) => {
    if (n <= (old ?? 0) || prefersReducedMotion()) return
    await nextTick()
    const last = props.view.current[n - 1]
    const el = cardEls.value[`c${last.seat}`]
    if (el) gsap.from(el, { ...AWAY[positionOf(last.seat)], opacity: 0, duration: 0.3, ease: 'power2.out' })
  },
)

watch(
  () => props.pause,
  async (p) => {
    if (!p || prefersReducedMotion()) return
    await nextTick()
    // Under an open rule card (spec 028), and at "počasi" until the tap, the finished trick stays where it is.
    if (props.hold || p.tap) return
    const els = Object.values(cardEls.value).filter((e): e is HTMLElement => !!e)
    const to = AWAY[positionOf(p.trick.winner)]
    gsap.to(els, { x: to.x * 0.8, y: to.y * 0.8, opacity: 0, duration: 0.3, ease: 'power2.in', delay: 0.45 })
  },
)
</script>

<template>
  <div class="centre" data-test="trick-area">
    <div v-if="packets.length" class="talon" data-test="talon">
      <button
        v-for="p in packets"
        :key="p.index"
        type="button"
        class="packet"
        :data-slot="SLOT.packet(p.index)"
        :data-test="`packet-${p.index}`"
        :class="{ taken: view.takenPacket === p.index, agent: marked(p.index) }"
        :disabled="!canAct || !legal.includes(SLOT.packet(p.index))"
        :aria-label="packetName(p.index)"
        @click="emit('packet', SLOT.packet(p.index))"
      >
        <span v-for="c in p.cards" :key="c" class="talon-card"><CardFace :card="c" /></span>
        <span v-if="marked(p.index)" class="agent-tag" data-test="agent-tag">{{ t('explain.mark') }}</span>
      </button>
    </div>
    <p v-else-if="showTalonLine" class="talon-hidden">{{ t('table.talonHidden') }}</p>

    <div v-else class="trick" data-test="trick">
      <div v-for="p in empty" :key="`empty-${p}`" class="empty" :class="`at-${p}`" aria-hidden="true"></div>
      <div
        v-for="c in shown"
        :key="`${c.seat}-${c.card}`"
        class="slot"
        :class="[`at-${positionOf(c.seat)}`, { lead: c.lead, winner: pause && c.winner }]"
        :data-test="`trick-${positionOf(c.seat)}`"
        :data-seat="c.seat"
      >
        <div :ref="(el) => (cardEls[`c${c.seat}`] = el as HTMLElement | null)" class="slot-card">
          <CardFace :card="c.card" />
        </div>
      </div>
      <div v-if="gift !== null" class="gift" data-test="klop-gift"><CardFace :card="gift" /></div>
      <button v-if="pause?.tap" type="button" class="tap btn btn-secondary" data-test="tap-to-go" @click="emit('tap')">{{ t('table.tapToGo') }}</button>
    </div>
  </div>
</template>

<style scoped>
/* The centre of the navy table (template C3-B): cards in the trick, empty
   places as dashed --slot outlines, the talon packets on --navy-up. */
.centre {
  position: relative;
  flex: 1;
  min-height: 220px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--on-navy);
}

.trick {
  position: relative;
  width: 156px;
  height: 196px;
}

.slot,
.empty {
  position: absolute;
  width: 48px;
}

.slot-card {
  width: 100%;
}

.empty {
  aspect-ratio: 2 / 3;
  border: 2px dashed var(--slot);
  border-radius: var(--r-s);
}

.at-bottom {
  left: 54px;
  bottom: 0;
}

.at-top {
  left: 54px;
  top: 0;
}

.at-left {
  left: 0;
  top: 62px;
}

.at-right {
  right: 0;
  top: 62px;
}

/* The lead card: a small dot above it. */
.slot.lead::after {
  content: '';
  position: absolute;
  left: 50%;
  top: -8px;
  width: 6px;
  height: 6px;
  margin-left: -3px;
  border-radius: 50%;
  background: var(--on-navy-soft);
}

/* The winner of a finished trick: a light ring. */
.slot.winner .slot-card {
  outline: 3px solid var(--on-navy);
  outline-offset: 2px;
  border-radius: var(--r-s);
}

.gift {
  position: absolute;
  right: -34px;
  bottom: 6px;
  width: 32px;
  transform: rotate(8deg);
}

.tap {
  position: absolute;
  left: -40px;
  right: -40px;
  bottom: -56px;
}

.talon {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 12px;
  max-width: 320px;
}

.packet {
  position: relative;
  display: flex;
  gap: 2px;
  padding: 6px;
  border: 0;
  border-radius: var(--r-m);
  background: var(--navy-up);
  cursor: pointer;
}

/* A packet the user may take: ringed in gold, like a playable card. */
.packet:not(:disabled) {
  box-shadow: 0 0 0 3px var(--gold);
}

.packet.agent {
  outline: 3px solid var(--on-navy);
  outline-offset: 3px;
}

/* Keyboard focus wins over the agent's ring; the word stays. */
.packet.agent:focus-visible {
  outline-color: var(--gold);
}

.agent-tag {
  position: absolute;
  left: 6px;
  bottom: 2px;
  padding: 0 4px;
  border-radius: var(--r-s);
  background: var(--navy);
  color: var(--on-navy);
  font-size: var(--t-s);
  font-weight: 700;
  line-height: 1.3;
}

.packet:disabled {
  cursor: default;
}

.packet.taken {
  outline: 3px solid var(--on-navy);
  outline-offset: 2px;
}

.talon-card {
  width: 40px;
}

.talon-hidden {
  font-size: var(--t-s);
  color: var(--on-navy-soft);
}
</style>
