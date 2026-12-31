<!-- SC-03 Table in Play mode (criteria 34 to 47): status bar, the three bot
     seats, the trick, the explanation strip, the hand and the action bar;
     the result and session sheet (SC-05) at the end of a deal. -->
<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import type { DealReview } from '../../engine/types'
import { explainPanel } from '../../explain/clauses'
import { banner } from '../../explain/banner'
import { useGrades, useWhatIf, useWhy } from '../../explain/useReview'
import ActionBar from './ActionBar.vue'
import CoachBanner from './CoachBanner.vue'
import ExplainPanel from './ExplainPanel.vue'
import HandView from './HandView.vue'
import OpenHand from './OpenHand.vue'
import ResultView from './ResultView.vue'
import RuleCard from './RuleCard.vue'
import SeatBox from './SeatBox.vue'
import SessionTable from './SessionTable.vue'
import SingleEnd from './SingleEnd.vue'
import TrickArea from './TrickArea.vue'
import CardFace from '../CardFace.vue'
import { ruleCard, rulesOf } from '../../game/rule-cards'
import { SLOT } from '../../game/slots'
import { signed, t, type Key } from '../../i18n'
import { navigate } from '../../lib/router'
import { presetLabel } from '../../i18n/rules'
import { PRESET_NAMES } from '../../lib/rules'
import { useSettings } from '../../lib/settings'
import { useGameStore, type ReviewOutcome } from '../../stores/game'
import { useTableStore } from '../../stores/table'

/** At the end of a single deal (spec 050): play it again, or leave it. */
const emit = defineEmits<{ again: []; done: [] }>()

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

/** The switch S6 of the session's rules (spec 037). */
const extraContracts = computed(() => info.value.rules?.values.S6 === 'a')

