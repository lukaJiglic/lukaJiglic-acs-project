<!-- SC-04, the explanation panel (spec 025, criterion 13). Layer 1: what the
     agent would do and why. Layer 2 ("Več"): every action, the parts of the
     estimated result, the measured errors. It renders the clauses of
     src/explain/clauses.ts and holds no text and no condition of its own.
     The cards the choice depends on (layer 2) and the learner's move against
     the agent's (layer 3) are computed only when shown (spec 027). -->
<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import type { Explanation, Why } from '../../engine/types'
import { contrastMove, explainPanel, percent, whyClauses } from '../../explain/clauses'
import { t, type Key } from '../../i18n'
import type { ModelSignals } from '../../model/signals'

const props = defineProps<{
  /** hint: over the seats, the hand stays free; review: a sheet with both layers. */
  mode: 'hint' | 'review'
  status: 'loading' | 'ready' | 'failed'
  explanation: Explanation | null
  signals: ModelSignals | null
  /** The user's own move to mark next to the agent's (spec 026, criterion 14). */
  own?: readonly number[]
  /** The numbers of spec 027 for this decision; without it neither is shown. */
  why?: (choice: number, wanted?: number) => Promise<Why>
  /** "Igraj od tu" at this decision (spec 050, criterion 10). */
  playable?: boolean
  /** The deal could not be opened there. */
  refused?: boolean
}>()
const emit = defineEmits<{ close: []; play: [] }>()

const more = ref(props.mode === 'review')
const panel = computed(() => (props.explanation && props.signals ? explainPanel(props.explanation, props.signals) : null))

/** What was computed for the decision shown; null before and after a failure. */
const computedWhy = ref<Why | null>(null)
const computing = ref(false)
/** What was asked last: the decision and the learner's move. */
let askedFor: Explanation | null = null
let askedMove: number | null = null
let asks = 0
const wanted = computed(() => (props.explanation ? contrastMove(props.explanation, props.own) : null))
const spec027 = computed(() => (props.explanation && panel.value ? whyClauses(props.explanation, computedWhy.value, props.own) : null))
watch(
  () => [props.status === 'ready' && !!panel.value, more.value || wanted.value !== null, props.explanation, wanted.value] as const,
  async ([ready, shown, e, move]) => {
    if (e !== askedFor || move !== askedMove) {
      computedWhy.value = null
      computing.value = false
      askedFor = null
      asks++
    }
    if (!ready || !shown || !e || !props.why || e === askedFor) return
    askedFor = e
    askedMove = move
    const ask = ++asks
    computing.value = true
    let next: Why | null = null
    try {
      next = await props.why(e.choice, move ?? undefined)
    } catch (err) {
      console.warn(err)
    }
    // Another decision or move meanwhile: this answer is for the one before.
    if (ask !== asks) return
    computedWhy.value = next
    computing.value = false
  },
  { immediate: true },
)

/** The facts run on in one line; the other sentences stand alone. */
const isFact = (id: string) => id === 'F1' || id === 'F2' || id === 'F3'
const sentences = computed(() => panel.value?.layer1.filter((c) => !isFact(c.id) && c.id !== 'P1') ?? [])
const partner = computed(() => panel.value?.layer1.find((c) => c.id === 'P1') ?? null)
const facts = computed(() => panel.value?.layer1.filter((c) => isFact(c.id)) ?? [])

const seatName = (s: number) => t(`seat.${s}` as Key)
const title = computed(() => {
  const e = props.explanation
  if (props.mode === 'hint' || !e) return t('explain.title')
  if (e.level === null || e.level === 'user') return t('explain.titleSeat', { seat: seatName(e.seat) })
  return t('explain.titleLevel', { seat: seatName(e.seat), level: t(`level.short.${e.level}` as Key) })
})
const statusText = computed(() => t(props.status === 'failed' ? 'explain.failed' : 'explain.loading'))
const isOwn = (slot: number) => props.own?.includes(slot) ?? false
const width = (share: number) => ({ width: `${Math.round(share * 1000) / 10}%` })

// The panel takes the focus, so a keyboard and a screen reader land on it
// and Esc closes it. "Namig" leaves the page when the panel opens.
const root = ref<HTMLElement | null>(null)
onMounted(() => root.value?.focus({ preventScroll: true }))
watch(
  () => props.explanation,
  () => (more.value = props.mode === 'review'),
)
</script>

