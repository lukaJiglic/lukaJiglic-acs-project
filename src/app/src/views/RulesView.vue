<!-- SC-07 "Pravila igre" (spec 036, criteria 22 and 23). The rules for the
     next session; with `session` the live session's rules, read-only (the
     table menu). The look follows spec 035: tint panels, segments with
     the chosen value in navy. -->
<script setup lang="ts">
import { computed, onMounted } from 'vue'
import PageBar from '../components/PageBar.vue'
import RulesCode from '../components/RulesCode.vue'
import { RULE_CARDS, ruleCard } from '../game/rule-cards'
import { t } from '../i18n'
import { greyedText, groupTitle, optionText, presetLabel, rowLine, rowName } from '../i18n/rules'
import {
  GROUPS,
  playedValue,
  PRESET_NAMES,
  PRESET_WARNINGS,
  presetOf,
  ROWS,
  untrained,
  type RuleValues,
  type ToggleRow,
} from '../lib/rules'
import { place } from '../lib/router'
import { useGameStore } from '../stores/game'
import { useRulesStore } from '../stores/rules'

/**
 * `session`: the session's rules, read-only. `agent`: whether the agent
 * plays in that session; the D98 note is shown only then.
 */
const props = defineProps<{ session?: RuleValues; agent?: boolean }>()

const rules = useRulesStore()
const game = useGameStore()

const readOnly = computed(() => props.session !== undefined)
const values = computed<RuleValues>(() => props.session ?? rules.values)
const preset = computed(() => presetOf(values.value))

/**
 * Reading 15, read from the loaded model: no note before it loads or if it
 * failed, and none for a session the agent does not play.
 */
const notTrained = computed(() =>
  !game.model.rules || (readOnly.value && !props.agent) ? [] : untrained(values.value, game.model.rules),
)

const warning = computed(() => (preset.value === 'custom' ? null : PRESET_WARNINGS[preset.value]))
const hasWarning = computed(
  () => !!warning.value && (warning.value.unknown.length > 0 || warning.value.notInApp.length > 0),
)
/** A toggle's name for a warning; S7 is the S6/S7 row. */
const nameOf = (id: string) => rowName(ROWS[id === 'S7' ? 'S6' : id]).toLowerCase()
const names = (ids: string[]) => [...new Set(ids.map(nameOf))].join(', ')

const greyed = (row: ToggleRow) => (row.kind === 't0' ? greyedText(row.id, values.value) : null)
const disabled = (row: ToggleRow) => readOnly.value || row.kind !== 't0' || !!greyed(row)
const chosen = (row: ToggleRow): string =>
  row.kind === 't0' ? values.value[row.id as keyof RuleValues] : playedValue(row, values.value)

/** The rule cards under the rules shown here (spec 028, criterion 10). */
const cards = computed(() => RULE_CARDS.map((id) => ({ id, ...ruleCard(id, values.value) })))

// "Več" on a card and the hub's link name the place on this page.
onMounted(() => {
  const el = place.value === null ? null : document.getElementById(place.value)
  place.value = null
  el?.scrollIntoView?.({ block: 'start' })
  el?.focus({ preventScroll: true })
})

function pick(row: ToggleRow, letter: string) {
  if (!disabled(row)) rules.set(row.id, letter)
}
</script>

