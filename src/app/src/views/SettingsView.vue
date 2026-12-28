<!-- SC-09 Settings (criteria 55, 56), with the language of spec 053.
     "Izvozi zapise iger": spec 033, criterion 10 (D258). -->
<script setup lang="ts">
import { useOnline } from '@vueuse/core'
import { computed, nextTick, ref, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import StrictnessChoice from '../components/StrictnessChoice.vue'
import { LANGUAGES, t, tn, type Key, type Language } from '../i18n'
import { eraseAll } from '../lib/erase'
import { downloadRecords, newSessions, readRecords, recordsFile } from '../lib/records'
import { useSettings } from '../lib/settings'
import { SPEED_ORDER } from '../lib/speed'
import { keepSessions, keptRecords, useGameStore } from '../stores/game'
import { useGradesStore } from '../stores/grades'
import { APP_VERSION, REPO_URL } from '../version'

const { speed, confirmPlay, ruleCards, language } = useSettings()
const game = useGameStore()
const online = useOnline()
const languageKey = (l: Language) => `language.${l}` as Key
const speedKey = (s: string) => `speed.${s}` as Key
const repoLabel = REPO_URL.replace(/^https:\/\//, '')

const modelText = computed(() => {
  const m = game.model
  if (m.state === 'ready' && m.name) return t('model.name', { name: m.name })
  return t(m.state === 'failed' ? 'model.failed' : 'model.loading')
})

/** Spec 033, criterion 10: the kept sessions in one JSON file. */
const exportStatus = ref('')
const exporting = ref(false)
async function exportRecords() {
  if (exporting.value) return
  exporting.value = true
  exportStatus.value = ''
  try {
    const { kept, current } = await keptRecords()
    const at = new Date()
    const file = recordsFile(kept, current, { appVersion: APP_VERSION, engineVersion: game.engineVersion, at })
    downloadRecords(file, at)
    exportStatus.value = t('settings.exportDone', { n: file.sessions.length })
  } catch {
    exportStatus.value = t('settings.exportFailed')
  } finally {
    exporting.value = false
  }
}

/** Spec 050, criterion 15: the sessions of such a file that are not here yet. */
const importStatus = ref('')
const importing = ref(false)
async function importRecords(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file || importing.value) return
  importing.value = true
  importStatus.value = ''
  try {
    const read = readRecords(await file.text())
    if (!read) {
      importStatus.value = t('settings.importFailed')
      return
    }
    const { kept, current } = await keptRecords()
    const fresh = newSessions(read, [...kept, ...(current ? [current] : [])].map((s) => s.id))
    await keepSessions(fresh)
    importStatus.value = t('settings.importDone', { n: fresh.length, all: read.length })
  } catch {
    importStatus.value = t('settings.importNotKept')
  } finally {
    importing.value = false
    // The same file may be chosen again.
    input.value = ''
  }
}

// What was said is in the old language.
watch(language, () => {
  exportStatus.value = ''
  importStatus.value = ''
})

/** Spec 050, criterion 16: asked first, then everything goes. */
const asking = ref(false)
const eraseFailed = ref(false)
const dialog = ref<HTMLElement | null>(null)
const eraseButton = ref<HTMLButtonElement | null>(null)
async function askErase() {
  asking.value = true
  await nextTick()
  dialog.value?.querySelector<HTMLButtonElement>('[data-test=erase-no]')?.focus()
}
async function keepAll() {
  asking.value = false
  await nextTick()
  eraseButton.value?.focus()
}
async function erase() {
  eraseFailed.value = false
  try {
    await game.forget()
    // Nothing may be written after the end.
    await useGradesStore().halt()
    await eraseAll(game.storage !== 'off')
    // The stores of this page still hold the old values: the app starts anew.
    window.location.reload()
  } catch (err) {
    console.error(err)
    eraseFailed.value = true
  } finally {
    asking.value = false
  }
}

/** Criterion 32: the agent's last move time and the session's median and p95, in ms. */
const moveText = computed(() => {
  const times = game.moveTimes
  if (times.length === 0) return t('about.moveTimeNone')
  const sorted = [...times].sort((a, b) => a - b)
  const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.ceil(q * sorted.length) - 1)]
  return tn('about.moveTimeValue', times.length, {
    last: Math.round(times[times.length - 1]),
    median: Math.round(at(0.5)),
    p95: Math.round(at(0.95)),
  })
})
</script>