<template>
  <section
    ref="root"
    class="explain"
    :class="`as-${mode}`"
    data-test="explain"
    tabindex="-1"
    :aria-label="title"
    @keydown.esc.stop="emit('close')"
  >
    <header class="head">
      <h2>{{ title }}</h2>
      <button type="button" class="x" data-test="explain-close" :aria-label="t('explain.close')" @click="emit('close')">
        <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M3 3l10 10M13 3L3 13" stroke="currentColor" stroke-width="2" fill="none" /></svg>
      </button>
    </header>

    <p v-if="status !== 'ready' || !panel" class="quiet" data-test="explain-status" role="status">
      {{ statusText }}
    </p>
    <template v-else>
      <div class="layer1" data-test="layer1" role="status">
        <p v-for="c in sentences" :key="c.id" class="clause" :class="c.id" data-test="clause" :data-id="c.id">{{ t(c.key, c.params) }}</p>
        <div v-if="partner" class="partner">
          <p class="clause" data-test="clause" :data-id="partner.id">{{ t(partner.key, partner.params) }}</p>
          <div v-for="b in panel.partner" :key="b.seat" class="bar-row seat" data-test="partner-bar" :data-seat="b.seat">
            <span class="name">{{ seatName(b.seat) }}</span>
            <span class="track"><span class="fill" :style="width(b.share)"></span></span>
            <span class="num">{{ percent(b.share) }}</span>
          </div>
        </div>
        <p v-if="facts.length" class="facts">
          <span v-for="(c, i) in facts" :key="i" data-test="clause" :data-id="c.id">{{ t(c.key, c.params) }}</span>
        </p>
        <p class="quiet">{{ t('explain.unit') }}</p>
      </div>
      <div v-if="spec027?.contrast.length" class="layer3" data-test="layer3">
        <p v-for="c in spec027.contrast" :key="c.id" class="clause" data-test="clause" :data-id="c.id">{{ t(c.key, c.params) }}</p>
        <p v-if="computing" class="quiet" data-test="why-wait" role="status">{{ t('explain.computing') }}</p>
      </div>
      <div v-if="playable" class="from">
        <button type="button" class="btn btn-secondary" data-test="play-from" @click="emit('play')">{{ t('whatIf.from') }}</button>
        <p class="quiet">{{ t('whatIf.fromHint') }}</p>
        <p v-if="refused" data-test="play-refused" role="status">{{ t('single.refused') }}</p>
      </div>
      <button v-if="mode === 'hint'" type="button" class="btn btn-secondary more" data-test="explain-more" :aria-expanded="more" @click="more = !more">
        {{ more ? t('explain.less') : t('explain.more') }}
      </button>

      <div v-if="more" class="layer2" data-test="layer2">
        <div v-if="spec027?.weights.length" class="weights" data-test="weights">
          <p v-for="(c, i) in spec027.weights" :key="i" class="clause" :class="c.id" data-test="clause" :data-id="c.id">{{ t(c.key, c.params) }}</p>
        </div>
        <p v-else-if="computing && !spec027?.contrast.length" class="quiet" data-test="why-wait" role="status">{{ t('explain.computing') }}</p>
        <h3>{{ t('explain.actions') }}</h3>
        <p class="quiet">{{ t(panel.actionsNote) }}</p>
        <div
          v-for="a in panel.actions"
          :key="a.slot"
          class="bar-row action"
          :class="{ choice: a.choice, bare: a.q === null }"
          data-test="action-row"
          :data-slot="a.slot"
        >
          <span class="name">{{ a.label }}<span v-if="a.choice" class="tag" data-test="choice-tag">{{ t('explain.mark') }}</span><span v-if="isOwn(a.slot)" class="tag own" data-test="own-tag">{{ t('coach.own') }}</span></span>
          <span class="track"><span class="fill" :style="width(a.share)"></span></span>
          <span class="num" data-test="row-pi">{{ a.pi }}</span>
          <span v-if="a.q !== null" class="num q" data-test="row-q">{{ a.q }}</span>
        </div>
        <template v-if="panel.rare.length">
          <h4>{{ t('explain.rare') }}</h4>
          <ul class="rare">
            <li v-for="r in panel.rare" :key="r.slot" data-test="rare-row" :data-slot="r.slot">
              {{ r.label }}<span v-if="r.choice" class="tag" data-test="choice-tag">{{ t('explain.mark') }}</span><span v-if="isOwn(r.slot)" class="tag own" data-test="own-tag">{{ t('coach.own') }}</span> <span class="soft">{{ r.untrained ? t('explain.untrained') : t('explain.rareNote') }}</span>
            </li>
          </ul>
        </template>
        <template v-if="panel.parts.length">
          <h3>{{ t('explain.parts') }}</h3>
          <dl class="parts">
            <template v-for="p in panel.parts" :key="p.part">
              <dt>{{ t(p.key) }}</dt>
              <dd class="num" data-test="part" :data-part="p.part">{{ p.value }}</dd>
            </template>
            <dt class="sum">{{ t('explain.total') }}</dt>
            <dd class="num sum" data-test="part-total">{{ panel.total }}</dd>
          </dl>
        </template>
        <p v-for="c in panel.notes" :key="c.id" class="quiet" data-test="clause" :data-id="c.id">{{ t(c.key, c.params) }}</p>
        <button v-if="mode === 'hint'" type="button" class="btn btn-secondary fold" data-test="layer2-close" @click="more = false">
          {{ t('table.close') }}
        </button>
      </div>
    </template>
  </section>
