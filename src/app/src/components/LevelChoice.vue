<!-- The levels of the bots, with the steps of Agent (criterion 33; SC-08,
     spec 022; spec 032). -->
<script setup lang="ts">
import { computed, watch } from 'vue'
import { shownTemperature, stepLine, stepName, STEPS, type Step } from '../game/strength'
import { t } from '../i18n'
import { useLevelChoice } from '../lib/level-choice'
import { useGameStore } from '../stores/game'
import { useTableStore, type Level } from '../stores/table'

const game = useGameStore()
const table = useTableStore()
const { netReady, available, preselect, pick, pickStep, stepPressed } = useLevelChoice()

const levels: {
  id: Level
  title: 'level.random' | 'level.rules' | 'level.net'
  text: 'level.random.text' | 'level.rules.text' | 'level.net.text'
}[] = [
  { id: 'random', title: 'level.random', text: 'level.random.text' },
  { id: 'rules', title: 'level.rules', text: 'level.rules.text' },
  { id: 'net', title: 'level.net', text: 'level.net.text' },
]
const shown = (step: Step) => t('level.net.shown', { t: shownTemperature(step) })
const netState = computed(() => t(game.model.state === 'failed' ? 'model.failed' : 'model.loading'))
watch(netReady, preselect, { immediate: true })
</script>

<template>
  <div class="levels">
    <template v-for="level in levels" :key="level.id">
      <button
        type="button"
        class="level"
        :data-test="`level-${level.id}`"
        :aria-pressed="table.level === level.id ? 'true' : 'false'"
        :disabled="!available(level.id)"
        @click="pick(level.id)"
      >
        <span class="level-title">{{ t(level.title) }}</span>
        <span v-if="available(level.id)" class="level-text">{{ t(level.text) }}</span>
        <span v-else id="level-net-state" class="level-text" role="status" data-test="level-net-state">{{ netState }}</span>
      </button>
      <!-- Spec 032, criterion 29: the steps of Agent, each with its measured line.
           They stand there before the model has come, so that nothing moves under
           a finger when it does. -->
      <div
        v-if="level.id === 'net'"
        class="steps"
        role="group"
        :aria-label="t('level.net.steps')"
        :aria-describedby="netReady ? undefined : 'level-net-state'"
        data-test="net-steps"
      >
        <button
          v-for="step in STEPS"
          :key="step.temperature_hundredths"
          type="button"
          class="step"
          :data-test="`step-${step.temperature_hundredths}`"
          :aria-pressed="stepPressed(step) ? 'true' : 'false'"
          :disabled="!netReady"
          @click="pickStep(step)"
        >
          <span class="step-head">
            <span class="step-name" data-test="step-name">{{ stepName(step) }}</span>
            <span class="step-shown" data-test="step-shown">{{ shown(step) }}</span>
          </span>
          <span class="level-line" data-test="step-line">{{ stepLine(step) }}</span>
        </button>
      </div>
    </template>
  </div>
</template>

<style scoped>
.levels {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

/* A choice: a tint panel; the chosen one is white with a navy ring
   (aria-pressed and the ring, not colour alone). */
.level,
.step {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-height: var(--target);
  text-align: left;
  border: 0;
  border-radius: var(--r-m);
  background: var(--tint);
  color: var(--text);
  cursor: pointer;
}

.level {
  padding: 12px 16px;
}

.step {
  padding: 8px 16px;
}

.level:hover:not(:disabled),
.step:hover:not(:disabled) {
  background: var(--line);
}

.level:active:not(:disabled),
.step:active:not(:disabled) {
  background: var(--line);
  opacity: 1;
  transform: translateY(1px);
}

.level[aria-pressed='true'],
.step[aria-pressed='true'] {
  background: var(--ground);
  box-shadow: inset 0 0 0 2px var(--navy);
}

.level:disabled,
.step:disabled {
  cursor: default;
  color: var(--text-soft);
}

.level-title {
  font-weight: 700;
  font-size: var(--t-l);
  line-height: 1.2;
}

.level-text {
  font-size: var(--t-s);
}

.level-line {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.steps {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-left: 16px;
  padding-left: 12px;
  border-left: 2px solid var(--line);
}

.step-head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 12px;
}

.step-name {
  font-weight: 700;
  font-size: var(--t-m);
}

.step-shown {
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}
</style>
