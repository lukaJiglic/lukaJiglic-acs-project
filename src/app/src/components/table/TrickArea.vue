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

const props = defineProps<{ view: UserView; pause: Pause | null; legal: number[]; canAct: boolean }>()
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

/** T-4: the talon in packets of the contract size, while the engine shows it. */
const packets = computed(() => {
  const talon = props.view.talon
  const size = props.view.packetSize
  if (!talon || !size || !['talonPick', 'discard'].includes(props.view.phase)) return []
  const out: { index: number; cards: number[] }[] = []
  for (let i = 0; i < 6 / size; i++) out.push({ index: i, cards: talon.slice(i * size, i * size + size) })
  return out
})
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
    const els = Object.values(cardEls.value).filter((e): e is HTMLElement => !!e)
    const to = AWAY[positionOf(p.trick.winner)]
    gsap.to(els, { x: to.x * 0.8, y: to.y * 0.8, opacity: 0, duration: 0.3, ease: 'power2.in', delay: p.tap ? 0.6 : 0.45 })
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
        :class="{ taken: view.takenPacket === p.index }"
        :disabled="!canAct || !legal.includes(SLOT.packet(p.index))"
        :aria-label="t('packet', { n: p.index + 1 })"
        @click="emit('packet', SLOT.packet(p.index))"
      >
        <span v-for="c in p.cards" :key="c" class="talon-card"><CardFace :card="c" /></span>
      </button>
    </div>
    <p v-else-if="showTalonLine" class="talon-hidden">{{ t('table.talonHidden') }}</p>

    <div v-else class="trick" data-test="trick">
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
      <button v-if="pause?.tap" type="button" class="tap" data-test="tap-to-go" @click="emit('tap')">{{ t('table.tapToGo') }}</button>
    </div>
  </div>
</template>

<style scoped>
.centre {
  position: relative;
  flex: 1;
  min-height: 220px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.trick {
  position: relative;
  width: 156px;
  height: 196px;
}

.slot {
  position: absolute;
  width: 48px;
}

.slot-card {
  width: 100%;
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

.slot.lead::after {
  content: '';
  position: absolute;
  left: 50%;
  top: -7px;
  width: 6px;
  height: 6px;
  margin-left: -3px;
  border-radius: 50%;
  background: var(--clay);
}

.slot.winner .slot-card {
  outline: 3px solid var(--clay);
  outline-offset: 1px;
  border-radius: 6px;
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
  bottom: -48px;
  min-height: 44px;
  border: 1px solid var(--ink-20);
  border-radius: 8px;
  background: var(--chalk);
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--ink);
  cursor: pointer;
}

.talon {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 10px;
  max-width: 320px;
}

.packet {
  display: flex;
  gap: 2px;
  padding: 4px;
  border: 1px solid var(--ink-20);
  border-radius: 8px;
  background: var(--chalk);
  cursor: pointer;
}

.packet:disabled {
  cursor: default;
}

.packet.taken {
  outline: 2px solid var(--clay);
}

.talon-card {
  width: 40px;
}

.talon-hidden {
  font-family: var(--font-mono);
  font-size: 13px;
  color: var(--stone);
}
</style>