<template>
  <div>
    <PageBar :title="t('rules.title')" />
    <main class="column page" data-test="page">
      <p v-if="readOnly" class="notice" data-test="read-only">{{ t('rules.readOnly') }}</p>

      <section class="head">
        <div class="current">
          <span class="current-label">{{ t('rules.current') }}</span>
          <span class="current-value" data-test="rules-preset">{{ presetLabel(preset) }}</span>
        </div>
        <div v-if="!readOnly" class="presets" role="group" :aria-label="t('rules.presets')">
          <button
            v-for="name in PRESET_NAMES"
            :key="name"
            type="button"
            class="segment"
            :data-test="`preset-${name}`"
            :aria-pressed="preset === name ? 'true' : 'false'"
            @click="rules.setPreset(name)"
          >
            {{ presetLabel(name) }}
          </button>
        </div>
        <p v-if="!readOnly" class="hint">{{ t('rules.nextSession') }}</p>
        <div v-if="hasWarning && warning" class="warning" data-test="rules-warning">
          <p v-if="warning.unknown.length">{{ t('rules.warnUnknown', { names: names(warning.unknown) }) }}</p>
          <p v-if="warning.notInApp.length">{{ t('rules.warnNotInApp', { names: names(warning.notInApp) }) }}</p>
        </div>
      </section>

      <!-- Spec 050, criteria 13 and 14. -->
      <RulesCode class="group" :values="values" :read-only="readOnly" />

      <section v-for="group in GROUPS" :key="group.id" class="group" :data-test="`group-${group.id}`">
        <h2>{{ groupTitle(group) }}</h2>
        <div v-for="row in group.rows" :key="row.id" class="row" :class="{ later: row.kind !== 't0' }" :data-test="`row-${row.id}`">
          <div class="row-head">
            <span class="row-name">{{ rowName(row) }}</span>
            <span v-if="row.kind === 'later'" class="tag">{{ t('rules.later') }}</span>
          </div>
          <p class="row-line">{{ rowLine(row) }}</p>
          <p v-if="row.kind === 'later'" class="plays">
            {{ t('rules.plays', { value: optionText(row.id, chosen(row)) }) }}
          </p>
          <div v-else class="options" role="group" :aria-label="rowName(row)">
            <button
              v-for="opt in row.options"
              :key="opt.letter"
              type="button"
              class="option"
              :data-test="`opt-${row.id}-${opt.letter}`"
              :aria-pressed="chosen(row) === opt.letter ? 'true' : 'false'"
              :disabled="disabled(row)"
              @click="pick(row, opt.letter)"
            >
              {{ optionText(row.id, opt.letter) }}
            </button>
          </div>
          <p v-if="greyed(row)" class="reason" data-test="greyed">{{ greyed(row) }}</p>
          <p v-if="notTrained.includes(row.id as never) && !greyed(row)" class="untrained" data-test="untrained">{{ t('rules.untrained') }}</p>
        </div>
      </section>

      <!-- D101, spec 028: the rule cards. -->
      <section class="group" data-test="rule-cards">
        <h2 id="pravila-na-karticah" class="place" tabindex="-1">{{ t('ruleCards.title') }}</h2>
        <p class="hint">{{ t('ruleCards.line') }}</p>
        <article v-for="c in cards" :id="`pravilo-${c.id}`" :key="c.id" class="row place" tabindex="-1" :aria-labelledby="`naslov-${c.id}`">
          <h3 :id="`naslov-${c.id}`" class="row-name">{{ c.title }}</h3>
          <p v-for="s in c.sentences" :key="s" class="row-line">{{ s }}</p>
        </article>
      </section>
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding-top: 16px;
  padding-bottom: 32px;
}

.notice {
  margin: 0;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}

.head {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.current {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 12px;
}

.current-label {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.current-value {
  font-size: var(--t-l);
  font-weight: 700;
}

/* The presets: segments on a tint track; the chosen one navy and bold. */
.presets {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 4px;
  padding: 4px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.segment,
.option {
  min-height: var(--button);
  padding: 4px 8px;
  border: 0;
  border-radius: var(--r-s);
  background: transparent;
  color: var(--text);
  font-size: var(--t-s);
  cursor: pointer;
}

.segment:hover,
.option:hover:not(:disabled) {
  background: var(--line);
}

.segment[aria-pressed='true'],
.option[aria-pressed='true'] {
  background: var(--navy);
  color: var(--on-navy);
  font-weight: 700;
}

.option:disabled {
  cursor: default;
}

.option:disabled:not([aria-pressed='true']) {
  color: var(--text-soft);
}

.option[aria-pressed='true']:disabled {
  opacity: 0.7;
}

.hint {
  margin: 0;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.warning {
  padding: 12px 16px;
  border-radius: var(--r-m);
  box-shadow: inset 0 0 0 2px var(--line);
  background: var(--ground);
  font-size: var(--t-s);
}

.warning p {
  margin: 0;
}

.warning p + p {
  margin-top: 4px;
}

/* A group: a tint panel (template C3-B). */
.group {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

h2 {
  font-size: var(--t-l);
}

.row {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.row + .row {
  padding-top: 12px;
  border-top: 1px solid var(--line);
}

.row-head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 8px;
}

.row-name {
  font-weight: 700;
  font-size: var(--t-m);
}

.later .row-name {
  color: var(--text-soft);
}

.tag {
  flex: none;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.row-line,
.plays,
.reason,
.untrained {
  margin: 0;
  font-size: var(--t-s);
}

.plays,
.reason {
  color: var(--text-soft);
}

.untrained {
  color: var(--text);
  font-weight: 700;
}

.options {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding: 4px;
  border-radius: var(--r-m);
  background: var(--ground);
}

.option {
  flex: 1 1 auto;
}

/* Where "Več" and the hub's link lead: below the page bar, and marked. */
.place {
  scroll-margin-top: 72px;
}

.place:focus {
  outline: 3px solid var(--gold-dark);
  outline-offset: 4px;
  border-radius: var(--r-s);
}
</style>
