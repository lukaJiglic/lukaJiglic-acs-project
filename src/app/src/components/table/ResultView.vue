<!-- The deal result (criteria 48, 51; SC-05) and its review (spec 023).
     Every number is one of the engine's score parts or comes from the
     engine's review of the deal's record. -->
<script setup lang="ts">
import { computed, provide, ref } from 'vue'
import ShareButton from '../ShareButton.vue'
import DealReviewSections from './DealReviewSections.vue'
import GradesHead from './GradesHead.vue'
import { GRADES_KEY } from '../../explain/grades'
import type { DealGrades } from '../../explain/judge'
import { kontraFactor, resultLines } from '../../game/result'
import { difference, klopRules } from '../../game/review'
import { signed, t, type Key } from '../../i18n'
import { addressOf } from '../../lib/router'
import { sharedOfRecord, shareQuery } from '../../lib/single'
import type { DealResult, DealReview } from '../../engine/types'

const props = defineProps<{
  result: DealResult
  /** The review of the deal; null while it loads or when there is none. */
  review: DealReview | null
  /** Why there is no review: it loads, no record is kept, or another engine wrote it. */
  status: 'loading' | 'ready' | 'none' | 'unavailable' | 'failed'
  /** Tricks played: fewer than 12 after an early end. */
  tricksPlayed: number
  /** Hints asked in the deal (spec 025, criterion 20). */
  hints?: number
  /** Each decision of the review gets "Zakaj?" (spec 025, criterion 22). */
  explainable?: boolean
  /** A deal of coached play: the coach's stops and the moves taken back (spec 026, criterion 18). */
  coached?: { stops: number; takenBack: number } | null
  /** The grades of the user's decisions (spec 026, criteria 20 to 22); left out, none are shown. */
  gradeStatus?: 'loading' | 'ready' | 'failed'
  grades?: DealGrades | null
}>()
const emit = defineEmits<{ why: [decision: number] }>()

provide(
  GRADES_KEY,
  computed(() => new Map((props.grades?.list ?? []).map((g) => [g.decision, g]))),
)
const sections = ref<InstanceType<typeof DealReviewSections> | null>(null)
/** A key moment: its section opens and the panel comes up at the decision. */
async function moment(decision: number) {
  await sections.value?.reveal(decision)
  emit('why', decision)
}
const coachedText = computed(() => (props.coached ? t('coach.deal', { n: props.coached.stops, m: props.coached.takenBack }) : ''))

/** "Deli igro" (spec 050, criteria 4 and 6); null for a deal entered at a real table. */
const address = computed(() => {
  const deal = props.result.record ? sharedOfRecord(props.result.record) : null
  return deal && addressOf('shared', shareQuery(deal))
})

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
  if (c === 10) return t('result.earlyBarvni', { n })
  if (c === 11) return t('result.earlyValat', { n })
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
    <p v-if="coached" class="note" data-test="coached">{{ coachedText }}</p>
    <p v-if="hints" class="note" data-test="helped">{{ t('explain.helpedCount', { n: hints }) }}</p>
    <p v-if="diffText" class="diff" data-test="difference">{{ diffText }}</p>
    <p v-if="declarerTricks" class="diff" data-test="declarer-tricks">{{ declarerTricks }}</p>
    <p v-if="early" class="note" data-test="early-end">{{ early }}</p>
    <p v-if="valat" class="note" data-test="valat-note">{{ t('result.valatNote') }}</p>
    <ul v-if="kontras.length" class="kontras" data-test="kontras">
      <li v-for="k in kontras" :key="k">{{ k }}</li>
    </ul>

    <ShareButton v-if="address" name="share-deal" text="share.deal" subject="share.dealTitle" :url="address" />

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
              <span>{{ lineText(l) }}</span><span class="num" :class="{ neg: l.value < 0 }">{{ signed(l.value) }}</span>
            </li>
          </ul>
          <p class="entry" data-test="entry">
            <span>{{ t('result.entry') }}</span><span class="num" :class="{ neg: result.entries[s] < 0 }">{{ signed(result.entries[s]) }}</span>
          </p>
        </div>
      </div>
    </details>

    <GradesHead v-if="review && gradeStatus" :status="gradeStatus" :grades="grades ?? null" @moment="moment" />
    <DealReviewSections v-if="review" ref="sections" :review="review" :explainable="explainable" @why="(k) => emit('why', k)" />
    <p v-else class="note quiet" data-test="review-status">
      {{ statusText }}
    </p>
  </section>
</template>

<style scoped>
/* Spec 035, criterion 12: tokens, the type scale and C3-B panels. Space
   first, the seats' lines on tint, a line only between the folding sections.
   Scores use tabular figures; negatives are red and keep their minus sign. */
.result {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

h2 {
  font-size: var(--t-l);
}

.facts {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 4px 16px;
  margin: 0;
  font-size: var(--t-m);
  align-items: baseline;
}

dt {
  font-size: var(--t-s);
  color: var(--text-soft);
}

dd {
  margin: 0;
}

.note {
  margin: 0;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}

.kontras {
  margin: 0;
  padding-left: 20px;
  font-size: var(--t-s);
}

.seats {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.seat-lines {
  padding: 8px 12px;
  border-radius: var(--r-m);
  background: var(--tint);
}

h3 {
  font-size: var(--t-m);
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 4px;
}

.radelc {
  font-size: var(--t-s);
  font-weight: 400;
  color: var(--text-soft);
}

ul {
  list-style: none;
  margin: 4px 0;
  padding: 0;
  font-size: var(--t-s);
}

li,
.entry {
  display: flex;
  justify-content: space-between;
  gap: 8px;
}

.entry {
  margin: 0;
  padding-top: 4px;
  border-top: 1px solid var(--line);
  font-weight: 700;
  font-size: var(--t-m);
}

.klop-rule {
  grid-column: 1 / -1;
  margin: 0;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.diff {
  margin: 0;
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}

.klop-seat {
  font-variant-numeric: tabular-nums;
}

.klop-seat + .klop-seat::before {
  content: ' · ';
}

.score {
  padding-bottom: 12px;
  border-bottom: 1px solid var(--line);
}

.score summary {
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

.score summary::-webkit-details-marker {
  display: none;
}

/* The fold mark: a chevron drawn with two borders. */
.score summary::after {
  content: '';
  flex: none;
  width: 8px;
  height: 8px;
  margin-right: 4px;
  border-right: 2px solid var(--text-soft);
  border-bottom: 2px solid var(--text-soft);
  transform: rotate(45deg) translate(-2px, -2px);
}

.score[open] summary::after {
  transform: rotate(-135deg) translate(-2px, -2px);
}

.quiet {
  padding: 0;
  background: transparent;
  color: var(--text-soft);
}
</style>
