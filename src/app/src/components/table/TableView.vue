<!-- SC-03 Table in Play mode (criteria 34 to 47): status bar, the three bot
     seats, the trick, the explanation strip, the hand and the action bar;
     the result and session sheet (SC-05) at the end of a deal. -->
<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import type { DealReview } from '../../engine/types'
import ActionBar from './ActionBar.vue'
import HandView from './HandView.vue'
import ResultView from './ResultView.vue'
import SeatBox from './SeatBox.vue'
import SessionTable from './SessionTable.vue'
import TrickArea from './TrickArea.vue'
import CardFace from '../CardFace.vue'
import { SLOT } from '../../game/slots'
import { signed, t, type Key } from '../../i18n'
import { navigate } from '../../lib/router'
import { useSettings } from '../../lib/settings'
import { useGameStore, type ReviewOutcome } from '../../stores/game'
import { useTableStore } from '../../stores/table'

const game = useGameStore()
const ui = useTableStore()
const { confirmPlay } = useSettings()

const live = computed(() => game.live!)
const view = computed(() => live.value.view)
const info = computed(() => live.value.info)

const chip = computed(() => {
  const c = view.value.contract
  if (c === null) return t('table.contractNone')
  const name = t(`contract.${c}` as Key)
  return view.value.calledKing !== null ? `${name} · ${t(`king.${(view.value.calledKing - 29) / 8}` as Key)}` : name
})

const handMode = computed(() =>
  view.value.phase === 'play' ? 'play' : view.value.phase === 'discard' && view.value.declarer === 0 ? 'discard' : 'none',
)

const who = computed(() => {
  const s = live.value.toAct
  if (s < 0) return ''
  return s === 0 ? t('strip.you') : t(`seat.${s}` as Key)
})

const strip = computed(() => {
  const v = view.value
  if (live.value.isOver) return t('strip.over')
  if (v.contract === 0 && v.phase === 'play' && v.tricks.length === 0 && v.current.length === 0) return t('strip.klop')
  if (v.phase === 'play') return t('strip.trick', { n: Math.min(12, v.tricks.length + 1), who: who.value })
  if (v.phase === 'bidding') return t('strip.bidding', { who: who.value })
  if (v.phase === 'talonPick' && v.declarer === 0) return t('table.talonPick')
  return t('strip.waiting', { who: who.value })
})

const showResult = computed(() => live.value.isOver && !game.pause && live.value.result !== null)

// Spec 023: the review of the deal just finished, from its record.
const review = ref<{ record: string; outcome: ReviewOutcome } | null>(null)
watch(
  () => (live.value.isOver ? live.value.result?.record ?? null : null),
  async (record) => {
    if (!record) {
      review.value = null
      return
    }
    if (review.value?.record === record) return
    review.value = { record, outcome: { kind: 'none' } }
    let outcome: ReviewOutcome
    try {
      outcome = await game.review(record)
    } catch (err) {
      // No engine (the worker is gone): the sheet keeps its score lines.
      console.warn(err)
      outcome = { kind: 'failed' }
    }
    // Another deal may have started meanwhile: keep only this deal's review.
    if (live.value.result?.record === record) review.value = { record, outcome }
  },
  { immediate: true },
)
const currentReview = computed<DealReview | null>(() =>
  review.value?.outcome.kind === 'review' ? review.value.outcome.review : null,
)
const currentStatus = computed(() => {
  const kind = review.value?.outcome.kind
  if (kind === 'unavailable' || kind === 'failed') return kind
  return currentReview.value ? 'ready' : 'loading'
})

// Spec 023, criterion 13: an earlier deal from the session table.
const past = ref<{ deal: number; outcome: ReviewOutcome | null } | null>(null)
async function openDeal(deal: number) {
  past.value = { deal, outcome: null }
  let outcome: ReviewOutcome
  try {
    outcome = await game.reviewDeal(deal)
  } catch (err) {
    console.warn(err)
    outcome = { kind: 'failed' }
  }
  if (past.value?.deal === deal) past.value = { deal, outcome }
}
const pastStatus = computed(() => {
  const o = past.value?.outcome
  if (!o) return 'loading'
  return o.kind === 'review' ? 'ready' : o.kind
})
const PAST_KEY: Record<string, Key> = { unavailable: 'review.unavailable', none: 'review.none', failed: 'review.error' }
const pastText = computed(() => t(PAST_KEY[pastStatus.value] ?? 'review.loading'))
/** Without a review the past sheet still shows the deal's entries (criterion 13). */
const pastEntries = computed(() => {
  const row = past.value ? info.value.rows.find((r) => r.deal === past.value!.deal) : undefined
  return row ? row.entries.map((e, s) => `${t(`seat.${s}` as Key)} ${signed(e)}`).join(' · ') : ''
})