/** Odprti berač after trick 1: the declarer's cards, open to all (spec 037, criterion 15). */
const openHand = computed(() => {
  const v = view.value
  return v.declarer !== null && v.shownHand?.length ? { seat: v.declarer, cards: v.shownHand } : null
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

// Spec 025: "Namig" at the user's decision. The agent's move stays marked
// after the panel is closed, until the user acts.
const hint = computed(() => game.hint)
const marks = computed(() =>
  hint.value?.explanation && game.signals ? explainPanel(hint.value.explanation, game.signals).marks : [],
)
const hintState = computed(() => {
  if (!game.canAct || game.model.state === 'failed' || hint.value?.open) return 'none'
  return game.model.state
})

// Coached play (spec 026): the banner stands in the strip's place while an
// action is held; its "Zakaj?" opens the same panel and counts no hint.
const held = computed(() => game.held)
const bannerText = computed(() => (held.value ? banner(held.value.judgement, held.value.verdict) : ''))
const heldSlots = computed(() => held.value?.judgement.steps.map((s) => s.slot) ?? [])
const coached = computed(() => !!info.value.coach)
/** A deal beside the session (spec 050): no totals, no next deal. */
const single = computed(() => game.single)
const modeName = computed(() => t(single.value ? `mode.${single.value.kind}` : coached.value ? 'mode.coached.short' : 'mode.play'))
const tick = computed(() => `· ✓ ${t('coach.same')}`)
/** The banner is gone and took the focus with it: to the lifted card, or to the strip. */
async function focusTable() {
  await nextTick()
  const lifted = ui.lifted === null ? null : document.querySelector<HTMLElement>(`[data-test=hand] button[data-slot="${SLOT.play(ui.lifted)}"]`)
  ;(lifted ?? document.querySelector<HTMLElement>('[data-test=strip]'))?.focus({ preventScroll: true })
}
async function takeBack() {
  await game.takeBack()
  await focusTable()
}
async function playHeld() {
  const slots = held.value?.slots ?? []
  await game.playHeld()
  made(slots)
  await focusTable()
}
/** The move is not made yet, so the panel does not say "Odigrano"; its row carries a word. */
const heldExplanation = computed(() => (held.value ? { ...held.value.judgement.explanation, taken: null } : null))
async function showHeldWhy() {
  game.showHeldWhy(true)
  await nextTick()
  document.querySelector<HTMLElement>('[data-test=explain]')?.scrollIntoView?.({ block: 'nearest' })
}
function closeHeldWhy() {
  game.showHeldWhy(false)
  document.querySelector<HTMLElement>('[data-test=coach-why]')?.focus({ preventScroll: true })
}

const explainable = computed(() => game.model.state !== 'failed')

// Spec 028, criterion 11: a rule card in the strip's place. The bots wait
// under it, and the trick and the result sheet too.
const card = computed(() => (game.card ? { id: game.card, ...ruleCard(game.card, rulesOf(live.value)) } : null))
watch(
  () => game.card,
  (id) => {
    if (id) game.cardShown(id)
  },
  { immediate: true },
)
const DOUBLE_TAP_MS = 400
let closedAt = 0
/** The next card takes the focus itself; after the last one it goes to the strip. */
async function closeCard() {
  // The next card stands in the same place: a double tap must not close it unread.
  const now = Date.now()
  if (now - closedAt < DOUBLE_TAP_MS) return
  closedAt = now
  game.closeCard()
  if (!game.card) await focusTable()
}
async function cardsOff() {
  game.cardsOff()
  await focusTable()
}
/** "Več": the card in the list of the session's rules. "Back" comes back to the table. */
function moreOnCard() {
  const id = game.card
  game.stop()
  navigate('sessionRules', `pravilo-${id}`)
}

const showResult = computed(() => live.value.isOver && !game.pause && !game.card && live.value.result !== null)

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
const pastRow = computed(() => info.value.rows.find((r) => r.deal === past.value?.deal))
const pastHints = computed(() => pastRow.value?.hints)
const pastRecord = computed(() => (past.value?.outcome?.kind === 'review' ? past.value.outcome.review.result.record : ''))
/** Without a review the past sheet still shows the deal's entries (criterion 13). */
const pastEntries = computed(() => {
  const row = pastRow.value
  return row ? row.entries.map((e, s) => `${t(`seat.${s}` as Key)} ${signed(e)}`).join(' · ') : ''
})

// Spec 026, criteria 20 to 22: the grades of the deal on the sheet, and of
// an earlier deal opened from the session table.
const { status: gradeStatus, grades } = useGrades(computed(() => (currentReview.value ? review.value!.record : null)))
const { status: pastGradeStatus, grades: pastGrades } = useGrades(computed(() => pastRecord.value || null))
/** The coach's counts of a deal, or null when the session is not coached. */
const countsOf = (row: { stops?: number; takenBack?: number } | undefined) =>
  coached.value ? { stops: row?.stops ?? 0, takenBack: row?.takenBack ?? 0 } : null
const currentCoached = computed(() => countsOf(info.value))
const pastCoached = computed(() => countsOf(pastRow.value))

// "Zakaj?" in the review (criterion 22): one panel over the sheet.
const { why, own: whyOwn, ask: explainDecision, close: closeWhy, numbers: pastNumbers } = useWhy(() => (past.value ? pastGrades.value : grades.value))

// "Igraj od tu" (spec 050, criterion 10), with the bots of this table.
const { playable, refused, playFrom } = useWhatIf(why, () => {
  const entry = past.value ? pastRow.value?.entries[0] : live.value.result?.entries[0]
  return entry === undefined ? null : { level: info.value.level, temperature: info.value.temperature ?? 0, entry }
})
/** Nothing of this table stays over the one that comes. */
async function playOn() {
  if (!(await playFrom())) return
  ui.reset()
  ui.sessionSheetOpen = false
}

// A new deal or phase clears the lifted card and the tray.
watch([() => view.value.phase, () => info.value.deal], () => ui.reset())
watch(
  () => info.value.deal,
  () => {
    ui.sessionSheetOpen = false
  },
)

/** The numbers of spec 027 at the user's decision, for a hint and a stop. */
const liveNumbers = (choice: number, wanted?: number) => game.why(choice, wanted)

/** Closing the hint gives the focus back to "Namig". */
async function closeHint() {
  game.closeHint()
  await nextTick()
  document.querySelector<HTMLElement>('[data-test=hint]')?.focus({ preventScroll: true })
}

// "Zakaj?" ends with the deal it belongs to.
watch([() => info.value.deal, () => past.value?.deal], () => (why.value = null))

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
    send([slot])
  } else {
    ui.lifted = card
  }
}

function playLifted() {
  if (ui.lifted === null) return
  send([SLOT.play(ui.lifted)])
}

/** The action was made: nothing is lifted or picked any more. */
function made(slots: number[]) {
  ui.lifted = null
  ui.tray = []
  if (view.value.phase === 'announcements' && live.value.toAct === 0 && slots.some((s) => s !== SLOT.done)) ui.said = true
}

/**
 * Sends the user's action. The coach may hold it: then the lifted card and
 * the discard tray stay as they are (spec 026, criterion 13).
 */
