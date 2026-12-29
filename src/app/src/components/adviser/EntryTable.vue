<!-- SC-03 in Adviser mode (spec 029, A-2 to A-8). One question at a time:
     what happened at the table, or what the learner would do. The seats on
     top, then the question, then the buttons or the grid for the answer. -->
<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import CardGrid from './CardGrid.vue'
import ContrastBox from './ContrastBox.vue'
import DealSheet from './DealSheet.vue'
import RefusalBox from './RefusalBox.vue'
import SeatRow from './SeatRow.vue'
import SlotPad from './SlotPad.vue'
import TalonRow from './TalonRow.vue'
import CardFace from '../CardFace.vue'
import ExplainPanel from '../table/ExplainPanel.vue'
import HandView from '../table/HandView.vue'
import { banner } from '../../explain/banner'
import { suitOf } from '../../game/cards'
import { groupStart, groupText } from '../../game/entries'
import { SLOT } from '../../game/slots'
import { signed, t, type Key } from '../../i18n'
import { navigate } from '../../lib/router'
import { valuesOfText } from '../../lib/rules'
import { useAdviserStore } from '../../stores/adviser'
import { useGameStore } from '../../stores/game'

const adviser = useAdviserStore()
const game = useGameStore()

const live = computed(() => adviser.live!)
const view = computed(() => live.value.view)
const turn = computed(() => live.value.turn)
const asked = computed(() => adviser.asked)
const seatName = (s: number) => t(`seat.${s}` as Key)
const extraContracts = computed(() => valuesOfText(live.value.rules).S6 === 'a')

/** The learner's turn waits for the agent; at which entry it did. */
const waits = computed(() => adviser.ownTurn && game.model.state === 'loading')
const waitedAt = ref(-1)
watch(waits, (now) => now && (waitedAt.value = live.value.entries.length), { immediate: true })

const chip = computed(() => {
  const v = view.value
  if (!v || v.contract === null) return t('table.contractNone')
  const name = t(`contract.${v.contract}` as Key)
  return v.calledKing !== null ? `${name} · ${t(`king.${suitOf(v.calledKing)}` as Key)}` : name
})

/** The seat the question is about. */
const about = computed(() => {
  const x = turn.value
  if (x.kind === 'act') return x.seat
  return x.kind === 'shown' || x.kind === 'open' ? x.declarer : null
})
const trick = computed(() => Math.min(12, (view.value?.tricks.length ?? 0) + 1))
const need = computed(() => view.value?.packetSize ?? 0)
const klopTalon = computed(() => turn.value.kind === 'talon' && view.value?.contract === 0)

const question = computed(() => {
  const x = turn.value
  const v = view.value
  if (x.kind === 'hand') return t('adviser.hand')
  if (x.kind === 'over' || !v) return t('adviser.ask.over')
  if (x.kind === 'talon') {
    return klopTalon.value ? t('adviser.ask.klopTalon', { n: v.tricks.length }) : t('adviser.ask.talon', { n: x.index + 1 })
  }
  if (x.kind === 'shown') return t('adviser.ask.shown', { seat: seatName(x.declarer) })
  if (x.kind === 'open') return t('adviser.ask.open', { seat: seatName(x.declarer), n: x.left })
  const params = { seat: seatName(x.seat), n: v.phase === 'discard' ? need.value : trick.value }
  const form = x.seat !== 0 ? 'ask' : asked.value || adviser.compares ? 'own' : 'did'
  return t(`adviser.${form}.${v.phase}` as Key, params)
})

const tick = computed(() => ` · ✓ ${t('coach.same')}`)

// A-2: the learner's hand, from the one entered before an undo.
const picked = computed(() => adviser.picked)
const ALL = Array.from({ length: 54 }, (_, c) => c)

