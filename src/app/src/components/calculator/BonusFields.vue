<!-- The bonuses of a deal, and what was announced and doubled (spec 052). -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import ChoiceRow from './ChoiceRow.vue'
import type { ClaimSide } from '../../engine/types'
import { kontraFactor } from '../../game/result'
import { kontraLabel } from '../../game/slots'
import { t, type Key } from '../../i18n'
import { announcers, asked, BONUSES, mostKontra, type BonusName } from '../../lib/calculator'
import { useCalculatorStore } from '../../stores/calculator'
import { useRulesStore } from '../../stores/rules'

const calc = useCalculatorStore()
const rules = useRulesStore()
const ask = computed(() => asked(calc.form, rules.values))

const SEATS = [0, 1, 2, 3]
const seat = (s: number) => t(`seat.${s}` as Key)
const SIDES: { value: string; side: ClaimSide | null; label: Key }[] = [
  { value: 'none', side: null, label: 'calc.nobody' },
  { value: 'declarers', side: 'declarers', label: 'calc.declarers' },
  { value: 'opponents', side: 'opponents', label: 'calc.opponents' },
]
/** In a last trick the card may not have been there at all. */
const noneOf = (b: BonusName): Key => (b === 'kraljUltimo' || b === 'pagatUltimo' ? 'calc.notThere' : 'calc.nobody')
const sidesOf = (b: BonusName) => SIDES.map((s) => ({ value: s.value, label: t(s.side ? s.label : noneOf(b)), chosen: calc.form.bonuses[b].side === s.side }))
const players = computed(() => SEATS.map((s) => ({ value: s, label: seat(s), chosen: calc.form.pagatPlayer === s })))

const nameOf = (b: BonusName) => t(`bonus.${BONUSES.indexOf(b)}` as Key)
const levels = computed(() => Array.from({ length: mostKontra(rules.values) + 1 }, (_, level) => ({ level, label: level ? t('calc.kontraLevel', { level: t(`kontra.${level - 1}` as Key), factor: kontraFactor(level) }) : t('calc.noKontra') })))
/** What counts, in words: it stands there when the part is closed too. */
const said = computed(() => [
  ...(ask.value.kontra && calc.form.kontra ? [kontraLabel(0, calc.form.kontra - 1)] : []),
  ...ask.value.bonuses.flatMap((b) => {
    const { by, kontra } = calc.form.bonuses[b]
    if (by === null) return []
    const who = t('calc.saidWho', { bonus: nameOf(b), seat: seat(by) })
    return kontra ? [who, kontraLabel(BONUSES.indexOf(b) + 1, kontra - 1)] : [who]
  }),
])
const there = computed(() => ask.value.kontra || ask.value.bonuses.length > 0)
/** It opens by itself where something is filled in. */
const open = ref(said.value.length > 0)
watch(there, () => (open.value = said.value.length > 0))
const saidTitle = computed(() => t(ask.value.bonuses.length ? 'calc.said' : 'calc.saidKontra'))
const chosen = (e: Event) => (e.target as HTMLSelectElement).value
const announce = (b: BonusName, e: Event) => calc.chooseBonus(b, { by: chosen(e) === '' ? null : Number(chosen(e)) })
</script>

<template>
  <section v-if="ask.bonuses.length" class="part" data-test="calc-bonuses">
    <h2>{{ t('calc.bonuses') }}</h2>
    <p v-if="calc.form.partner !== null" class="soft">{{ t('calc.sides') }}</p>
    <template v-for="b in ask.bonuses" :key="b">
      <ChoiceRow :name="b" :label="t(`calc.made.${b}`)" :options="sidesOf(b)" :columns="3" @pick="(k) => calc.chooseBonus(b, { side: SIDES[k].side })" />
      <ChoiceRow
        v-if="b === 'pagatUltimo' && ask.pagatPlayer"
        name="pagat-player"
        :label="t('calc.pagatPlayer')"
        :hint="t('calc.pagatPlayerHint')"
        :options="players"
        :columns="4"
        @pick="(k) => calc.choose({ pagatPlayer: SEATS[k] })"
      />
    </template>
    <p v-if="ask.bonuses.length === 1" class="soft" data-test="calc-valat-note">{{ t('result.valatNote') }}</p>
  </section>

  <details v-if="there" class="said" :open="open" data-test="calc-said" @toggle="(e) => (open = (e.target as HTMLDetailsElement).open)">
    <summary>
      <span>
        {{ saidTitle }}
        <small v-if="said.length" class="set" data-test="calc-said-set">{{ said.join(', ') }}</small>
      </span>
    </summary>
    <div class="rows">
      <label v-if="ask.kontra" class="row">
        <span>{{ t('calc.kontraGame') }}</span>
        <select data-test="calc-kontra" :value="calc.form.kontra" @change="(e) => calc.choose({ kontra: Number(chosen(e)) })">
          <option v-for="l in levels" :key="l.level" :value="l.level">{{ l.label }}</option>
        </select>
      </label>
      <template v-for="b in ask.bonuses" :key="b">
        <label class="row">
          <span>{{ t('calc.saidBy', { bonus: nameOf(b) }) }}</span>
          <select :data-test="`calc-by-${b}`" :value="calc.form.bonuses[b].by ?? ''" @change="(e) => announce(b, e)">
            <option value="">{{ t('calc.nobody') }}</option>
            <option v-for="s in announcers(calc.form, b)" :key="s" :value="s">{{ seat(s) }}</option>
          </select>
        </label>
        <label v-if="calc.form.bonuses[b].by !== null" class="row inner">
          <span>{{ t('calc.kontraOn', { bonus: nameOf(b) }) }}</span>
          <select :data-test="`calc-kontra-${b}`" :value="calc.form.bonuses[b].kontra" @change="(e) => calc.chooseBonus(b, { kontra: Number(chosen(e)) })">
            <option v-for="l in levels" :key="l.level" :value="l.level">{{ l.label }}</option>
          </select>
        </label>
      </template>
    </div>
  </details>
</template>

<style scoped>
.part {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

h2 {
  font-size: var(--t-l);
}

.soft {
  margin: -12px 0 0;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.said summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: var(--button);
  font-size: var(--t-l);
  font-weight: 700;
  cursor: pointer;
  list-style: none;
}

/* What is set, on a line of its own. */
.set {
  display: block;
  font-size: var(--t-s);
  font-weight: 400;
  color: var(--text-soft);
}

.said summary::-webkit-details-marker {
  display: none;
}

.said summary::after {
  content: '';
  flex: none;
  width: 8px;
  height: 8px;
  margin-right: 4px;
  border-right: 2px solid var(--text-soft);
  border-bottom: 2px solid var(--text-soft);
  transform: rotate(45deg) translate(-2px, -2px);
}

.said[open] summary::after {
  transform: rotate(-135deg) translate(-2px, -2px);
}

.row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  align-items: center;
  gap: 12px;
  padding: 4px 0;
  border-bottom: 1px solid var(--line);
}

.row.inner {
  padding-left: 16px;
}

select {
  width: 100%;
  min-height: var(--button);
  padding: 0 8px;
  border: 0;
  border-radius: var(--r-m);
  background: var(--tint);
  box-shadow: inset 0 0 0 1px var(--slot);
  color: var(--text);
  font: inherit;
}
</style>
