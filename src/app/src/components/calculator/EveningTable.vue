<!-- The record of the evening of "Računalo" (spec 052, criterion 7). -->
<script setup lang="ts">
import { nextTick, ref } from 'vue'
import { signed, t, type Key } from '../../i18n'
import { useCalculatorStore } from '../../stores/calculator'

const calc = useCalculatorStore()
const SEATS = [0, 1, 2, 3]
const seat = (s: number) => t(`seat.${s}` as Key)
const contract = (c: number) => t(`contract.${c}` as Key)

const emit = defineEmits<{
  /** The record is empty, and the button that emptied it is gone. */
  empty: []
}>()

const asking = ref(false)
const wipeButton = ref<HTMLButtonElement | null>(null)
const no = ref<HTMLButtonElement | null>(null)
async function ask() {
  asking.value = true
  await nextTick()
  no.value?.focus()
}
async function keep() {
  asking.value = false
  await nextTick()
  wipeButton.value?.focus()
}
function wipe() {
  calc.wipe()
  asking.value = false
  emit('empty')
}
function undo() {
  calc.undo()
  if (!calc.rows.length) emit('empty')
}
</script>

<template>
  <section v-if="calc.rows.length" class="record" data-test="calc-record">
    <h2 id="calc-record">{{ t('calc.record') }}</h2>
    <table class="num" aria-labelledby="calc-record">
      <thead>
        <tr>
          <th scope="col">{{ t('result.contract') }}</th>
          <th v-for="s in SEATS" :key="s" scope="col">{{ seat(s) }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="(row, k) in calc.rows" :key="k" data-test="calc-row">
          <th scope="row">{{ contract(row.contract) }}</th>
          <td v-for="s in SEATS" :key="s" :class="{ neg: row.entries[s] < 0, own: row.declarer === s }">{{ signed(row.entries[s]) }}</td>
        </tr>
      </tbody>
      <tfoot>
        <tr data-test="calc-totals">
          <th scope="row">{{ t('calc.total') }}</th>
          <td v-for="s in SEATS" :key="s" :class="{ neg: calc.totals[s] < 0 }">{{ signed(calc.totals[s]) }}</td>
        </tr>
      </tfoot>
    </table>
    <div v-if="!asking" class="actions">
      <button type="button" class="link" data-test="calc-undo" @click="undo">{{ t('calc.undo') }}</button>
      <button ref="wipeButton" type="button" class="link" data-test="calc-wipe" @click="ask">{{ t('calc.wipe') }}</button>
    </div>
    <div v-else class="sure" data-test="calc-sure" @keydown.esc="keep">
      <p role="alert">{{ t('calc.wipeConfirm') }}</p>
      <div class="actions">
        <button ref="no" type="button" class="btn btn-secondary" data-test="calc-wipe-no" @click="keep">{{ t('calc.wipeNo') }}</button>
        <button type="button" class="btn btn-secondary" data-test="calc-wipe-yes" @click="wipe">{{ t('calc.wipeYes') }}</button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.record {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

h2 {
  font-size: var(--t-l);
}

table {
  width: 100%;
  table-layout: fixed;
  border-collapse: collapse;
  font-size: var(--t-s);
}

th,
td {
  padding: 8px 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  text-align: right;
  font-weight: 400;
}

th:first-child {
  text-align: left;
}

thead th {
  color: var(--text-soft);
}

tbody tr,
tfoot tr {
  border-top: 1px solid var(--line);
}

/* The declarer of the row, and the totals. */
.own,
tfoot th,
tfoot td {
  font-weight: 700;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 16px;
}

.sure {
  padding: 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.sure p {
  margin: 0 0 12px;
}
</style>
