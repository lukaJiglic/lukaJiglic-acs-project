<!-- The deal result (criteria 48, 51; SC-05) and its review (spec 023).
     Every number is one of the engine's score parts or comes from the
     engine's review of the deal's record. -->
<script setup lang="ts">
import { computed } from 'vue'
import DealReviewSections from './DealReviewSections.vue'
import { kontraFactor, resultLines } from '../../game/result'
import { difference, klopRules } from '../../game/review'
import { signed, t, type Key } from '../../i18n'
import type { DealResult, DealReview } from '../../engine/types'

const props = defineProps<{
  result: DealResult
  /** The review of the deal; null while it loads or when there is none. */
  review: DealReview | null
  /** Why there is no review: it loads, no record is kept, or another engine wrote it. */
  status: 'loading' | 'ready' | 'none' | 'unavailable' | 'failed'
  /** Tricks played: fewer than 12 after an early end. */
  tricksPlayed: number
}>()

const contractName = computed(() => (props.result.contract === null ? '' : t(`contract.${props.result.contract}` as Key)))
const kontras = computed(() =>
  props.result.kontra
    .map((level, target) => ({ level, target }))
    .filter((k) => k.level > 0)
    .map((k) =>
      t('result.kontraLine', {
        target: t(`target.${k.target}` as Key),
        level: t(`kontra.${k.level - 1}` as Key),
        factor: kontraFactor(k.level),
      }),
    ),
)
// D125: after a valat nothing else counts but a lost mond. A valat as the
// contract (11) is scored in the game part; a silent or announced valat in
// the valat part.
const valat = computed(() => props.result.contract === 11 || props.result.parts.some((p) => p[6] !== 0))
/** D163: berač and valat end where the engine ends them, with one line that says why. */
const early = computed(() => {
  const n = props.tricksPlayed
  if (n >= 12) return null
  const c = props.result.contract
  if (c === 7 || c === 9) return t('result.earlyBerac', { n })
  if (c === 10 || c === 11) return t('result.earlyValat', { n })
  return t('result.earlyOther', { n })
})
/** Criterion 5: the difference before and after rounding to 5, then the kontra and the radelc. */
const diff = computed(() => difference(props.result))
const diffText = computed(() => {
  const d = diff.value
  if (!d) return null
  const parts = [t('review.difference', { points: d.points, exact: signed(d.exact), rounded: signed(d.rounded) })]
  let value = d.rounded
  if (d.kontra > 0) {
    value *= kontraFactor(d.kontra)
    parts.push(t('review.differenceKontra', { kontra: t(`kontra.${d.kontra - 1}` as Key), factor: kontraFactor(d.kontra), total: signed(value) }))
  }
  if (d.radelc) parts.push(t('review.differenceRadelc', { total: signed(d.total) }))
  return parts.join(', ')
})
/** High contracts score no points: the declarer's side's tricks instead. */
const declarerTricks = computed(() => {
  const r = props.review
  const c = props.result.contract
  if (!r || c === null || c < 7 || props.result.declarer === null) return null
  const side = new Set([props.result.declarer, ...(props.result.partner !== null ? [props.result.partner] : [])])
  return t('review.declarerTricks', { n: r.tricks.filter((tr) => side.has(tr.winner)).length, of: r.tricks.length })
})
const STATUS_KEY: Record<typeof props.status, Key> = {
  loading: 'review.loading',
  ready: 'review.loading',
  none: 'review.none',
  unavailable: 'review.unavailable',
  failed: 'review.error',
}
const statusText = computed(() => t(STATUS_KEY[props.status]))
/** The klop rule that decided the entries (criterion 5). */
const klopLines = computed(() =>
  props.review
    ? klopRules(props.review).map((l) => ({
        kind: l.kind,
        text:
          l.kind === 'full'
            ? t('review.klopRule.full', { seat: t(`seat.${l.seat}` as Key), points: l.points })
            : l.kind === 'empty'
              ? t('review.klopRule.empty', { seat: t(`seat.${l.seat}` as Key) })
              : t(`review.klopRule.${l.kind}`),
      }))
    : [],
)
const klopText = (s: number) => `${t(`seat.${s}` as Key)} ${props.review?.seatPoints?.[s] ?? ''}`
const lineText = (l: ReturnType<typeof resultLines>[number]) => t(l.key, l.params)
</script>

