<!-- An entry that was not taken (spec 029, criteria 9 and 10; D315): why,
     the entries it does not fit, and the ways on. During a correction it
     also says what is corrected and what follows. -->
<script setup lang="ts">
import { computed } from 'vue'
import type { AdviserEntry, AdviserRefusal } from '../../engine/types'
import { slotCard, slotGroup } from '../../game/slots'
import { entryPlace, groupStart, groupText } from '../../game/entries'
import { t, type Key } from '../../i18n'
import type { Correction } from '../../lib/storage'
import type { Refused } from '../../stores/adviser'

const props = defineProps<{
  entries: readonly AdviserEntry[]
  refused: Refused | null
  fix: Correction | null
  hand: readonly number[]
  busy?: boolean
}>()
const emit = defineEmits<{ undo: []; fix: [entry: number]; keep: []; skip: []; dropRest: []; drop: [] }>()

/** A refused entry reads as it would after the ones before it. */
const textOf = (list: readonly AdviserEntry[]) => groupText([...props.entries, ...list], props.entries.length)

const cardOf = (e: AdviserEntry): number | null => {
  if (e.kind === 'act') return ['play', 'discard'].includes(slotGroup(e.slot)) ? slotCard(e.slot) : null
  return e.kind === 'noMoreShown' ? null : e.card
}
/** The learner's own move was refused: perhaps the hand was entered wrong. */
const ownMove = computed(() => {
  const first = props.refused?.entries[0]
  return first?.kind === 'act' && first.seat === 0
})
/** In a correction: what was refused is the old entry itself, not a new try. */
const oldOne = computed(() => !!props.fix && JSON.stringify(props.refused?.entries) === JSON.stringify(props.fix.original))
/** The learner's own cards are part of the reason. */
const ownHand = computed(() => {
  const r = props.refused
  if (!r) return false
  if (r.why.kind === 'contradicts' && r.why.ownHand) return true
  const first = r.entries[0]
  const card = cardOf(first)
  return card !== null && !ownMove.value && props.hand.includes(card)
})
const text = computed(() => {
  const r = props.refused
  if (!r) return ''
  const entry = textOf(r.entries)
  const why: AdviserRefusal = r.why
  if (why.kind === 'outOfTurn') return t('adviser.refused.outOfTurn', { seat: t(`seat.${why.seat}` as Key), entry })
  return t(`adviser.refused.${why.kind}`, { entry })
})
/** The entries named, each group once. */
const named = computed(() => {
  const why = props.refused?.why
  if (why?.kind !== 'notLegal' && why?.kind !== 'contradicts') return []
  return [...new Set(why.entries.map((k) => groupStart(props.entries, k)))]
    .sort((a, b) => a - b)
    .map((k) => ({ k, text: t('adviser.entry.at', { entry: groupText(props.entries, k), place: entryPlace(props.entries, k) }) }))
})
/** A contradiction can come from a broken rule; a slip of the finger cannot. */
const broken = computed(() => ['contradicts', 'notLegal', 'notFound'].includes(props.refused?.why.kind ?? ''))

const fixing = computed(() => {
  const o = props.fix?.original
  if (!o) return ''
  return t('adviser.fixing', { entry: o === 'hand' ? t('adviser.myHand') : textOf(o) })
})
const rest = computed(() => props.fix?.tail.length ?? 0)
</script>

<template>
  <section v-if="refused || fix" class="box" data-test="refusal">
    <template v-if="refused">
      <p class="why" data-test="refusal-text" role="alert">{{ text }}</p>
      <p v-if="ownHand" data-test="refusal-own">{{ t('adviser.refused.ownHand') }}</p>
      <template v-if="named.length">
        <p>{{ t('adviser.refused.entries') }}</p>
        <ul>
          <li v-for="n in named" :key="n.k" data-test="refusal-entry" :data-entry="n.k">
            <span>{{ n.text }}</span>
            <button type="button" class="btn btn-secondary" data-test="refusal-fix" :aria-label="t('adviser.fixEntry', { entry: n.text })" :disabled="busy" @click="emit('fix', n.k)">
              {{ t('adviser.fix') }}
            </button>
          </li>
        </ul>
      </template>
      <div class="actions">
        <button v-if="entries.length && !fix" type="button" class="btn btn-secondary" data-test="refusal-undo" :disabled="busy" @click="emit('undo')">{{ t('adviser.undo') }}</button>
        <button v-if="ownHand || ownMove" type="button" class="btn btn-secondary" data-test="refusal-hand" :disabled="busy" @click="emit('fix', -1)">{{ t('adviser.fixHand') }}</button>
      </div>
      <button v-if="broken" type="button" class="link" data-test="refusal-drop" :disabled="busy" @click="emit('drop')">{{ t('adviser.refused.drop') }}</button>
    </template>
    <template v-if="fix">
      <p v-if="!oldOne" class="why" data-test="fixing">{{ fixing }}</p>
      <p v-if="rest" data-test="fixing-rest">{{ t('adviser.fixingRest', { n: rest }) }}</p>
      <div class="actions">
        <button v-if="!oldOne" type="button" class="btn btn-secondary" data-test="fix-keep" :disabled="busy" @click="emit('keep')">{{ t('adviser.fixingKeep') }}</button>
        <button v-if="oldOne" type="button" class="btn btn-secondary" data-test="fix-skip" :disabled="busy" @click="emit('skip')">{{ t('adviser.fixingSkip') }}</button>
        <button v-if="rest || refused" type="button" class="btn btn-secondary" data-test="fix-drop" :disabled="busy" @click="emit('dropRest')">{{ t('adviser.fixingDrop') }}</button>
      </div>
    </template>
  </section>
</template>

<style scoped>
.box {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 0 6px;
  padding: 12px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}

.why {
  font-size: var(--t-m);
  font-weight: 700;
}

ul {
  margin: 0;
  padding: 0;
  list-style: none;
}

li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 4px 0;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.actions:empty {
  display: none;
}

.btn {
  min-height: var(--target);
  padding: 0 12px;
  font-size: var(--t-s);
}

.link {
  justify-content: flex-start;
  text-align: left;
}
</style>
