<!-- The table of a lesson (spec 028), of a puzzle and of the bidding practice
     (spec 051): the learner's view, the cards of the page on the shelf, the
     hand and the actions. What is lifted or laid aside lives here. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import CardFace from '../CardFace.vue'
import ActionBar from '../table/ActionBar.vue'
import HandView from '../table/HandView.vue'
import SeatBox from '../table/SeatBox.vue'
import TrickArea from '../table/TrickArea.vue'
import type { LessonState } from '../../engine/types'
import { SLOT } from '../../game/slots'
import { t, type Key } from '../../i18n'
import { useSettings } from '../../lib/settings'
import type { Pause } from '../../stores/game'
import type { Level } from '../../stores/table'

const props = defineProps<{
  title: string
  table: LessonState | null
  /** The learner may answer. */
  canAct: boolean
  /** A question stands, or its answer; else the hand is only shown. */
  stage: 'ask' | 'answered' | 'idle'
  /** The bots' name at the seats. */
  level: Level
  marks?: number[]
  pause?: Pause | null
  extraContracts?: boolean
  /** Another one: nothing stays lifted. */
  turn: number | string
}>()
const emit = defineEmits<{ act: [slots: number[]]; back: [] }>()

const { confirmPlay } = useSettings()
const view = computed(() => props.table?.view ?? null)
const legal = computed(() => props.table?.legal ?? [])

/** The first line of the shelf: the contract, the called king and the declarer. */
const contract = computed(() => {
  const v = view.value
  if (!v || v.contract === null) return t('table.contractNone')
  const parts = [t(`contract.${v.contract}` as Key)]
  if (v.calledKing !== null) parts.push(t(`king.${(v.calledKing - 29) / 8}` as Key))
  if (v.declarer !== null) parts.push(t('lesson.declarer', { who: t(`seat.${v.declarer}` as Key) }))
  return parts.join(' · ')
})

const lifted = ref<number | null>(null)
const tray = ref<number[]>([])
const lastTrick = ref(false)
watch(
  () => props.turn,
  () => {
    lifted.value = null
    tray.value = []
    lastTrick.value = false
  },
)

const handMode = computed(() => {
  if (props.stage === 'idle' || !view.value) return 'none'
  if (view.value.phase === 'play') return 'play'
  return view.value.phase === 'discard' && view.value.declarer === 0 ? 'discard' : 'none'
})
function tap(card: number) {
  if (!props.canAct) return
  if (handMode.value === 'discard') {
    if (tray.value.length < (view.value!.packetSize ?? 0) && legal.value.includes(SLOT.discard(card))) tray.value.push(card)
    return
  }
  const slot = SLOT.play(card)
  if (!legal.value.includes(slot)) return
  if (!confirmPlay.value || lifted.value === card) emit('act', [slot])
  else lifted.value = card
}
function act(slots: number[]) {
  tray.value = []
  emit('act', slots)
}
/** The learner has said something in this turn of the round: nobody spoke after it. */
const said = computed(() => {
  const last = view.value?.events.at(-1)
  return last?.seat === 0 && ['announce', 'kontra', 'barvniValat'].includes(last.kind)
})
const lastCards = computed(() => view.value?.tricks[view.value.tricks.length - 1] ?? null)
</script>

<template>
  <div class="table" data-test="lesson">
    <header class="status on-navy">
      <button type="button" class="icon" data-test="back" :aria-label="t('nav.back')" @click="emit('back')">←</button>
      <h1 class="title" data-test="lesson-title">{{ title }}</h1>
      <slot name="head" />
    </header>

    <div class="felt" data-test="page">
      <div v-if="view" class="board on-navy">
        <div class="seat-top"><SeatBox :seat="2" :view="view" :level="level" /></div>
        <div class="middle">
          <SeatBox :seat="1" :view="view" :level="level" />
          <TrickArea :view="view" :pause="pause ?? null" :legal="legal" :can-act="canAct" :marks="marks ?? []" @packet="(s) => act([s])" />
          <SeatBox :seat="3" :view="view" :level="level" />
        </div>

        <div class="shelf">
          <p class="strip" data-test="lesson-contract">{{ contract }}</p>
          <slot />
          <HandView :hand="view.hand" :mode="handMode" :legal="legal" :can-act="canAct" :lifted="lifted" :tray="tray" :marks="marks ?? []" @tap="tap" />
        </div>
      </div>

      <slot name="foot" />
      <ActionBar
        v-if="view && stage === 'ask'"
        :view="view"
        :legal="legal"
        :can-act="canAct"
        :confirm-play="confirmPlay"
        :lifted="lifted"
        :tray="tray"
        :said="said"
        :extra-contracts="extraContracts"
        @act="act"
        @untray="(c) => tray.splice(tray.indexOf(c), 1)"
        @play="lifted !== null && act([SLOT.play(lifted)])"
        @last-trick="lastTrick = true"
      />
    </div>

    <div v-if="lastTrick && lastCards" class="sheet" data-test="last-trick-sheet" @click="lastTrick = false">
      <h2>{{ t('table.lastTrick') }}</h2>
      <div class="last">
        <div v-for="(c, k) in lastCards.cards" :key="c" class="last-card" :class="{ win: (lastCards.leader + k) % 4 === lastCards.winner }">
          <CardFace :card="c" />
          <span>{{ t(`seat.${(lastCards.leader + k) % 4}` as Key) }}</span>
        </div>
      </div>
      <button type="button" class="btn btn-secondary">{{ t('table.close') }}</button>
    </div>
  </div>
</template>

<style scoped>
/* The table as in Play: a navy bar, the navy board, the actions on white. */
.table {
  position: relative;
  overflow-x: clip;
  max-width: var(--column);
  margin: 0 auto;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
}

.status {
  display: flex;
  align-items: center;
  gap: 4px;
  height: 52px;
  padding: 0 4px;
  background: var(--navy);
  color: var(--on-navy);
}

.icon {
  flex: none;
  width: var(--target);
  height: var(--target);
  border: 0;
  border-radius: var(--r-m);
  background: transparent;
  color: var(--on-navy);
  font-size: var(--t-l);
  cursor: pointer;
}

.icon:hover {
  background: var(--navy-up);
}

.title {
  flex: 1;
  min-width: 0;
  font-size: var(--t-m);
  font-weight: 700;
}

.felt {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  padding-top: 8px;
}

.board {
  margin: 0 6px;
  border-radius: var(--r-l);
  background: var(--navy);
  color: var(--on-navy);
}

.seat-top {
  display: flex;
  justify-content: center;
  padding-top: 8px;
}

.middle {
  display: grid;
  grid-template-columns: 82px minmax(0, 1fr) 82px;
  align-items: center;
  gap: 4px;
  padding: 0 6px;
}

.shelf {
  margin-top: 8px;
  border-top: 1px solid var(--navy-up);
}

.strip {
  margin: 0;
  padding: 8px 10px 0;
  font-size: var(--t-s);
  color: var(--on-navy-soft);
}

/* The last trick floats over the page: white, a shadow, no border. */
.sheet {
  position: fixed;
  inset: auto 0 0 0;
  z-index: 30;
  max-width: var(--column);
  margin: 0 auto;
  padding: 16px 16px 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  border-radius: var(--r-l) var(--r-l) 0 0;
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

.sheet h2 {
  font-size: var(--t-l);
}

.last {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
}

.last-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.last-card.win {
  color: var(--text);
  font-weight: 700;
}

.last-card.win :deep(.card-face) {
  outline: 3px solid var(--navy);
  outline-offset: 2px;
}
</style>