<template>
  <section class="result" data-test="result">
    <h2>{{ t('result.title') }}</h2>
    <dl class="facts">
      <dt>{{ t('result.contract') }}</dt>
      <dd data-test="result-contract">{{ contractName }}</dd>
      <template v-if="result.declarer !== null">
        <dt>{{ t('result.declarer') }}</dt>
        <dd data-test="result-declarer">
          {{ t(`seat.${result.declarer}` as Key) }} · {{ result.declarerWon ? t('result.won') : t('result.lost') }}
        </dd>
        <dd v-if="result.wonOnACard" data-test="result-on-a-card">{{ t('result.onACard') }}</dd>
        <dt>{{ t('result.partner') }}</dt>
        <dd data-test="result-partner">{{ result.partner !== null ? t(`seat.${result.partner}` as Key) : t('result.partnerNone') }}</dd>
        <template v-if="result.contract !== null && result.contract <= 6">
          <dt>{{ t('result.points') }}</dt>
          <dd data-test="result-points">{{ t('result.pointsLine', { d: result.declarerPoints, o: result.opponentsPoints }) }}</dd>
        </template>
      </template>
      <template v-else>
        <dt>{{ t('result.declarer') }}</dt>
        <dd>{{ t('result.noDeclarer') }}</dd>
      </template>
      <template v-if="review?.seatPoints">
        <dt>{{ t('review.klopPoints') }}</dt>
        <dd data-test="klop-points">
          <span v-for="s in [0, 1, 2, 3]" :key="s" class="klop-seat" :data-test="`klop-points-${s}`">{{ klopText(s) }}</span>
        </dd>
        <dd v-for="(l, i) in klopLines" :key="i" class="klop-rule" data-test="klop-rule" :data-kind="l.kind">{{ l.text }}</dd>
      </template>
    </dl>
    <p v-if="diffText" class="diff" data-test="difference">{{ diffText }}</p>
    <p v-if="declarerTricks" class="diff" data-test="declarer-tricks">{{ declarerTricks }}</p>
    <p v-if="early" class="note" data-test="early-end">{{ early }}</p>
    <p v-if="valat" class="note" data-test="valat-note">{{ t('result.valatNote') }}</p>
    <ul v-if="kontras.length" class="kontras" data-test="kontras">
      <li v-for="k in kontras" :key="k">{{ k }}</li>
    </ul>

    <details open class="score" data-test="sec-score">
      <summary>{{ t('review.score') }}</summary>
      <div class="seats">
        <div v-for="s in [0, 1, 2, 3]" :key="s" class="seat-lines" :data-test="`lines-${s}`">
          <h3>
            {{ t(`seat.${s}` as Key) }}
            <span v-if="result.doubled[s]" class="radelc" data-test="radelc">{{ t('result.radelc') }}</span>
          </h3>
          <ul>
            <li v-for="l in resultLines(result, s)" :key="l.key" data-test="line">
              <span>{{ lineText(l) }}</span><span class="num">{{ signed(l.value) }}</span>
            </li>
          </ul>
          <p class="entry" data-test="entry">
            <span>{{ t('result.entry') }}</span><span class="num">{{ signed(result.entries[s]) }}</span>
          </p>
        </div>
      </div>
    </details>

    <DealReviewSections v-if="review" :review="review" />
    <p v-else class="note quiet" data-test="review-status">
      {{ statusText }}
    </p>
  </section>
</template>

<style scoped>
.result {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

h2 {
  font-size: 20px;
}

.facts {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 2px 12px;
  margin: 0;
  font-size: 14px;
}

dt {
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--stone);
  padding-top: 3px;
}

dd {
  margin: 0;
}

.note {
  margin: 0;
  font-size: 13px;
  font-style: italic;
  color: var(--fired-clay);
}

.kontras {
  margin: 0;
  padding-left: 18px;
  font-family: var(--font-mono);
  font-size: 12px;
}

.seats {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.seat-lines {
  padding: 8px;
  border: 1px solid var(--ink-10);
  border-radius: 8px;
  background: var(--chalk);
}

h3 {
  font-size: 15px;
  display: flex;
  justify-content: space-between;
  align-items: baseline;
}

.radelc {
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--fired-clay);
}

ul {
  list-style: none;
  margin: 4px 0;
  padding: 0;
  font-size: 12px;
}

li,
.entry {
  display: flex;
  justify-content: space-between;
  gap: 6px;
}

.num {
  font-family: var(--font-mono);
}

.entry {
  margin: 0;
  padding-top: 4px;
  border-top: 1px solid var(--ink-20);
  font-weight: 700;
  font-size: 13px;
}

.klop-rule {
  grid-column: 1 / -1;
  margin: 0;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--stone);
}

.diff {
  margin: 0;
  font-family: var(--font-mono);
  font-size: 12px;
}

.klop-seat + .klop-seat::before {
  content: ' · ';
}

.score {
  border: 1px solid var(--ink-10);
  border-radius: 8px;
  padding: 6px 8px;
}

.score summary {
  font-family: var(--font-display);
  font-size: 15px;
  cursor: pointer;
  min-height: 32px;
  display: flex;
  align-items: center;
  margin-bottom: 4px;
}

.quiet {
  color: var(--stone);
}
</style>