<template>
  <div>
    <PageBar :title="t('settings.title')" />
    <main class="column page" data-test="page">
      <section class="group" data-test="settings">
        <h2>{{ t('settings.language') }}</h2>
        <!-- Each language by its own name, for who cannot read the other. -->
        <div class="segments two">
          <button
            v-for="l in LANGUAGES"
            :key="l"
            type="button"
            class="segment"
            :lang="l"
            :data-test="`language-${l}`"
            :aria-pressed="language === l ? 'true' : 'false'"
            @click="language = l"
          >
            {{ t(languageKey(l)) }}
          </button>
        </div>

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
          <span class="box" aria-hidden="true"></span>
          <span class="toggle-text">
            <span>{{ t('settings.confirm') }}</span>
            <small>{{ t('settings.confirmHint') }}</small>
          </span>
        </label>

        <!-- Spec 028, reading 6. -->
        <label class="toggle" data-test="rule-cards-switch">
          <input v-model="ruleCards" type="checkbox" />
          <span class="box" aria-hidden="true"></span>
          <span class="toggle-text">
            <span>{{ t('settings.ruleCards') }}</span>
            <small>{{ t('settings.ruleCardsHint') }}</small>
          </span>
        </label>
      </section>

      <!-- Spec 026: how strict the coach of "Vodena igra" is. -->
      <section class="group" data-test="coach-settings">
        <h2>{{ t('coach.strictness') }}</h2>
        <StrictnessChoice />
        <small class="hint">{{ t('coach.strictness.next') }}</small>
      </section>

      <section class="group" data-test="records">
        <h2>{{ t('settings.records') }}</h2>
        <button
          type="button"
          class="btn btn-secondary"
          data-test="export-records"
          :disabled="exporting"
          @click="exportRecords"
        >
          {{ t('settings.export') }}
        </button>
        <small class="hint">{{ t('settings.exportHint') }}</small>
        <!-- Always in the page, so a screen reader announces each new text. -->
        <small class="hint" data-test="export-status" role="status">{{ exportStatus }}</small>

        <label class="btn btn-secondary file" :class="{ off: importing }">
          {{ t('settings.import') }}
          <input type="file" accept=".json,application/json" data-test="import-file" :disabled="importing" @change="importRecords" />
        </label>
        <small class="hint">{{ t('settings.importHint') }}</small>
        <small class="hint" data-test="import-status" role="status">{{ importStatus }}</small>

        <button ref="eraseButton" type="button" class="btn btn-secondary" data-test="erase" @click="askErase">{{ t('settings.erase') }}</button>
        <small class="hint">{{ t('settings.eraseHint') }}</small>
        <small class="hint" data-test="erase-status" role="status">{{ eraseFailed ? t('settings.eraseFailed') : '' }}</small>
      </section>

      <section class="group" data-test="about">
        <h2>{{ t('about.title') }}</h2>
        <dl class="num">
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
          <dd><a class="link repo" :href="REPO_URL" target="_blank" rel="noopener">{{ repoLabel }}</a></dd>
          <dt>{{ t('about.status') }}</dt>
          <dd>{{ online ? t('net.online') : t('net.offline') }}</dd>
        </dl>
      </section>
    </main>

    <div v-if="asking" ref="dialog" class="dialog" role="dialog" aria-modal="true" aria-labelledby="erase-text" data-test="erase-confirm" @keydown.esc="keepAll">
      <p id="erase-text">{{ t('settings.eraseConfirm') }}</p>
      <div class="dialog-actions">
        <button type="button" class="btn btn-secondary" data-test="erase-no" @click="keepAll">{{ t('settings.eraseNo') }}</button>
        <button type="button" class="btn btn-secondary" data-test="erase-yes" @click="erase">{{ t('settings.eraseYes') }}</button>
      </div>
    </div>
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

/* A group on white: tint, no border (template C3-B, panels). */
.group {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

h2 {
  font-size: var(--t-l);
}

/* The speed choice: three segments on a white track. The chosen one is
   navy and bold, and aria-pressed says so. */
.segments {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 4px;
  padding: 4px;
  border-radius: var(--r-m);
  background: var(--ground);
}

.segment {
  min-height: var(--button);
  border: 0;
  border-radius: var(--r-s);
  background: transparent;
  color: var(--text);
  font-size: var(--t-m);
  cursor: pointer;
}

.segment:hover {
  background: var(--tint);
}

.segment:active {
  background: var(--line);
}

.segment[aria-pressed='true'] {
  background: var(--navy);
  color: var(--on-navy);
  font-weight: 700;
}

/* The file input lies invisible over its button, so the keyboard and a
   screen reader have the real control. */
.file {
  position: relative;
}

.file input {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  opacity: 0;
  cursor: pointer;
}

.file:focus-within {
  outline: 3px solid var(--gold-dark);
  outline-offset: 2px;
}

.file.off {
  color: var(--text-soft);
}

.dialog {
  position: fixed;
  left: 16px;
  right: 16px;
  top: 30%;
  z-index: 40;
  max-width: 400px;
  margin: 0 auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
}

.dialog-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.dialog-actions .btn {
  flex: 1;
}

/* The export's hint and status, small and soft. */
.hint {
  color: var(--text-soft);
  font-size: var(--t-s);
}

/* The confirm switch: the real checkbox covers the whole row (a 48 px
   target), invisible; the box beside the text draws its state. */
.toggle {
  position: relative;
  display: flex;
  gap: 12px;
  align-items: center;
  min-height: var(--button);
  cursor: pointer;
}

.toggle input {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  margin: 0;
  opacity: 0;
  cursor: pointer;
}

.box {
  flex: none;
  position: relative;
  width: 24px;
  height: 24px;
  border-radius: var(--r-s);
  background: var(--ground);
  box-shadow: inset 0 0 0 2px var(--navy);
}

.toggle input:checked + .box {
  background: var(--navy);
}

/* The tick: only when checked, so the state is not colour alone. */
.toggle input:checked + .box::after {
  content: '';
  position: absolute;
  left: 8px;
  top: 3px;
  width: 6px;
  height: 12px;
  border: solid var(--on-navy);
  border-width: 0 3px 3px 0;
  transform: rotate(45deg);
}

.toggle input:focus-visible + .box {
  outline: 3px solid var(--gold-dark);
  outline-offset: 2px;
}

.toggle-text {
  display: flex;
  flex-direction: column;
}

.toggle-text small {
  color: var(--text-soft);
  font-size: var(--t-s);
}

dl {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 8px 16px;
  margin: 0;
  font-size: var(--t-s);
}

dt {
  color: var(--text-soft);
}

dd {
  margin: 0;
  overflow-wrap: anywhere;
}

.stack {
  display: flex;
  flex-direction: column;
}

/* The repository link reaches 44 px; its row grows to fit. */
.repo {
  padding: 0;
  overflow-wrap: anywhere;
}

dt:has(+ dd > .repo) {
  align-self: center;
}
</style>
