<!-- The review of a finished deal (spec 023, criteria 4, 6, 8 to 11): the
     announcements, the bidding, the talon, the tricks and the hands. Each
     section folds; all start folded (D b). Every line is a template (D16). -->
<script setup lang="ts">
import { computed } from 'vue'
import CardFace from '../CardFace.vue'
import { sortHand } from '../../game/cards'
import { announcements, bidLines, kontrasOn, packets, trickRows, type Announcement } from '../../game/review'
import { t, type Key } from '../../i18n'
import type { DealReview } from '../../engine/types'

const props = defineProps<{ review: DealReview }>()

const seatName = (s: number) => t(`seat.${s}` as Key)
const SEP = ' · '
const kontraList = (list: { level: number; seat: number }[]) =>
  list.map((k) => t('review.kontraSaid', { level: t(`kontra.${k.level - 1}` as Key), seat: seatName(k.seat) })).join(', ')

const said = computed(() => announcements(props.review))
const gameKontras = computed(() => kontrasOn(props.review.events, 0))
const bids = computed(() => bidLines(props.review.events))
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

function bidText(l: ReturnType<typeof bidLines>[number]): string {
  const seat = seatName(l.seat)
  if (l.kind === 'pass') return t('review.pass', { seat })
  if (l.kind === 'bid') return t('review.bid', { seat, contract: t(`contract.${l.contract}` as Key) })
  if (l.kind === 'contract') return t('review.contract', { seat, contract: t(`contract.${l.contract}` as Key) })
  if (l.kind === 'raise') return t('review.raise', { seat })
  return t('review.king', { king: t(`king.${l.king}` as Key) })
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
  <div class="review" data-test="review">
    <details data-test="sec-announcements">
      <summary>{{ t('review.announcements') }}</summary>
      <ul class="lines">
        <li v-if="gameKontras.length" data-test="game-kontra">{{ t('review.gameKontra', { list: kontraList(gameKontras) }) }}</li>
        <li v-for="a in said" :key="a.bonus" data-test="announcement" :data-bonus="a.bonus" :data-outcome="a.outcome">
          <span data-test="announcement-by">{{ t('review.announcedBy', { bonus: t(`bonus.${a.bonus}` as Key), seat: seatName(a.seat) }) }}</span>
          <span v-if="a.kontras.length" data-test="announcement-kontra">{{ SEP }}{{ kontraList(a.kontras) }}</span>
          <span class="outcome" :class="a.outcome" data-test="announcement-outcome">{{ SEP }}{{ t(`review.${a.outcome}` as Key) }}</span>
          <span class="fact" data-test="announcement-fact">{{ factText(a) }}</span>
        </li>
        <li v-if="!said.length && !gameKontras.length" class="quiet">{{ t('review.noAnnouncements') }}</li>
      </ul>
    </details>

    <details data-test="sec-bidding">
      <summary>{{ t('review.bidding') }}</summary>
      <ul class="lines">
        <li v-for="(l, i) in bids" :key="i" data-test="bid-line">{{ bidText(l) }}</li>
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
        </div>
      </div>
      <p v-if="review.discards.length" class="row" data-test="discards">
        <span class="label">{{ t('review.discards') }}</span>
        <span class="cards"><span v-for="c in review.discards" :key="c" class="mini"><CardFace :card="c" /></span></span>
      </p>
      <p class="quiet" data-test="talon-to">{{ t(`review.talonTo.${review.talonTo}` as Key) }}</p>
    </details>

    <details data-test="sec-tricks">
      <summary>{{ t('review.tricks') }}</summary>
      <ol class="tricks">
        <li v-for="tr in tricks" :key="tr.n" class="trick" data-test="trick-row" :data-winner="tr.winner">
          <span class="n">{{ t('review.trick', { n: tr.n }) }}</span>
          <span v-for="p in tr.plays" :key="p.card" class="play" :class="{ wins: p.wins }" data-test="trick-play" :data-seat="p.seat">
            <span class="mini"><CardFace :card="p.card" /></span>
            <span class="who">{{ seatName(p.seat) }}</span>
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
