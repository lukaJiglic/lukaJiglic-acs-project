<!-- The review of a finished deal (spec 023, criteria 4, 6, 8 to 11): the
     announcements, the bidding, the talon, the tricks and the hands. Each
     section folds; all start folded (D b). Every line is a template (D16). -->
<script setup lang="ts">
import { computed, inject, nextTick, ref } from 'vue'
import GradeMark from './GradeMark.vue'
import WhyButton from './WhyButton.vue'
import CardFace from '../CardFace.vue'
import { cardLabel, sortHand } from '../../game/cards'
import {
  announceDecision,
  announcements,
  bidRows,
  kontraDecisions,
  kontrasOn,
  packetDecision,
  packets,
  trickRows,
  type Announcement,
  type BidLine,
  type KontraSaid,
} from '../../game/review'
import { GRADES_KEY } from '../../explain/grades'
import { t, type Key } from '../../i18n'
import type { DealReview } from '../../engine/types'

const props = defineProps<{
  review: DealReview
  /** Each decision gets "Zakaj?" (spec 025, criterion 22). */
  explainable?: boolean
}>()
const emit = defineEmits<{ why: [decision: number] }>()

const grades = inject(GRADES_KEY, null)
/** A discard has one grade for all its cards (spec 026, reading 5). */
const discardGrade = computed(() => {
  for (const k of props.review.decisions.discards) {
    const found = k === null ? undefined : grades?.value.get(k)
    if (found) return found
  }
  return undefined
})

/**
 * The user's graded decisions that no line of the round shows: "naprej"
 * after an own announcement, or after another seat's (spec 026, criterion 20).
 */
const later = computed(() => {
  const { events, silent } = props.review.decisions
  return [...(grades?.value.values() ?? [])].filter(
    (g) => g.phase === 'announcements' && !events.includes(g.decision) && !silent.some((s) => s.decision === g.decision),
  )
})

/** Opens the section that holds a decision and brings it into view (spec 026, criterion 22). */
const root = ref<HTMLElement | null>(null)
async function reveal(decision: number) {
  const at = root.value?.querySelector<HTMLElement>(`[data-decision="${decision}"]`)
  const section = at?.closest('details')
  if (!at || !section) return
  section.open = true
  await nextTick()
  at.scrollIntoView?.({ block: 'center' })
  at.focus({ preventScroll: true })
}
defineExpose({ reveal })

const seatName = (s: number) => t(`seat.${s}` as Key)
const SEP = ' · '
const kontraList = (list: { level: number; seat: number }[]) =>
  list.map((k) => t('review.kontraSaid', { level: t(`kontra.${k.level - 1}` as Key), seat: seatName(k.seat) })).join(', ')

const said = computed(() => announcements(props.review))
const gameKontras = computed(() => kontrasOn(props.review.events, 0))
const bids = computed(() => bidRows(props.review))
const talonPackets = computed(() => packets(props.review))
const tricks = computed(() => trickRows(props.review))
const hands = computed(() =>
  props.review.hands.map((h) => {
    const s = sortHand(h)
    return [...s.taroks, ...s.suits]
  }),
)
const declarer = computed(() => props.review.result.declarer)
const partner = computed(() => props.review.result.partner)

function bidText(l: BidLine): string {
  const seat = seatName(l.seat)
  if (l.kind === 'pass') return t('review.pass', { seat })
  if (l.kind === 'bid') return t('review.bid', { seat, contract: t(`contract.${l.contract}` as Key) })
  if (l.kind === 'contract') return t('review.contract', { seat, contract: t(`contract.${l.contract}` as Key) })
  if (l.kind === 'raise') return t('review.raise', { seat })
  return t('review.king', { king: t(`king.${l.king}` as Key) })
}

const kontraText = (k: KontraSaid) => t('review.kontraSaid', { level: t(`kontra.${k.level - 1}` as Key), seat: seatName(k.seat) })
const silentText = (seat: number) => t('review.silent', { seat: seatName(seat) })
const noMoreText = computed(() => t('review.noMore', { seat: seatName(0) }))
const cardText = (seat: number, card: number) => `${seatName(seat)}, ${cardLabel(card)}`
const announceText = (a: Announcement) => t('review.announcedBy', { bonus: t(`bonus.${a.bonus}` as Key), seat: seatName(a.seat) })
/** The kontras on a target, each with its decision. */
const kontraWhys = (target: number) => {
  const at = kontraDecisions(props.review, target)
  return kontrasOn(props.review.events, target).map((k, i) => ({ text: kontraText(k), decision: at[i] }))
}