const grid = computed(() => {
  const x = turn.value
  if (x.kind === 'act') return x.seat !== 0 && view.value?.phase === 'play'
  return x.kind === 'talon' || x.kind === 'shown' || x.kind === 'open'
})
const gridOn = computed(() => (turn.value.kind === 'act' ? live.value.slots.map((s) => s - SLOT.play(0)) : live.value.cards))
/** The suit that was led, while a card of the trick is asked for. */
const led = computed(() => {
  const first = turn.value.kind === 'act' && view.value?.phase === 'play' ? view.value.current[0] : undefined
  return first ? suitOf(first.card) : null
})
function tapGrid(card: number) {
  const x = turn.value
  if (x.kind === 'act') void adviser.enter([{ kind: 'act', seat: x.seat, slot: SLOT.play(card) }])
  else if (x.kind === 'talon' || x.kind === 'shown' || x.kind === 'open') void adviser.enter([{ kind: x.kind, card }])
}

/** Bids, kings, announcements: for another seat what was said, for the learner the intended move first. */
const pad = computed(() => turn.value.kind === 'act' && ['bidding', 'contractChoice', 'kingCall', 'announcements'].includes(view.value?.phase ?? ''))
function act(slots: number[]) {
  const x = turn.value
  if (x.kind !== 'act') return
  if (x.seat !== 0) void adviser.enter(slots.map((slot) => ({ kind: 'act', seat: x.seat, slot })))
  else if (asked.value) void adviser.real(slots)
  else void adviser.intend(slots)
}
/** The seat has said something in this turn of the round. */
const said = computed(() => {
  const last = live.value.entries[live.value.entries.length - 1]
  return view.value?.phase === 'announcements' && last?.kind === 'act' && last.seat === about.value && last.slot >= SLOT.announce(0) && last.slot !== SLOT.done
})

const talon = computed(() => {
  const v = view.value
  if (!v || klopTalon.value) return null
  if (turn.value.kind === 'talon') return live.value.up
  return v.phase === 'talonPick' || (v.phase === 'discard' && turn.value.kind === 'act') ? v.talon : null
})

// The learner's own cards: to play, or to lay away.
const ownCards = computed(() => adviser.ownTurn && view.value !== null)
const handMode = computed(() => (view.value?.phase === 'play' ? 'play' : view.value?.phase === 'discard' ? 'discard' : 'none'))
// At the comparison the intended discards lie on it, to be changed there.
const tray = computed(() => adviser.tray)

// The box that had the focus is gone: the question has it next.
const line = ref<HTMLElement | null>(null)
watch(asked, async (a) => {
  if (a) return
  await nextTick()
  line.value?.focus({ preventScroll: true })
})
async function closeWhy() {
  adviser.showWhy(false)
  await nextTick()
  document.querySelector<HTMLElement>('[data-test=contrast-why]')?.focus()
}

// Two quick taps on the same place: the second would speak for the next
// seat, or answer the next question of the same one.
const QUICK = 250
let turned = 0
watch([about, asked, () => live.value.entries.length], () => (turned = performance.now()), { flush: 'sync' })
const quick = () => performance.now() - turned < QUICK
const actPad = (slot: number) => {
  if (!quick()) act([slot])
}
function tapOwn(card: number) {
  if (handMode.value === 'play') actPad(SLOT.play(card))
  else if (handMode.value === 'discard') void adviser.lay(card, need.value)
}

// The comparison (criterion 7).
/** The numbers of spec 027 at the asked decision. */
const numbers = (choice: number, wanted?: number) => adviser.why(choice, wanted)
const agentSlots = computed(() => {
  const j = asked.value?.judgement
  return j ? (j.ownSet?.map(SLOT.discard) ?? [j.explanation.choice]) : []
})
const contrast = computed(() => (asked.value ? banner(asked.value.judgement, asked.value.verdict) : ''))
const ownLifted = computed(() => (asked.value && handMode.value === 'play' ? asked.value.slots[0] - SLOT.play(0) : null))
/** Nothing is made yet: the panel does not say "Odigrano". */
const explanation = computed(() => (asked.value ? { ...asked.value.judgement.explanation, taken: null } : null))

