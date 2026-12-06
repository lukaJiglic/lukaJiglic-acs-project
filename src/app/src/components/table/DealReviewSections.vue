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
.review {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

details {
  border: 1px solid var(--ink-10);
  border-radius: 8px;
  background: var(--chalk);
  padding: 6px 8px;
}

summary {
  font-family: var(--font-display);
  font-size: 15px;
  cursor: pointer;
  min-height: 32px;
  display: flex;
  align-items: center;
}

.lines {
  margin: 4px 0 0;
  padding-left: 16px;
  font-size: 13px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.fact {
  display: block;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--stone);
}

.outcome.made {
  color: var(--sage);
}

.outcome.failed {
  color: var(--fired-clay);
}

.quiet {
  margin: 4px 0 0;
  font-size: 13px;
  font-style: italic;
  color: var(--stone);
}

.packets {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 4px;
}

.packet {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 4px;
  border: 1px dashed var(--ink-20);
  border-radius: 6px;
}

.packet.taken {
  border-style: solid;
  border-color: var(--clay);
}

.row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 6px 0 0;
}

.label {
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--stone);
  min-width: 56px;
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
  gap: 6px;
}

.trick {
  display: flex;
  align-items: flex-end;
  flex-wrap: wrap;
  gap: 4px;
}

.n {
  font-family: var(--font-mono);
  font-size: 12px;
  width: 24px;
  align-self: center;
}

.play {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1px;
  padding: 2px;
  border-radius: 5px;
}

.play.wins {
  outline: 2px solid var(--clay);
}

.play.gift {
  opacity: 0.75;
}

.who {
  font-family: var(--font-mono);
  font-size: 9px;
  color: var(--stone);
}

.winner {
  font-family: var(--font-mono);
  font-size: 11px;
  align-self: center;
  margin-left: 4px;
}
</style>