// A new deal or phase clears the lifted card and the tray.
watch(
  () => [view.value.phase, info.value.deal],
  () => ui.reset(),
)

function tapCard(card: number) {
  if (!game.canAct) return
  if (handMode.value === 'discard') {
    const need = view.value.packetSize ?? 0
    if (ui.tray.length < need && live.value.legal.includes(SLOT.discard(card))) ui.tray.push(card)
    return
  }
  if (handMode.value !== 'play') return
  const slot = SLOT.play(card)
  if (!live.value.legal.includes(slot)) return
  // Criterion 37: a tap lifts, a second tap plays; with confirm off one tap plays.
  if (!confirmPlay.value || ui.lifted === card) {
    ui.lifted = null
    void game.act([slot])
  } else {
    ui.lifted = card
  }
}

function playLifted() {
  if (ui.lifted === null) return
  const slot = SLOT.play(ui.lifted)
  ui.lifted = null
  void game.act([slot])
}

function act(slots: number[]) {
  ui.tray = []
  if (view.value.phase === 'announcements' && slots.some((s) => s !== SLOT.done)) ui.said = true
  void game.act(slots)
}

// A new turn in the round starts with nothing said.
watch(
  () => live.value.toAct,
  (to) => {
    if (to !== 0) ui.said = false
  },
)

// Leaving the table in any way (also the browser's back button) stops the bots.
onBeforeUnmount(() => game.stop())

const endDialog = ref<HTMLElement | null>(null)
watch(
  () => ui.confirmEnd,
  async (open) => {
    if (!open) return
    await nextTick()
    endDialog.value?.querySelector<HTMLButtonElement>('[data-test=end-no]')?.focus()
  },
)

function leave() {
  // Leaving keeps the session for "Nadaljuj" (criterion 35).
  game.stop()
  ui.reset()
  navigate('home')
}

function toSettings() {
  game.stop()
  ui.menuOpen = false
  navigate('settings')
}

async function endSession() {
  ui.confirmEnd = false
  await game.endSession()
}

function home() {
  game.close()
  ui.reset()
  navigate('home')
}
</script>

