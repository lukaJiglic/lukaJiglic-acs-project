<!-- What stays from deal to deal in "Računalo" (spec 052, criterion 7): the
     names, the radelci and the rules. -->
<script setup lang="ts">
import { t, type Key } from '../../i18n'
import { navigate } from '../../lib/router'
import { NAME_LENGTH } from '../../stores/adviser'
import { MOST_RADELCI, useCalculatorStore } from '../../stores/calculator'
import { useRulesStore } from '../../stores/rules'

const calc = useCalculatorStore()
const rules = useRulesStore()
const seat = (s: number) => t(`seat.${s}` as Key)
const name = (s: number, e: Event) => calc.setName(s, (e.target as HTMLInputElement).value)
</script>

<template>
  <section class="table" data-test="calc-table">
    <h2>{{ t('calc.table') }}</h2>
    <ul class="people">
      <li v-for="s in [0, 1, 2, 3]" :key="s">
        <input
          v-if="s > 0"
          type="text"
          autocomplete="off"
          :maxlength="NAME_LENGTH"
          :value="calc.names[s - 1]"
          :placeholder="seat(s)"
          :aria-label="t('adviser.nameOf', { seat: seat(s) })"
          :data-test="`calc-name-${s}`"
          @input="(e) => name(s, e)"
        />
        <span v-else>{{ seat(0) }}</span>
        <button type="button" class="btn btn-secondary round" :aria-label="t('adviser.less', { seat: seat(s) })" :data-test="`calc-less-${s}`" :disabled="calc.radelci[s] === 0" @click="calc.setRadelci(s, calc.radelci[s] - 1)">−</button>
        <span class="count num" :data-test="`calc-radelci-${s}`">{{ calc.radelci[s] }}</span>
        <button type="button" class="btn btn-secondary round" :aria-label="t('adviser.more', { seat: seat(s) })" :data-test="`calc-more-${s}`" :disabled="calc.radelci[s] >= MOST_RADELCI" @click="calc.setRadelci(s, calc.radelci[s] + 1)">+</button>
      </li>
    </ul>
    <button type="button" class="rules" data-test="rules-open" @click="navigate('rules')">
      <span class="soft">{{ t('setup.rules') }}</span>
      <span class="value" data-test="rules-line">{{ rules.label }}</span>
    </button>
  </section>
</template>

<style scoped>
h2 {
  font-size: var(--t-l);
}

.people {
  margin: 8px 0 0;
  padding: 0;
  list-style: none;
}

li {
  display: grid;
  grid-template-columns: 1fr var(--button) 32px var(--button);
  align-items: center;
  gap: 8px;
  padding: 4px 0;
  border-bottom: 1px solid var(--line);
}

input {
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
}

.count {
  text-align: center;
  font-weight: 700;
}

.round {
  padding: 0;
}

.rules {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 12px;
  width: 100%;
  min-height: var(--target);
  padding: 12px 0 0;
  border: 0;
  background: none;
  color: var(--text);
  text-align: left;
  cursor: pointer;
}

.soft {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.value {
  font-weight: 700;
}

.value::after {
  content: ' ›';
}
</style>
