<!-- "Računalo" (spec 052): what happened in a deal at a real table goes in,
     what each player writes comes out. No card is entered, and no model is
     needed. -->
<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import BonusFields from '../components/calculator/BonusFields.vue'
import ChoiceRow from '../components/calculator/ChoiceRow.vue'
import EveningTable from '../components/calculator/EveningTable.vue'
import PointFields from '../components/calculator/PointFields.vue'
import TableFields from '../components/calculator/TableFields.vue'
import PageBar from '../components/PageBar.vue'
import SeatLines from '../components/table/SeatLines.vue'
import type { CalculatorAnswer } from '../engine/types'
import { seatNames, t, type Key } from '../i18n'
import { asked, contractsOf, SOLO_BREZ } from '../lib/calculator'
import { useCalculatorStore } from '../stores/calculator'
import { useRulesStore } from '../stores/rules'

const calc = useCalculatorStore()
const rules = useRulesStore()
const form = computed(() => calc.form)
const ask = computed(() => asked(calc.form, rules.values))

const SEATS = [0, 1, 2, 3]
const seat = (s: number) => t(`seat.${s}` as Key)
// The names of the evening stand in every line while the page is open.
watch(
  () => calc.names,
  (names) => (seatNames.value = names.map((n) => n.trim())),
  { immediate: true, flush: 'sync' },
)

const contracts = computed(() => contractsOf(rules.values).map((c) => ({ value: c, label: t(`contract.${c}` as Key), chosen: form.value.contract === c })))
const declarers = computed(() => SEATS.map((s) => ({ value: s, label: seat(s), chosen: form.value.declarer === s })))
/** The seat of each answer; null: the declarer played alone. */
const partnerSeats = computed(() => [...SEATS.filter((s) => s !== form.value.declarer), null])
const partners = computed(() =>
  partnerSeats.value.map((s) =>
    s === null ? { value: 'none', label: t('calc.alone'), chosen: form.value.alone } : { value: s, label: seat(s), chosen: form.value.partner === s },
  ),
)
const ends = computed(() => [
  { value: 'yes', label: t('calc.won'), chosen: form.value.won === true },
  { value: 'no', label: t('calc.lost'), chosen: form.value.won === false },
])
const mondSeats = [null, ...SEATS]
const monds = computed(() => mondSeats.map((s) => ({ value: s ?? 'none', label: s === null ? t('calc.nobody') : seat(s), chosen: form.value.mond === s })))

/** When the mond is lost, under the contract, the valat and the rules (S22). */
const mondHint = computed(() => {
  const keys: Key[] = ['calc.mondHint']
  if (rules.values.S22 === 'b') keys.push('calc.mondHint.pagat')
  if (form.value.contract === SOLO_BREZ) keys.push('calc.mondHint.brez')
  else if (form.value.bonuses.valat.side !== 'declarers') keys.push('calc.mondHint.talon')
  return keys.map((k) => t(k)).join(' ')
})

const answer = ref<CalculatorAnswer | null>(null)
const failed = ref(false)
let asks = 0
/** The answer to the sheet as it stands now. */
let coming: Promise<void> = Promise.resolve()
async function reckon(): Promise<void> {
  const mine = ++asks
  failed.value = false
  if (!('sheet' in calc.filled)) {
    answer.value = null
    return
  }
  try {
    const got = await calc.reckon(calc.filled.sheet)
    if (mine === asks) answer.value = got
  } catch (err) {
    console.error(err)
    if (mine === asks) [answer.value, failed.value] = [null, true]
  }
}
watch(
  () => ('sheet' in calc.filled ? JSON.stringify(calc.filled.sheet) : ''),
  () => (coming = reckon()),
  { immediate: true, flush: 'sync' },
)
onBeforeUnmount(() => {
  asks = -1
  seatNames.value = []
})

const result = computed(() => (answer.value && 'result' in answer.value ? answer.value.result : null))
/** What is missing, or what cannot be. */
const status = computed(() => {
  if (failed.value) return t('calc.failed')
  if ('missing' in calc.filled) return t(`calc.missing.${calc.filled.missing}`)
  if (answer.value && 'refused' in answer.value) return t(`calc.refused.${answer.value.refused}`)
  return ''
})
/** The first question: the next deal begins there. */
async function toStart() {
  await nextTick()
  document.querySelector<HTMLElement>('[data-test=calc-contract-0]')?.focus()
}
/** The lines of the sheet before stand until the new ones come; they are never added. */
let adding = false
async function add() {
  if (adding) return
  adding = true
  // The form may change once more meanwhile.
  for (let last; last !== coming; ) await (last = coming)
  adding = false
  if (!result.value) return
  calc.add(result.value)
  await toStart()
}
</script>

<template>
  <div>
    <PageBar :title="t('calc.title')" />
    <main class="column page" data-test="page">
      <p class="intro">{{ t('calc.intro') }}</p>

      <ChoiceRow name="contract" :label="t('calc.contract')" :options="contracts" :columns="3" @pick="(k) => calc.choose({ contract: contracts[k].value })" />
      <ChoiceRow v-if="ask.declarer" name="declarer" :label="t('calc.declarer')" :options="declarers" :columns="4" @pick="(k) => calc.choose({ declarer: SEATS[k] })" />
      <ChoiceRow
        v-if="ask.partner && form.declarer !== null"
        name="partner"
        :label="t('calc.partner')"
        :hint="t('calc.partnerHint')"
        :options="partners"
        :columns="4"
        @pick="(k) => calc.choose({ partner: partnerSeats[k], alone: partnerSeats[k] === null })"
      />
      <PointFields />
      <ChoiceRow v-if="ask.won" name="won" :label="t('calc.end')" :options="ends" :columns="2" @pick="(k) => calc.choose({ won: k === 0 })" />
      <BonusFields />
      <ChoiceRow v-if="ask.mond" name="mond" :label="t('calc.mond')" :hint="mondHint" :options="monds" :columns="3" @pick="(k) => calc.choose({ mond: mondSeats[k] })" />

      <section class="out" data-test="calc-out">
        <h2>{{ t('calc.result') }}</h2>
        <p class="status" role="status" data-test="calc-status">{{ status }}</p>
        <template v-if="result">
          <SeatLines :result="result" />
          <dl class="after num" data-test="calc-after">
            <dt>{{ t('calc.after') }}</dt>
            <dd v-for="s in SEATS" :key="s" :data-test="`calc-after-${s}`">{{ t('calc.afterSeat', { seat: seat(s), n: result.radelciAfter[s] }) }}</dd>
          </dl>
          <button type="button" class="btn btn-primary" data-test="calc-add" @click="add">{{ t('calc.add') }}</button>
        </template>
        <button type="button" class="btn btn-secondary" data-test="calc-clear" @click="calc.clear()">{{ t('calc.clear') }}</button>
      </section>

      <EveningTable @empty="toStart" />
      <TableFields />
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 24px;
  padding-top: 16px;
  padding-bottom: 32px;
}

.intro,
.status {
  margin: 0;
}

h2 {
  font-size: var(--t-l);
}

.out {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.after {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 12px;
  margin: 0;
  font-size: var(--t-s);
}

.after dt {
  width: 100%;
  color: var(--text-soft);
}

.after dd {
  margin: 0;
}
</style>