const lastEntry = computed(() => {
  const list = live.value.entries
  if (list.length) return groupText(list, groupStart(list, list.length - 1))
  return turn.value.kind === 'hand' ? '' : t('adviser.myHand')
})

const menu = ref(false)
const sheet = ref(false)
const confirm = ref<'drop' | 'end' | null>(null)
const dialog = ref<HTMLElement | null>(null)
const confirmText = computed(() => t(confirm.value === 'drop' ? 'adviser.dropConfirm' : 'adviser.endConfirm'))
watch(() => live.value.deal, () => (sheet.value = false))
watch(confirm, async (open) => {
  if (!open) return
  menu.value = false
  await nextTick()
  dialog.value?.querySelector<HTMLButtonElement>('[data-test=confirm-no]')?.focus()
})
async function confirmed() {
  const what = confirm.value
  closeConfirm()
  if (what === 'drop') await adviser.drop()
  else await adviser.end()
}
function fixHand() {
  menu.value = false
  void adviser.correct(-1)
}
function closeConfirm() {
  confirm.value = null
  void nextTick(() => line.value?.focus({ preventScroll: true }))
}
const over = computed(() => turn.value.kind === 'over')
const score = computed(() => (live.value.ended ? live.value.ended.totals[0] : live.value.totals[0]))
function home() {
  adviser.close()
  navigate('home')
}
</script>