<template>
  <div class="table" data-test="table">
    <header class="status" data-test="status-bar">
      <button type="button" class="icon" data-test="back" :aria-label="t('nav.back')" @click="leave">←</button>
      <span class="chip" data-test="contract-chip">{{ chip }}</span>
      <span class="badge" data-test="mode-badge">{{ t('mode.play') }}</span>
      <button type="button" class="score" data-test="score" @click="ui.sessionSheetOpen = true">
        {{ t('table.score', { score: signed(info.totals[0]) }) }}
      </button>
      <button type="button" class="icon" data-test="menu" :aria-label="t('table.menu')" @click="ui.menuOpen = !ui.menuOpen">⋮</button>
    </header>

    <div class="felt" data-test="page">
      <div class="seat-top"><SeatBox :seat="2" :view="view" :level="info.level" /></div>
      <div class="middle">
        <SeatBox :seat="1" :view="view" :level="info.level" />
        <TrickArea
          :view="view"
          :pause="game.pause"
          :legal="live.legal"
          :can-act="game.canAct"
          @packet="(s) => act([s])"
          @tap="game.clearPause()"
        />
        <SeatBox :seat="3" :view="view" :level="info.level" />
      </div>

      <p class="strip" data-test="strip">{{ strip }}</p>
      <p v-if="game.storage === 'off'" class="line" data-test="no-storage">{{ t('strip.noStorage') }}</p>

      <div class="user-marks">
        <span v-if="view.dealer === 0" class="mark" data-test="user-dealer">{{ t('table.dealer') }}</span>
        <span v-if="view.forehand === 0 && view.phase === 'bidding'" class="mark" data-test="user-forehand">{{ t('table.forehand') }}</span>
        <span v-if="view.declarer === 0" class="mark declarer" data-test="user-declarer">{{ t('table.declarer') }}</span>
        <span v-if="view.declarer === 0 && view.shownDiscards.length" class="shown" data-test="user-shown-discards">
          <span v-for="c in view.shownDiscards" :key="c" class="mini"><CardFace :card="c" /></span>
        </span>
      </div>
      <HandView
        :hand="view.hand"
        :mode="handMode"
        :legal="live.legal"
        :can-act="game.canAct"
        :lifted="ui.lifted"
        :tray="ui.tray"
        @tap="tapCard"
      />
      <ActionBar
        :view="view"
        :legal="live.legal"
        :can-act="game.canAct"
        :confirm-play="confirmPlay"
        :lifted="ui.lifted"
        :tray="ui.tray"
        :said="ui.said"
        @act="act"
        @untray="(c) => ui.tray.splice(ui.tray.indexOf(c), 1)"
        @play="playLifted"
        @last-trick="ui.lastTrickOpen = true"
      />
    </div>

    <div v-if="ui.menuOpen" class="menu" data-test="menu-panel">
      <p class="menu-rules">{{ t('table.menu.rules') }}</p>
      <button type="button" class="menu-item" data-test="menu-settings" @click="toSettings">{{ t('table.menu.settings') }}</button>
      <button type="button" class="menu-item" data-test="menu-leave" @click="leave">{{ t('table.menu.leave') }}</button>
    </div>

    <div v-if="ui.lastTrickOpen && view.tricks.length" class="sheet small" data-test="last-trick-sheet" @click="ui.lastTrickOpen = false">
      <h2>{{ t('table.lastTrick') }}</h2>
      <div class="last">
        <div
          v-for="(c, k) in view.tricks[view.tricks.length - 1].cards"
          :key="c"
          class="last-card"
          :class="{ win: (view.tricks[view.tricks.length - 1].leader + k) % 4 === view.tricks[view.tricks.length - 1].winner }"
        >
          <CardFace :card="c" />
          <span>{{ t(`seat.${(view.tricks[view.tricks.length - 1].leader + k) % 4}` as Key) }}</span>
        </div>
      </div>
      <button type="button" class="btn">{{ t('table.close') }}</button>
    </div>

    <div v-if="showResult || ui.sessionSheetOpen" class="sheet" data-test="sheet">
      <ResultView
        v-if="showResult && live.result"
        :result="live.result"
        :review="currentReview"
        :status="currentStatus"
        :tricks-played="view.tricks.length"
      />
      <h2>{{ t('session.title') }}</h2>
      <SessionTable :info="info" @open="openDeal" />
      <div v-if="!info.ended" class="sheet-actions">
        <button v-if="live.isOver" type="button" class="btn primary" data-test="next-deal" @click="game.nextDeal()">
          {{ t('session.next') }}
        </button>
        <button type="button" class="btn" data-test="end-session" @click="ui.confirmEnd = true">{{ t('session.end') }}</button>
        <button v-if="!live.isOver" type="button" class="btn" data-test="sheet-close" @click="ui.sessionSheetOpen = false">
          {{ t('table.close') }}
        </button>
      </div>
      <div v-else class="sheet-actions">
        <button type="button" class="btn primary" data-test="go-home" @click="home">{{ t('session.home') }}</button>
      </div>
    </div>

    <div v-if="past" class="sheet" data-test="past-sheet">
      <h2>{{ t('review.title', { n: past.deal }) }}</h2>
      <ResultView
        v-if="past.outcome?.kind === 'review'"
        :result="past.outcome.review.result"
        :review="past.outcome.review"
        status="ready"
        :tricks-played="past.outcome.review.tricks.length"
      />
      <template v-else>
        <p v-if="pastEntries" class="line" data-test="past-entries">{{ pastEntries }}</p>
        <p class="line" data-test="past-status">{{ pastText }}</p>
      </template>
      <div class="sheet-actions">
        <button type="button" class="btn primary" data-test="past-close" @click="past = null">{{ t('table.close') }}</button>
      </div>
    </div>

    <div
      v-if="ui.confirmEnd"
      ref="endDialog"
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="end-confirm-text"
      data-test="end-confirm"
      @keydown.esc="ui.confirmEnd = false"
    >
      <p id="end-confirm-text">{{ t('session.endConfirm') }}</p>
      <div class="sheet-actions">
        <button type="button" class="btn" data-test="end-no" @click="ui.confirmEnd = false">{{ t('session.endNo') }}</button>
        <button type="button" class="btn primary" data-test="end-yes" @click="endSession">{{ t('session.endYes') }}</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.table {
  position: relative;
  /* Cards fly in from the seats; they never make the page scroll sideways. */
  overflow-x: clip;
  max-width: 560px;
  margin: 0 auto;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
}