</template>

<style scoped>
/* A white sheet that floats: a shadow, no border (template C3-B). */
.explain {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 4px 12px 12px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
  font-size: var(--t-s);
}

.from {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
}

.explain:focus {
  outline: none;
}

/* Over the seats and the trick: the hand and the action bar stay free. */
.explain.as-hint {
  position: absolute;
  inset: 4px 4px auto;
  z-index: 10;
  max-height: calc(100% - 8px);
  overflow-y: auto;
}

.explain.as-review {
  position: fixed;
  inset: auto 0 0;
  z-index: 35;
  max-width: var(--column);
  max-height: 88dvh;
  margin: 0 auto;
  padding: 8px 16px 20px;
  overflow-y: auto;
  border-radius: var(--r-l) var(--r-l) 0 0;
}

.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

h2 {
  font-size: var(--t-m);
}

h3,
h4 {
  margin: 8px 0 0;
  font-size: var(--t-s);
}

.x {
  display: grid;
  place-items: center;
  width: var(--target);
  height: var(--target);
  margin-right: -12px;
  border: 0;
  background: none;
  color: var(--text);
  cursor: pointer;
}

.layer1,
.layer2,
.layer3,
.weights,
.partner {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.clause,
.quiet,
.facts {
  margin: 0;
  line-height: 1.35;
}

/* The learner's move against the agent's stands apart from the rest. */
.layer3 {
  padding: 8px 12px;
  border-radius: var(--r-s);
  background: var(--tint);
}

.clause.A0 {
  font-weight: 700;
}

/* What the agent would do comes first and largest. */
.clause.T1,
.clause.T2 {
  font-size: var(--t-m);
  font-weight: 700;
}

.facts {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 8px;
}

.quiet,
.soft {
  color: var(--text-soft);
}

.bar-row {
  display: grid;
  align-items: center;
  gap: 8px;
}

.bar-row.seat {
  grid-template-columns: 64px 1fr 48px;
}

.bar-row.action {
  grid-template-columns: minmax(0, 5fr) minmax(40px, 4fr) 48px 40px;
  padding: 4px 0;
  border-bottom: 1px solid var(--line);
}

/* Card play: a row has no estimate (D365). */
.bar-row.action.bare {
  grid-template-columns: minmax(0, 5fr) minmax(40px, 4fr) 48px;
}

.track {
  height: 8px;
  border-radius: var(--r-s);
  background: var(--tint);
}

.fill {
  display: block;
  height: 100%;
  border-radius: var(--r-s);
  background: var(--navy);
}

.num {
  text-align: right;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.q,
.choice .name {
  font-weight: 700;
}

/* The agent's move: a word, not a colour alone. */
.tag {
  margin-left: 6px;
  padding: 0 6px;
  border-radius: var(--r-s);
  background: var(--navy);
  color: var(--on-navy);
  font-weight: 400;
}

.tag.own {
  background: var(--ground);
  color: var(--text);
  box-shadow: inset 0 0 0 1px var(--navy);
}

.rare {
  margin: 0;
  padding-left: 18px;
}

.parts {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 4px 16px;
  margin: 0;
}

.parts dd {
  margin: 0;
}

.sum {
  padding-top: 4px;
  border-top: 2px solid var(--navy);
  font-weight: 700;
}

/* Layer 2 in Play is a sheet from below. */
.as-hint .layer2 {
  position: fixed;
  inset: auto 0 0;
  z-index: 35;
  max-width: var(--column);
  max-height: 80dvh;
  margin: 0 auto;
  padding: 12px 16px 20px;
  overflow-y: auto;
  border-radius: var(--r-l) var(--r-l) 0 0;
  background: var(--ground);
  box-shadow: var(--shadow-float);
}

.fold {
  margin-top: 8px;
}

/* From 900 px on the panel stands beside the table (SC-04); the table moves
   left to make room (TableView). */
@media (min-width: 900px) {
  .explain.as-hint {
    position: fixed;
    inset: 60px auto auto calc(50% + 128px);
    width: 320px;
    max-height: calc(100dvh - 76px);
  }

  .as-hint .layer2 {
    position: static;
    max-height: none;
    padding: 0;
    overflow: visible;
    border-radius: 0;
    box-shadow: none;
  }

  .fold {
    display: none;
  }
}
</style>