function factText(a: Announcement): string {
  const f = a.fact
  if (f.kind === 'held') return t('review.fact.held', { n: f.n, of: f.of })
  if (f.kind === 'tricks') return t('review.fact.tricks', { n: f.n, of: f.of })
  if (a.bonus === 2) return f.inIt ? t('review.fact.kingIn', { seat: seatName(f.winner) }) : t('review.fact.kingOut')
  return f.inIt ? t('review.fact.pagatIn', { seat: seatName(f.winner) }) : t('review.fact.pagatOut')
}
</script>

<template>
  <div ref="root" class="review" data-test="review">
    <details data-test="sec-announcements">
      <summary>{{ t('review.announcements') }}</summary>
      <ul class="lines">
        <li v-if="gameKontras.length" data-test="game-kontra">
          {{ t('review.gameKontra', { list: kontraList(gameKontras) }) }}
          <template v-for="k in kontraWhys(0)" :key="k.text"><WhyButton v-if="explainable" :decision="k.decision" :what="k.text" named @why="(k) => emit('why', k)" /></template>
        </li>
        <li v-for="a in said" :key="a.bonus" data-test="announcement" :data-bonus="a.bonus" :data-outcome="a.outcome">
          <span data-test="announcement-by">{{ t('review.announcedBy', { bonus: t(`bonus.${a.bonus}` as Key), seat: seatName(a.seat) }) }}</span>
          <span v-if="a.kontras.length" data-test="announcement-kontra">{{ SEP }}{{ kontraList(a.kontras) }}</span>
          <span class="outcome" :class="a.outcome" data-test="announcement-outcome">{{ SEP }}{{ t(`review.${a.outcome}` as Key) }}</span>
          <span class="fact" data-test="announcement-fact">{{ factText(a) }}</span>
          <WhyButton v-if="explainable" :decision="announceDecision(review, a.bonus)" :what="announceText(a)" @why="(k) => emit('why', k)" />
          <template v-for="k in kontraWhys(a.bonus + 1)" :key="k.text"><WhyButton v-if="explainable" :decision="k.decision" :what="k.text" named @why="(k) => emit('why', k)" /></template>
        </li>
        <li v-if="!said.length && !gameKontras.length" class="quiet">{{ t('review.noAnnouncements') }}</li>
        <li v-for="s in explainable ? review.decisions.silent : []" :key="`silent-${s.seat}`" data-test="silent-row">
          {{ silentText(s.seat) }}
          <WhyButton v-if="explainable" :decision="s.decision" :what="silentText(s.seat)" @why="(k) => emit('why', k)" />
        </li>
        <li v-for="g in explainable ? later : []" :key="`later-${g.decision}`" data-test="later-row">
          {{ noMoreText }}
          <WhyButton :decision="g.decision" :what="noMoreText" @why="(k) => emit('why', k)" />
        </li>
      </ul>
    </details>

    <details data-test="sec-bidding">
      <summary>{{ t('review.bidding') }}</summary>
      <ul class="lines">
        <li v-for="(b, i) in bids" :key="i">
          <span data-test="bid-line">{{ bidText(b.line) }}</span>
          <WhyButton v-if="explainable" :decision="b.decision" :what="bidText(b.line)" @why="(k) => emit('why', k)" />
        </li>
        <li v-if="declarer !== null && partner !== null" data-test="partner-line">{{ t('review.partner', { seat: seatName(partner) }) }}</li>
        <li v-else-if="declarer !== null && review.result.contract !== 0" data-test="partner-line">{{ t('review.alone') }}</li>
      </ul>
    </details>

    <details data-test="sec-talon">
      <summary>{{ t('review.talon') }}</summary>
      <div class="packets">
        <div
          v-for="(p, i) in talonPackets"
          :key="i"
          class="packet"
          :class="{ taken: review.takenPacket === i }"
          data-test="talon-packet"
          :data-taken="review.takenPacket === i"
        >
          <span class="label">{{
            review.takenPacket === i && declarer !== null
              ? t('review.packetTaken', { n: i + 1, seat: seatName(declarer) })
              : t('review.packet', { n: i + 1 })
          }}</span>
          <span class="cards"><span v-for="c in p" :key="c" class="mini"><CardFace :card="c" /></span></span>
          <WhyButton v-if="explainable && review.takenPacket === i && declarer !== null" :decision="packetDecision(review)" :what="t('review.packetTaken', { n: i + 1, seat: seatName(declarer) })" @why="(k) => emit('why', k)" />
        </div>
      </div>
      <p v-if="review.discards.length" class="row" data-test="discards">
        <span class="label">{{ t('review.discards') }}<GradeMark v-if="discardGrade" :verdict="discardGrade.verdict" /></span>
        <span class="cards"><span v-for="(c, i) in review.discards" :key="c" class="laid">
          <span class="mini"><CardFace :card="c" /></span>
          <WhyButton v-if="explainable" :decision="review.decisions.discards[i]" ungraded :what="`${t('review.discards')}, ${cardLabel(c)}`" @why="(k) => emit('why', k)" />
        </span></span>
      </p>
      <p class="quiet" data-test="talon-to">{{ t(`review.talonTo.${review.talonTo}` as Key) }}</p>
    </details>

    <details data-test="sec-tricks">
      <summary>{{ t('review.tricks') }}</summary>
      <ol class="tricks">
        <li v-for="tr in tricks" :key="tr.n" class="trick" data-test="trick-row" :data-winner="tr.winner">
          <span class="n">{{ t('review.trick', { n: tr.n }) }}</span>
          <span v-for="(p, k) in tr.plays" :key="p.card" class="play" :class="{ wins: p.wins }" data-test="trick-play" :data-seat="p.seat">
            <span class="mini"><CardFace :card="p.card" /></span>
            <span class="who">{{ seatName(p.seat) }}</span>
            <WhyButton v-if="explainable" :decision="review.decisions.tricks[tr.n - 1][k]" :what="cardText(p.seat, p.card)" @why="(k) => emit('why', k)" />
          </span>
          <span v-if="tr.gift !== null" class="play gift" data-test="trick-gift">
            <span class="mini"><CardFace :card="tr.gift" /></span>
            <span class="who">{{ t('review.gift') }}</span>
          </span>
          <span class="winner" data-test="trick-winner">{{ t('review.wins', { seat: seatName(tr.winner) }) }}</span>
        </li>
      </ol>
    </details>

    <details data-test="sec-hands">
      <summary>{{ t('review.hands') }}</summary>
      <div v-for="(h, s) in hands" :key="s" class="row" data-test="hand-row" :data-seat="s">
        <span class="label">{{ seatName(s) }}</span>
        <span class="cards"><span v-for="c in h" :key="c" class="mini"><CardFace :card="c" /></span></span>
      </div>
      <!-- An entered deal shows only what was seen (spec 029, criterion 14). -->
      <p v-if="review.entered?.unseen.length" class="quiet" data-test="unseen">{{ t('adviser.unseen', { n: review.entered.unseen.length }) }}</p>
    </details>
  </div>