<template>
  <div class="table" data-test="adviser-table" :data-entries="live.entries.length">
    <header class="status on-navy" data-test="status-bar">
      <button type="button" class="icon" data-test="back" :aria-label="t('nav.back')" @click="navigate('home')">←</button>
      <span class="chip" data-test="contract-chip">{{ chip }}</span>
      <span class="badge" data-test="mode-badge">{{ t('mode.adviser') }}</span>
      <button type="button" class="score" data-test="score" @click="sheet = true">{{ t('table.score', { score: signed(score) }) }}</button>
      <button type="button" class="icon" data-test="menu" :aria-label="t('table.menu')" @click="menu = !menu">⋮</button>
    </header>

    <div class="board on-navy" data-test="page">
      <SeatRow v-if="view" :view="view" :turn="about" />
      <TalonRow
        v-if="talon && need"
        :cards="talon"
        :size="need"
        :slots="view?.phase === 'talonPick' && turn.kind === 'act' ? live.slots : []"
        :busy="adviser.busy"
        :marks="agentSlots"
        :own="asked?.slots"
        @packet="actPad"
      />
      <p v-if="!live.ended" ref="line" tabindex="-1" class="question" :class="{ own: adviser.ownTurn }" data-test="question" role="status">
        {{ question }}<span v-if="adviser.agreed" class="tick" data-test="tick">{{ tick }}</span>
      </p>
      <p v-if="adviser.storage === 'off'" class="line" data-test="no-storage">{{ t('strip.noStorage') }}</p>
      <p v-if="game.computing && !asked?.why" class="line" data-test="why-busy" role="status">{{ t('explain.computing') }}</p>
      <p v-if="adviser.noAdvice || game.model.state === 'failed'" class="line" data-test="no-advice">{{ t('adviser.noAdvice') }}</p>
      <!-- The line stays until the next entry, so that nothing moves when the agent comes. -->
      <div v-else-if="waitedAt === live.entries.length" class="line wait" role="status"><span v-if="waits" data-test="model-wait">{{ t('model.loading') }}</span></div>

      <ContrastBox
        v-if="asked"
        :text="contrast"
        :discard="handMode === 'discard'"
        :busy="adviser.busy"
        @own="adviser.real(asked.slots)"
        @agent="adviser.real(agentSlots)"
        @why="adviser.showWhy(true)"
        @back="adviser.unask()"
      />
      <HandView
        v-if="ownCards && view"
        :hand="view.hand"
        :mode="handMode"
        :legal="live.slots"
        :can-act="!adviser.busy"
        :lifted="ownLifted"
        :tray="tray"
        :marks="agentSlots"
        :any="handMode === 'play'"
        @tap="tapOwn"
      />
    </div>

    <div v-if="!live.ended" class="answer" data-test="answer">
      <RefusalBox
        v-if="adviser.refused || adviser.fix"
        :entries="live.entries"
        :refused="adviser.refused"
        :fix="adviser.fix"
        :hand="view?.hand ?? []"
        :busy="adviser.busy"
        @undo="adviser.undo()"
        @fix="(k) => adviser.correct(k)"
        @keep="adviser.keepOriginal()"
        @skip="adviser.skip()"
        @drop-rest="adviser.dropRest()"
        @drop="confirm = 'drop'"
      />

      <template v-if="turn.kind === 'hand'">
        <CardGrid :on="ALL" :picked="picked" :busy="adviser.busy" @tap="(c) => adviser.pick(c)" />
        <div class="hand-bar">
          <span class="num count" data-test="hand-count" role="status">{{ t('adviser.handCount', { n: picked.length }) }}</span>
          <button type="button" class="btn btn-secondary" data-test="hand-clear" :disabled="!picked.length" @click="adviser.pickNone()">{{ t('adviser.handClear') }}</button>
          <button type="button" class="btn btn-primary" data-test="hand-confirm" :disabled="picked.length !== 12 || adviser.busy" @click="adviser.setHand(picked)">
            {{ t('table.confirm') }}
          </button>
        </div>
      </template>

      <template v-else-if="grid">
        <button
          v-if="turn.kind === 'shown' && live.noMoreShown"
          type="button"
          class="btn btn-primary wide"
          data-test="no-more-shown"
          :disabled="adviser.busy"
          @click="adviser.enter([{ kind: 'noMoreShown' }])"
        >
          {{ t('adviser.noMoreShown') }}
        </button>
        <CardGrid :on="gridOn" :led="led" :busy="adviser.busy" @tap="tapGrid" />
      </template>

      <SlotPad
        v-else-if="pad && view"
        :view="view"
        :slots="live.slots"
        :busy="adviser.busy"
        :said="said"
        :extra-contracts="extraContracts"
        :marks="agentSlots"
        :own="asked?.slots"
        :quiet="!!asked"
        @act="actPad"
      />

      <div v-else-if="ownCards && handMode === 'discard'" class="tray" data-test="tray">
        <button v-for="c in tray" :key="c" type="button" class="tray-card" :aria-label="t('table.discardTray')" :disabled="adviser.busy" @click="adviser.lay(c, need)">
          <CardFace :card="c" />
        </button>
        <button
          type="button"
          class="btn"
          :class="asked ? 'btn-secondary' : 'btn-primary'"
          data-test="discard-confirm"
          :disabled="adviser.busy || tray.length !== need"
          @click="act(tray.map(SLOT.discard))"
        >
          {{ t('table.confirm') }}
        </button>
      </div>
    </div>

    <footer v-if="lastEntry" class="foot" data-test="foot">
      <span class="last"><span class="soft">{{ t('adviser.last') }}</span><span data-test="last-entry">{{ lastEntry }}</span></span>
      <button type="button" class="btn btn-secondary" data-test="undo" :disabled="adviser.busy" @click="adviser.undo()">{{ t('adviser.undo') }}</button>
    </footer>

    <div v-if="menu" class="menu" data-test="menu-panel">
      <button v-if="!over && view" type="button" class="menu-item" data-test="menu-drop" @click="confirm = 'drop'">{{ t('adviser.drop') }}</button>
      <button v-if="!over && view" type="button" class="menu-item" data-test="menu-hand" @click="fixHand">{{ t('adviser.fixHand') }}</button>
      <button type="button" class="menu-item" data-test="menu-calculator" @click="navigate('calculator')">{{ t('calc.title') }}</button>
      <button type="button" class="menu-item" data-test="menu-end" @click="confirm = 'end'">{{ t('session.end') }}</button>
      <button type="button" class="menu-item" data-test="menu-leave" @click="navigate('home')">{{ t('table.menu.leave') }}</button>
    </div>

    <ExplainPanel v-if="asked?.why" mode="review" status="ready" :explanation="explanation" :signals="game.signals" :own="asked.slots" :why="numbers" @close="closeWhy" />

    <DealSheet v-if="over || live.ended || sheet" :closable="!over && !live.ended" @close="sheet = false" @end="confirm = 'end'" @home="home" />

    <div v-if="confirm" ref="dialog" class="dialog" role="dialog" aria-modal="true" aria-labelledby="confirm-text" data-test="confirm" @keydown.esc="closeConfirm">
      <p id="confirm-text">{{ confirmText }}</p>
      <div class="dialog-actions">
        <button type="button" class="btn btn-secondary" data-test="confirm-no" @click="closeConfirm">{{ t('session.endNo') }}</button>
        <button type="button" class="btn btn-secondary" data-test="confirm-yes" @click="confirmed">{{ t('session.endYes') }}</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* As the Play screen (template C3-B): a navy bar, the navy table, the
   answers on white. */