function send(slots: number[]) {
  if (!coached.value) {
    ui.lifted = null
    ui.tray = []
    if (view.value.phase === 'announcements' && slots.some((s) => s !== SLOT.done)) ui.said = true
    void game.act(slots)
    return
  }
  void game.act(slots).then((done) => {
    if (done) made(slots)
  })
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
  // A what-if deal goes back to its review (spec 050).
  if (single.value?.kind === 'whatIf') emit('done')
  else navigate('home')
}

function leaveSingle() {
  ui.reset()
  emit('done')
}

/** The session's rules (spec 036, criterion 23); a session of before spec 036 is the Default. */
const sessionRulesLabel = computed(() => {
  const name = game.live?.info.rules?.preset ?? 'default'
  return presetLabel(PRESET_NAMES.find((p) => p === name) ?? 'custom')
})

/** SC-07, read-only, with the session's rules. */
function toRules() {
  game.stop()
  ui.menuOpen = false
  navigate('sessionRules')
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
  <div class="table" :class="{ beside: hint?.open || held?.why }" data-test="table">
    <header class="status on-navy" data-test="status-bar">
      <button type="button" class="icon" data-test="back" :aria-label="t('nav.back')" @click="leave">←</button>
      <span class="chip" data-test="contract-chip">{{ chip }}</span>
      <span class="badge" data-test="mode-badge">{{ modeName }}</span>
      <button v-if="!single" type="button" class="score" data-test="score" @click="ui.sessionSheetOpen = true">
        {{ t('table.score', { score: signed(info.totals[0]) }) }}
      </button>
      <button type="button" class="icon" data-test="menu" :aria-label="t('table.menu')" @click="ui.menuOpen = !ui.menuOpen">⋮</button>
    </header>

    <div class="felt" data-test="page">
      <div class="board on-navy">
        <!-- The panel lies over the seats and the trick, never over the hand (criterion 13). -->
        <div class="stage">
          <div class="seat-top"><SeatBox :seat="2" :view="view" :level="info.level" /></div>
          <OpenHand v-if="openHand?.seat === 2" :seat="2" :cards="openHand.cards" />
          <div class="middle">
            <SeatBox :seat="1" :view="view" :level="info.level" />
            <TrickArea
              :view="view"
              :pause="game.pause"
              :hold="!!game.card"
              :legal="live.legal"
              :can-act="game.canAct"
              :marks="marks"
              @packet="(s) => send([s])"
              @tap="game.clearPause()"
            />
            <SeatBox :seat="3" :view="view" :level="info.level" />
          </div>

          <ExplainPanel
            v-if="hint?.open"
            mode="hint"
            :status="hint.status"
            :explanation="hint.explanation"
            :signals="game.signals"
            :why="liveNumbers"
            @close="closeHint"
          />
          <ExplainPanel
            v-else-if="held?.why"
            mode="hint"
            status="ready"
            :explanation="heldExplanation"
            :signals="game.signals"
            :own="heldSlots"
            :why="liveNumbers"
            @close="closeHeldWhy"
          />
        </div>
        <OpenHand v-if="openHand && (openHand.seat === 1 || openHand.seat === 3)" :seat="openHand.seat" :cards="openHand.cards" />

        <div class="shelf">
          <CoachBanner v-if="held" :text="bannerText" @back="takeBack" @play="playHeld" @why="showHeldWhy" />
          <RuleCard v-else-if="card" :key="card.id" :title="card.title" :sentences="card.sentences" @close="closeCard" @more="moreOnCard" @off="cardsOff" />
          <div v-else class="strip-row">
            <p class="strip" :class="{ turn: live.toAct === 0 && !live.isOver }" data-test="strip" tabindex="-1">
              {{ strip }}<span v-if="game.agreed" class="tick" data-test="coach-tick">{{ tick }}</span>
            </p>
            <button v-if="hintState === 'ready'" type="button" class="namig" data-test="hint" @click="game.askHint()">{{ t('explain.hint') }}</button>
            <span v-else-if="hintState === 'loading'" class="namig-wait" data-test="hint-wait">{{ t('model.loading') }}</span>
          </div>
          <p v-if="game.storage === 'off'" class="line" data-test="no-storage">{{ t('strip.noStorage') }}</p>

          <p v-if="coached && game.coachOff" class="line" data-test="coach-off">{{ t('coach.off') }}</p>
          <!-- A panel closed while its numbers are computed: a move still waits for them. -->
          <p v-if="game.computing && !hint?.open && !held?.why && !why" class="line" data-test="why-busy" role="status">{{ t('explain.computing') }}</p>

          <div class="user-marks">
            <span v-if="view.dealer === 0" class="mark" data-test="user-dealer">{{ t('table.dealer') }}</span>
            <span v-if="view.forehand === 0 && view.phase === 'bidding'" class="mark" data-test="user-forehand">{{ t('table.forehand') }}</span>
            <span v-if="view.declarer === 0" class="mark declarer" data-test="user-declarer">{{ t('table.declarer') }}</span>
            <span v-if="openHand?.seat === 0" class="mark open" data-test="user-open">{{ t('table.openHandYou') }}</span>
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
            :marks="marks"
            @tap="tapCard"
          />
        </div>
      </div>
      <ActionBar
        :view="view"
        :legal="live.legal"
        :can-act="game.canAct"
        :confirm-play="confirmPlay"
        :lifted="ui.lifted"
        :tray="ui.tray"
        :said="ui.said"
        :marks="marks"
        :extra-contracts="extraContracts"
        @act="send"
        @untray="(c) => ui.tray.splice(ui.tray.indexOf(c), 1)"
        @play="playLifted"
        @last-trick="ui.lastTrickOpen = true"
      />
    </div>

    <div v-if="ui.menuOpen" class="menu" data-test="menu-panel">
      <button type="button" class="menu-item" data-test="menu-rules" @click="toRules">
        {{ t('table.menu.rules', { name: sessionRulesLabel }) }}
      </button>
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
      <button type="button" class="btn btn-secondary">{{ t('table.close') }}</button>
    </div>

    <div v-if="showResult || (ui.sessionSheetOpen && !single)" class="sheet" data-test="sheet">
      <ResultView
        v-if="showResult && live.result"
        :result="live.result"
        :review="currentReview"
        :status="currentStatus"
        :tricks-played="view.tricks.length"
        :hints="info.hints"
        :coached="currentCoached"
        :grade-status="explainable ? gradeStatus : undefined"
        :grades="grades"
        :explainable="explainable"
        @why="(k) => explainDecision(live.result!.record, k)"
      />
      <SingleEnd v-if="single && live.result" :single="single" :entry="live.result.entries[0]" @again="emit('again')" @done="leaveSingle" />
      <template v-if="!single">
        <h2>{{ t('session.title') }}</h2>
        <SessionTable :info="info" @open="openDeal" />
      </template>
      <div v-if="!single && !info.ended" class="sheet-actions">
        <button v-if="live.isOver" type="button" class="btn btn-primary" data-test="next-deal" @click="game.nextDeal()">
          {{ t('session.next') }}
        </button>
        <button type="button" class="btn btn-secondary" data-test="end-session" @click="ui.confirmEnd = true">{{ t('session.end') }}</button>
        <button v-if="!live.isOver" type="button" class="btn btn-secondary" data-test="sheet-close" @click="ui.sessionSheetOpen = false">
          {{ t('table.close') }}
        </button>
      </div>
      <div v-else-if="!single" class="sheet-actions">
        <button type="button" class="btn btn-primary" data-test="go-home" @click="home">{{ t('session.home') }}</button>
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
        :hints="pastHints"
        :coached="pastCoached"
        :grade-status="explainable ? pastGradeStatus : undefined"
        :grades="pastGrades"
        :explainable="explainable"
        @why="(k) => explainDecision(pastRecord, k)"
      />
      <template v-else>
        <p v-if="pastEntries" class="line" data-test="past-entries">{{ pastEntries }}</p>
        <p class="line" data-test="past-status">{{ pastText }}</p>
      </template>
      <div class="sheet-actions">
        <button type="button" class="btn btn-secondary" data-test="past-close" @click="past = null">{{ t('table.close') }}</button>
      </div>
    </div>

    <ExplainPanel
      v-if="why"
      :key="why.decision"
      mode="review"
      :status="why.status"
      :explanation="why.explanation"
      :signals="game.signals"
      :own="whyOwn"
      :why="pastNumbers"
      :playable="playable"
      :refused="refused"
      @play="playOn"
      @close="closeWhy"
    />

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
        <button type="button" class="btn btn-secondary" data-test="end-no" @click="ui.confirmEnd = false">{{ t('session.endNo') }}</button>
        <button type="button" class="btn btn-secondary" data-test="end-yes" @click="endSession">{{ t('session.endYes') }}</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* The Play screen as template C3-B: a navy bar, the navy table with the
   seats, the trick and the hand on its shelf, the action bar on white. */
.table {
  position: relative;
  /* Cards fly in from the seats; they never make the page scroll sideways. */
  overflow-x: clip;
  max-width: var(--column);
  margin: 0 auto;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
}

/* From 900 px on an open hint stands beside the table (SC-04): the pair is
   centred. `left`, not a transform: fixed sheets must keep the window as
   their frame. */
@media (min-width: 900px) {
  .table.beside {
    left: -168px;
  }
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

.icon:hover,
.score:hover {
  background: var(--navy-up);
}

/* A long name, as "Solo dve · king of diamonds", takes more lines, within the bar. */
.chip {
  flex: 1;
  min-width: 0;
  line-height: 1.2;
  font-weight: 700;
}


.badge {
  padding: 2px 8px;
  border-radius: var(--r-s);
  background: var(--navy-up);
  color: var(--on-navy-soft);
  font-size: var(--t-s);
  white-space: nowrap;
}

.score {
  min-height: var(--target);
  padding: 0 8px;
  border: 0;
  border-radius: var(--r-m);
  background: transparent;
  color: var(--on-navy);
  font-size: var(--t-s);
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  text-decoration: underline;
  text-underline-offset: 3px;
  white-space: nowrap;
  cursor: pointer;
}

.felt {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  padding-top: 8px;
}

/* The table: a navy block. Narrow side margins keep 338 px for a row of
   12 cards at 360 px (criterion 38). */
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

/* The seats and the trick: the hint's panel lies over them. */
.stage {
  position: relative;
}

.strip-row {
  /* As high as "Namig", which comes with the agent and at the user's turn. */
  min-height: var(--target);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding-right: 6px;
}

.namig {
  flex: none;
  min-height: var(--target);
  padding: 0 12px;
  border: 0;
  border-radius: var(--r-m);
  background: var(--navy-up);
  color: var(--on-navy);
  font-size: var(--t-s);
  font-weight: 700;
  cursor: pointer;
}

.namig-wait {
  font-size: var(--t-s);
  color: var(--on-navy-soft);
}

/* The lower part of the table holds the hand. */
.shelf {
  margin-top: 8px;
  border-top: 1px solid var(--navy-up);
}

.strip {
  padding: 8px 10px 0;
  font-size: var(--t-s);
  color: var(--on-navy-soft);
}

.tick {
  margin-left: 6px;
  color: var(--on-navy);
  font-weight: 400;
}

/* The user's turn: gold and bold on navy (criterion 9). */
.strip.turn {
  color: var(--gold);
  font-weight: 700;
}

.line {
  padding: 4px 10px 0;
  font-size: var(--t-s);
  color: var(--on-navy);
}

.user-marks {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding: 4px 10px 0;
  font-size: var(--t-s);
  line-height: 1.2;
}

.mark {
  padding: 0 6px;
  border-radius: var(--r-s);
  background: var(--navy-up);
  color: var(--on-navy-soft);
}

.mark.declarer {
  background: var(--on-navy);
  color: var(--text);
  font-weight: 700;
}

.mark.open {
  color: var(--gold);
  font-weight: 700;
}

.shown {
  display: flex;
  gap: 2px;
}

.mini {
  width: 20px;
}

/* The menu floats over the page: a shadow, no border. */
.menu {
  position: absolute;
  top: 52px;
  right: 6px;
  z-index: 20;
  display: flex;
  flex-direction: column;
  min-width: 200px;
  padding: 8px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

.menu-item {
  min-height: var(--target);
  text-align: left;
  padding: 0 8px;
  border: 0;
  border-radius: var(--r-s);
  background: transparent;
  color: var(--text);
  cursor: pointer;
}

.menu-item:hover {
  background: var(--tint);
}

/* Sheets and the dialog float: white, a shadow, no border. */
.sheet {
  position: fixed;
  inset: auto 0 0 0;
  z-index: 30;
  max-height: 88dvh;
  overflow-y: auto;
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

.sheet.small {
  max-height: 60dvh;
}

.sheet h2 {
  font-size: var(--t-l);
}

.sheet-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.sheet-actions .btn,
.sheet > .btn {
  flex: 1;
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

/* The winner of the last trick: a navy ring and the seat name in bold. */
.last-card.win {
  color: var(--text);
  font-weight: 700;
}

.last-card.win :deep(.card-face) {
  outline: 3px solid var(--navy);
  outline-offset: 2px;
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
  display: flex;
  flex-direction: column;
  gap: 16px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

/* The longest title beside a long score still stands in the bar. */
@media (max-width: 389px) {
  .chip {
    font-size: var(--t-s);
  }

  .badge,
  .score {
    padding-inline: 4px;
  }
}
</style>
