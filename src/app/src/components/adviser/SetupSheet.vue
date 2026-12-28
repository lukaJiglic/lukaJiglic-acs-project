<!-- A-1 (spec 029): who dealt, the names, the radelci and the rules. -->
<script setup lang="ts">
import { computed, watch } from 'vue'
import { t, type Key } from '../../i18n'
import { navigate } from '../../lib/router'
import { NAME_LENGTH, useAdviserStore } from '../../stores/adviser'
import { useRulesStore } from '../../stores/rules'

const adviser = useAdviserStore()
const rules = useRulesStore()
const setup = computed(() => adviser.setup)
watch(setup, () => adviser.keepSetup(), { deep: true })
const SEATS = [0, 1, 2, 3]
/** More than anybody has at a table. */
const MOST = 9

/** The name typed in, or the seat's own. */
const name = (s: number) => (s > 0 && setup.value.names[s - 1].trim()) || t(`seat.${s}` as Key)
const step = (s: number, by: number) => (setup.value.radelci[s] = Math.min(MOST, Math.max(0, setup.value.radelci[s] + by)))
</script>

<template>
  <section class="sheet" data-test="adviser-setup">
    <p>{{ t('adviser.intro') }}</p>

    <h2 id="adviser-who">{{ t('adviser.who') }}</h2>
    <div class="dealers" role="group" aria-labelledby="adviser-who">
      <button
        v-for="s in SEATS"
        :key="s"
        type="button"
        class="choice"
        :data-test="`dealer-${s}`"
        :aria-pressed="setup.dealer === s ? 'true' : 'false'"
        @click="setup.dealer = s"
      >
        {{ name(s) }}
      </button>
    </div>

    <h2>{{ t('adviser.names') }}</h2>
    <div class="names">
      <label v-for="s in [1, 2, 3]" :key="s">
        <span>{{ t(`seat.${s}` as Key) }}</span>
        <input
          v-model="setup.names[s - 1]"
          type="text"
          autocomplete="off"
          :maxlength="NAME_LENGTH"
          :data-test="`name-${s}`"
          :aria-label="t('adviser.nameOf', { seat: t(`seat.${s}` as Key) })"
        />
      </label>
    </div>

    <h2>{{ t('adviser.radelci') }}</h2>
    <ul class="radelci">
      <li v-for="s in SEATS" :key="s">
        <span class="who">{{ name(s) }}</span>
        <button type="button" class="btn btn-secondary round" :aria-label="t('adviser.less', { seat: name(s) })" :data-test="`radelc-less-${s}`" :disabled="setup.radelci[s] === 0" @click="step(s, -1)">−</button>
        <span class="num" :data-test="`radelc-${s}`">{{ setup.radelci[s] }}</span>
        <button type="button" class="btn btn-secondary round" :aria-label="t('adviser.more', { seat: name(s) })" :data-test="`radelc-more-${s}`" :disabled="setup.radelci[s] === MOST" @click="step(s, 1)">+</button>
      </li>
    </ul>

    <button type="button" class="rules" data-test="rules-open" @click="navigate('rules')">
      <span class="soft">{{ t('setup.rules') }}</span>
      <span class="value" data-test="rules-line">{{ rules.label }}</span>
    </button>

    <button type="button" class="btn btn-primary" data-test="adviser-begin" :disabled="setup.dealer === null || adviser.busy" @click="adviser.begin(rules.text)">
      {{ t('adviser.begin') }}
    </button>
    <!-- Spec 052, criterion 1. -->
    <button type="button" class="link" data-test="open-calculator" @click="navigate('calculator')">{{ t('calc.fromAdviser') }}</button>
  </section>
</template>

<style scoped>
.sheet {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

h2 {
  margin-top: 8px;
  font-size: var(--t-l);
}

.dealers {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
}

.choice {
  min-height: var(--button);
  min-width: 0;
  padding: 0 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  border: 0;
  border-radius: var(--r-m);
  background: var(--tint);
  font-weight: 700;
  cursor: pointer;
}

.choice:hover {
  background: var(--line);
}

.choice[aria-pressed='true'] {
  background: var(--navy);
  color: var(--on-navy);
}

.names {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}

.names label {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.names input {
  width: 100%;
  min-height: var(--target);
  padding: 0 8px;
  border: 0;
  border-radius: var(--r-m);
  background: var(--tint);
  box-shadow: inset 0 0 0 1px var(--slot);
  color: var(--text);
  font: inherit;
  font-size: var(--t-m);
}

.radelci {
  margin: 0;
  padding: 0;
  list-style: none;
}

.radelci li {
  display: grid;
  grid-template-columns: 1fr var(--target) 32px var(--target);
  align-items: center;
  gap: 8px;
  padding: 4px 0;
  border-bottom: 1px solid var(--line);
}

.radelci .num {
  text-align: center;
  font-weight: 700;
}

.who {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.btn.round {
  min-height: var(--target);
  padding: 0;
}

.rules {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 12px;
  min-height: var(--target);
  padding: 12px 0 0;
  border: 0;
  background: none;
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

.rules:hover .value {
  text-decoration: underline;
}
</style>