</template>

<style scoped>
/* Spec 035, criterion 12: tokens, the type scale and C3-B panels. The
   sections are a list with thin dividers; the talon packets sit on tint;
   the taken packet and the trick winner carry a navy ring and a word. */
.review {
  display: flex;
  flex-direction: column;
}

details {
  border-bottom: 1px solid var(--line);
}

details[open] {
  padding-bottom: 12px;
}

summary {
  font-weight: 700;
  font-size: var(--t-m);
  cursor: pointer;
  min-height: var(--target);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  list-style: none;
}

summary::-webkit-details-marker {
  display: none;
}

/* The fold mark: a chevron drawn with two borders. */
summary::after {
  content: '';
  flex: none;
  width: 8px;
  height: 8px;
  margin-right: 4px;
  border-right: 2px solid var(--text-soft);
  border-bottom: 2px solid var(--text-soft);
  transform: rotate(45deg) translate(-2px, -2px);
}

details[open] > summary::after {
  transform: rotate(-135deg) translate(-2px, -2px);
}

.lines {
  margin: 4px 0 0;
  padding-left: 20px;
  font-size: var(--t-s);
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.fact {
  display: block;
  font-size: var(--t-s);
  color: var(--text-soft);
}

/* The outcome is a word; weight sets it apart, not colour. */
.outcome.made,
.outcome.failed {
  font-weight: 700;
}

.quiet {
  margin: 4px 0 0;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.packets {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 4px;
}

.packet {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.packet.taken {
  box-shadow: inset 0 0 0 2px var(--navy);
}

.row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 8px 0 0;
}

.label {
  font-size: var(--t-s);
  color: var(--text-soft);
  min-width: 56px;
}

.packet .label {
  color: var(--text);
}

.cards {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
}

.laid {
  display: flex;
  flex-direction: column;
  align-items: center;
}

.mini {
  display: inline-block;
  width: 30px;
}

.tricks {
  list-style: none;
  margin: 4px 0 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.trick {
  display: flex;
  align-items: flex-end;
  flex-wrap: wrap;
  gap: 4px;
}

.n {
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
  width: 24px;
  align-self: center;
}

.play {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding: 4px;
  border-radius: var(--r-s);
}

.play.wins {
  background: var(--tint);
  box-shadow: inset 0 0 0 2px var(--navy);
}

/* A card from the talon is dimmed; its word stays at full contrast. */
.play.gift .mini {
  opacity: 0.6;
}

.who {
  font-size: var(--t-s);
  line-height: 1.2;
  color: var(--text-soft);
}

.play.wins .who {
  color: var(--text);
}

.winner {
  font-size: var(--t-s);
  font-weight: 700;
  align-self: center;
  margin-left: 4px;
}
</style>