.table {
  position: relative;
  display: flex;
  flex-direction: column;
  max-width: var(--column);
  min-height: 100dvh;
  margin: 0 auto;
  overflow-x: clip;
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

/* As at the table of Play: a long name takes more lines, within the bar. */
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

.board {
  margin: 8px 6px 0;
  border-radius: var(--r-l);
  background: var(--navy);
  color: var(--on-navy);
}

.question {
  padding: 10px 12px;
  font-weight: 700;
  line-height: 1.25;
}

.question:focus {
  outline: none;
}

.question.own {
  color: var(--gold);
}

.tick {
  color: var(--on-navy);
  font-weight: 400;
}

.line {
  padding: 0 12px 8px;
  font-size: var(--t-s);
}

.wait {
  min-height: calc(1lh + 8px);
}

.answer {
  display: flex;
  flex-direction: column;
  gap: 8px;
  flex: 1;
  padding: 8px 2px 12px;
}

.wide {
  margin: 0 4px;
}

.hand-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px;
}

.hand-bar .btn-primary {
  flex: 1;
}

.count {
  min-width: 64px;
  font-size: var(--t-l);
  font-weight: 700;
}

.tray {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 0 6px;
}

.tray-card {
  width: 44px;
  padding: 0;
  border: 0;
  border-radius: var(--r-s);
  background: none;
  cursor: pointer;
}

/* The last entry and the way back stay in reach of the thumb. */
.foot {
  position: sticky;
  bottom: 0;
  z-index: 5;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 4px 8px;
  border-top: 1px solid var(--line);
  background: var(--ground);
}

.last {
  display: flex;
  flex-direction: column;
  min-width: 0;
  font-size: var(--t-s);
  line-height: 1.25;
}

.soft {
  color: var(--text-soft);
}

.foot .btn {
  flex: none;
}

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
  box-shadow: var(--shadow-float);
}

.menu-item {
  min-height: var(--target);
  padding: 0 8px;
  border: 0;
  border-radius: var(--r-s);
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.menu-item:hover {
  background: var(--tint);
}

.dialog {
  position: fixed;
  left: 16px;
  right: 16px;
  top: 30%;
  z-index: 40;
  display: flex;
  flex-direction: column;
  gap: 16px;
  max-width: 400px;
  margin: 0 auto;
  padding: 16px;
  border-radius: var(--r-m);
  background: var(--ground);
  box-shadow: var(--shadow-float);
}

.dialog-actions {
  display: flex;
  gap: 8px;
}

.dialog-actions .btn {
  flex: 1;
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
