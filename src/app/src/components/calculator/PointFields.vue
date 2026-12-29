<!-- The card points of the two sides, or of each player in a klop (spec 052,
     criterion 5). One side gives the other; the last field of a klop fills
     itself. -->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { t, type Key } from '../../i18n'
import { ALL_POINTS, asked, klopPoints, pointsIn } from '../../lib/calculator'
import { useCalculatorStore } from '../../stores/calculator'
import { useRulesStore } from '../../stores/rules'

const calc = useCalculatorStore()
const rules = useRulesStore()
const ask = computed(() => asked(calc.form, rules.values))
const seat = (s: number) => t(`seat.${s}` as Key)

const klop = computed(() => klopPoints(calc.form.klop))
const others = computed(() => (calc.form.points === null ? null : ALL_POINTS - calc.form.points))
/** The field under the fingers keeps what is typed; it does not fill itself meanwhile. */
const editing = ref<{ id: string; text: string } | null>(null)
const shown = (id: string, points: number | null) => (editing.value?.id === id ? editing.value.text : (points ?? ''))
function enter(id: string, e: Event) {
  const field = e.target as HTMLInputElement
  editing.value = { id, text: field.value }
  field.select()
}
/** What was understood stands in the field. */
function typed(id: string, e: Event): number | null {
  const field = e.target as HTMLInputElement
  const points = pointsIn(field.value)
  field.value = points === null ? '' : String(points)
  editing.value = { id, text: field.value }
  return points
}
/** With a partner the points are those of both. */
const declarers = computed(() => t(calc.form.partner === null ? 'calc.declarers' : 'calc.declarersBoth'))
const ownPoints = (e: Event) => calc.choose({ points: typed('own', e) })
function otherPoints(e: Event) {
  const points = typed('others', e)
  calc.choose({ points: points === null ? null : ALL_POINTS - points })
}
</script>

<template>
  <fieldset v-if="ask.points" class="points" data-test="calc-points">
    <legend>{{ t('result.points') }}</legend>
    <label>
      <span>{{ declarers }}</span>
      <input type="text" inputmode="numeric" autocomplete="off" data-test="calc-own" :value="shown('own', calc.form.points)" @focus="(e) => enter('own', e)" @blur="editing = null" @input="ownPoints" />
    </label>
    <label>
      <span>{{ t('calc.opponents') }}</span>
      <input type="text" inputmode="numeric" autocomplete="off" data-test="calc-others" :value="shown('others', others)" @focus="(e) => enter('others', e)" @blur="editing = null" @input="otherPoints" />
    </label>
    <label v-if="ask.card" class="card">
      <input type="checkbox" data-test="calc-card" :checked="calc.form.onACard" @change="calc.choose({ onACard: !calc.form.onACard })" />
      <span>{{ t('calc.card') }}</span>
    </label>
  </fieldset>

  <fieldset v-if="ask.klop" class="points" data-test="calc-klop">
    <legend>{{ t('calc.klop') }}</legend>
    <small class="hint">{{ t('calc.klopHint') }}</small>
    <label v-for="s in [0, 1, 2, 3]" :key="s">
      <span>{{ seat(s) }}</span>
      <input
        type="text"
        inputmode="numeric"
        autocomplete="off"
        :data-test="`calc-klop-${s}`"
        :value="shown(`klop${s}`, klop[s])"
        @focus="(e) => enter(`klop${s}`, e)"
        @blur="editing = null"
        @input="(e) => calc.setKlop(s, typed(`klop${s}`, e))"
      />
    </label>
  </fieldset>
</template>

<style scoped>
.points {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px 12px;
  margin: 0;
  padding: 0;
  border: 0;
}

legend {
  margin-bottom: 4px;
  padding: 0;
  font-weight: 700;
}

label {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.hint,
.card {
  grid-column: 1 / -1;
}

.hint {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.card {
  flex-direction: row;
  align-items: center;
  gap: 8px;
  color: var(--text);
}

input[type='checkbox'] {
  width: var(--target);
  height: var(--target);
  margin: 0;
  accent-color: var(--navy);
}

input[type='text'] {
  width: 100%;
  min-width: 0;
  min-height: var(--button);
  padding: 0 12px;
  border: 0;
  border-radius: var(--r-m);
  background: var(--tint);
  box-shadow: inset 0 0 0 1px var(--slot);
  color: var(--text);
  font: inherit;
  font-size: var(--t-l);
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}
</style>