.status {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 48px;
  padding: 0 6px;
  background: var(--carbon);
  color: var(--chalk);
}

.icon {
  width: 44px;
  height: 44px;
  border: 0;
  background: transparent;
  color: var(--chalk);
  font-size: 20px;
  cursor: pointer;
}

.chip {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-family: var(--font-display);
  font-weight: 700;
  font-size: 16px;
}

.badge,
.score {
  font-family: var(--font-mono);
  font-size: 11px;
  padding: 3px 8px;
  border-radius: 999px;
  border: 1px solid var(--chalk-60);
  color: var(--chalk);
  background: transparent;
  white-space: nowrap;
}

.score {
  min-height: 44px;
  cursor: pointer;
}

.felt {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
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

.strip {
  margin: 4px 8px 0;
  padding: 6px 10px;
  border-radius: 8px;
  background: var(--parchment);
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--ink);
}

.line {
  margin: 4px 8px 0;
  font-size: 12px;
  color: var(--fired-clay);
}

.user-marks {
  display: flex;
  gap: 4px;
  padding: 4px 10px 0;
  min-height: 18px;
}

.mark {
  padding: 0 6px;
  border: 1px solid var(--ink-20);
  border-radius: 999px;
  font-family: var(--font-mono);
  font-size: 10px;
}

.mark.declarer {
  background: var(--carbon);
  color: var(--chalk);
}

.shown {
  display: flex;
  gap: 2px;
}

.mini {
  width: 20px;
}

.menu {
  position: absolute;
  top: 48px;
  right: 6px;
  z-index: 20;
  display: flex;
  flex-direction: column;
  min-width: 200px;
  padding: 6px;
  border: 1px solid var(--ink-20);
  border-radius: 8px;
  background: var(--chalk);
  box-shadow: var(--shadow-clay);
}

.menu-rules {
  margin: 4px 8px 6px;
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--stone);
}

.menu-item {
  min-height: 44px;
  text-align: left;
  padding: 0 10px;
  border: 0;
  background: transparent;
  font-family: var(--font-body);
  font-size: 15px;
  cursor: pointer;
}

.sheet {
  position: fixed;
  inset: auto 0 0 0;
  z-index: 30;
  max-height: 88dvh;
  overflow-y: auto;
  max-width: 560px;
  margin: 0 auto;
  padding: 16px 14px 20px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  border-radius: 14px 14px 0 0;
  background: var(--cream);
  box-shadow: var(--shadow-clay);
}

.sheet.small {
  max-height: 60dvh;
}

.sheet h2 {
  font-size: 19px;
}

.sheet-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.btn {
  flex: 1;
  min-height: 44px;
  padding: 0 12px;
  border: 1px solid var(--ink-20);
  border-radius: 8px;
  background: var(--chalk);
  font-family: var(--font-mono);
  font-size: 13px;
  cursor: pointer;
}

.btn.primary {
  background: var(--clay);
  border-color: var(--clay);
  color: var(--chalk);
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
  gap: 2px;
  font-family: var(--font-mono);
  font-size: 11px;
}

.last-card.win :deep(.card-face) {
  outline: 3px solid var(--clay);
}

.dialog {
  position: fixed;
  left: 16px;
  right: 16px;
  top: 30%;
  z-index: 40;
  max-width: 400px;
  margin: 0 auto;
  padding: 16px;
  border-radius: 12px;
  background: var(--chalk);
  box-shadow: var(--shadow-clay);
}
</style>
