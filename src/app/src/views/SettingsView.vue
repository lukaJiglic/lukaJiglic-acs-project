<!-- SC-09 Settings (criteria 55, 56). No language row in this slice (D176 G). -->
<script setup lang="ts">
import { useOnline } from '@vueuse/core'
import { computed } from 'vue'
import PageBar from '../components/PageBar.vue'
import { t, type Key } from '../i18n'
import { useSettings } from '../lib/settings'
import { SPEED_ORDER } from '../lib/speed'
import { useGameStore } from '../stores/game'
import { APP_VERSION, REPO_URL } from '../version'

const { speed, confirmPlay } = useSettings()
const game = useGameStore()
const online = useOnline()
const speedKey = (s: string) => `speed.${s}` as Key
const repoLabel = REPO_URL.replace(/^https:\/\//, '')

const modelText = computed(() => {
  const m = game.model
  if (m.state === 'ready' && m.name) return t('model.name', { name: m.name })
  return t(m.state === 'failed' ? 'model.failed' : 'model.loading')
})

/** Criterion 32: the agent's last move time and the session's median and p95, in ms. */
const moveText = computed(() => {
  const times = game.moveTimes
  if (times.length === 0) return t('about.moveTimeNone')
  const sorted = [...times].sort((a, b) => a - b)
  const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.ceil(q * sorted.length) - 1)]
  return t('about.moveTimeValue', {
    last: Math.round(times[times.length - 1]),
    median: Math.round(at(0.5)),
    p95: Math.round(at(0.95)),
    n: times.length,
  })
})
</script>

<template>
  <div>
    <PageBar :title="t('settings.title')" />
    <main class="column page" data-test="page">
      <section class="group" data-test="settings">
        <h2>{{ t('settings.speed') }}</h2>
        <div class="segments">
          <button
            v-for="s in SPEED_ORDER"
            :key="s"
            type="button"
            class="segment"
            :data-test="`speed-${s}`"
            :aria-pressed="speed === s ? 'true' : 'false'"
            @click="speed = s"
          >
            {{ t(speedKey(s)) }}
          </button>
        </div>

        <label class="toggle" data-test="confirm">
          <input v-model="confirmPlay" type="checkbox" />
          <span class="toggle-text">
            <span>{{ t('settings.confirm') }}</span>
            <small>{{ t('settings.confirmHint') }}</small>
          </span>
        </label>
      </section>

      <section class="group" data-test="about">
        <h2>{{ t('about.title') }}</h2>
        <dl>
          <dt>{{ t('about.app') }}</dt>
          <dd>{{ APP_VERSION }}</dd>
          <dt>{{ t('about.engine') }}</dt>
          <dd>{{ game.engineVersion }}</dd>
          <dt>{{ t('about.model') }}</dt>
          <dd data-test="about-model">{{ modelText }}</dd>
          <dt>{{ t('about.moveTime') }}</dt>
          <dd data-test="about-move-time">{{ moveText }}</dd>
          <dt>{{ t('about.licences') }}</dt>
          <dd class="stack">
            <span>{{ t('about.licenceCode') }}</span>
            <span>{{ t('about.licenceCards') }}</span>
            <span>{{ t('about.licenceFonts') }}</span>
          </dd>
          <dt>{{ t('about.repo') }}</dt>
          <dd><a :href="REPO_URL" target="_blank" rel="noopener">{{ repoLabel }}</a></dd>
          <dt>{{ t('about.status') }}</dt>
          <dd>{{ online ? t('net.online') : t('net.offline') }}</dd>
        </dl>
      </section>
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding-top: 8px;
  padding-bottom: 32px;
}

.group {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
  border: 1px solid var(--ink-10);
  border-radius: var(--radius);
  background: var(--chalk);
}

h2 {
  font-size: 19px;
}

.segments {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  border: 1px solid var(--ink-20);
  border-radius: 8px;
  overflow: hidden;
}

.segment {
  min-height: 44px;
  border: 0;
  border-right: 1px solid var(--ink-20);
  background: transparent;
  font-family: var(--font-mono);
  font-size: 13px;
  cursor: pointer;
}

.segment:last-child {
  border-right: 0;
}

.segment[aria-pressed='true'] {
  background: var(--carbon);
  color: var(--chalk);
}

.toggle {
  display: flex;
  gap: 12px;
  align-items: flex-start;
  cursor: pointer;
}

.toggle input {
  width: 22px;
  height: 22px;
  margin: 2px 0 0;
  accent-color: var(--clay);
}

.toggle-text {
  display: flex;
  flex-direction: column;
}

.toggle-text small {
  color: var(--stone);
  font-size: 13px;
}

dl {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 8px 16px;
  margin: 0;
}

dt {
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--stone);
  padding-top: 2px;
}

dd {
  margin: 0;
  font-family: var(--font-mono);
  font-size: 13px;
  overflow-wrap: anywhere;
}

.stack {
  display: flex;
  flex-direction: column;
}

a {
  color: var(--fired-clay);
}
</style>
