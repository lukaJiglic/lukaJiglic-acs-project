<!-- SC-01 Home (criteria 22, 28 to 31). -->
<script setup lang="ts">
import { useOnline } from '@vueuse/core'
import { computed, onMounted, ref } from 'vue'
import { signed, t, type Key } from '../i18n'
import { useInstallPrompt } from '../lib/install'
import { enterStagger } from '../lib/motion'
import { navigate, type RouteName } from '../lib/router'
import { useSettings } from '../lib/settings'
import { useGameStore } from '../stores/game'
import { APP_VERSION } from '../version'

interface Tile {
  id: 'learn' | 'play' | 'adviser'
  swatch: string
  title: Key
  text: Key
  to: RouteName | null
}

// D2 order: Učenje, Igra, Svetovalec. Svetovalec is not built yet (D176 C).
const tiles: Tile[] = [
  { id: 'learn', swatch: 'sage', title: 'tile.learn.title', text: 'tile.learn.text', to: 'learn' },
  { id: 'play', swatch: 'clay', title: 'tile.play.title', text: 'tile.play.text', to: 'play' },
  { id: 'adviser', swatch: 'ochre', title: 'tile.adviser.title', text: 'tile.adviser.text', to: null },
]
const links: { id: string; label: Key; to: RouteName | null }[] = [
  { id: 'rules', label: 'link.rules', to: 'rules' },
  { id: 'levels', label: 'link.levels', to: null },
  { id: 'settings', label: 'link.settings', to: 'settings' },
]

const game = useGameStore()

// Criterion 21 (spec 022): the footer names the model once it is loaded.
const modelText = computed(() => {
  const m = game.model
  if (m.state === 'ready' && m.name) return t('model.name', { name: m.name })
  return t(m.state === 'failed' ? 'model.failed' : 'model.loading')
})
const settings = useSettings()
const online = useOnline()
const install = useInstallPrompt()
const tileEls = ref<HTMLElement[]>([])

const resumeMode = computed(() => t(game.resumable?.mode === 'coached' ? 'mode.coached' : 'mode.play'))
const firstRun = computed(() => !settings.everStarted.value && !game.resumable)
const showInstall = computed(() => install.available.value && !settings.installHintDismissed.value)

function go(to: RouteName | null): void {
  if (to) navigate(to)
}

function resume(): void {
  game.resumeRequested = true
  navigate(game.resumable?.mode === 'coached' ? 'coached' : 'play')
}

function dismissInstall(): void {
  settings.installHintDismissed.value = true
}

onMounted(() => enterStagger(tileEls.value))
</script>

<template>
  <div class="home">
    <header class="head on-navy" :class="{ lifted: game.resumable }" data-test="band">
      <div class="head-inner">
        <div class="head-top">
          <h1>{{ t('app.name') }}</h1>
          <span class="net" data-test="net" :class="{ off: !online }">
            {{ online ? t('net.online') : t('net.offline') }}
          </span>
        </div>
        <p v-if="firstRun" class="intro" data-test="intro">{{ t('home.intro') }}</p>
      </div>
    </header>

    <main class="column body" data-test="page">
      <button v-if="game.resumable" class="resume" type="button" data-test="resume" @click="resume">
        <span class="resume-title">{{ t('home.resume') }}</span>
        <span class="resume-line num">
          {{ t('home.resumeLine', { mode: resumeMode, deal: game.resumable.deal, score: signed(game.resumable.score) }) }}
        </span>
        <span class="resume-arrow" aria-hidden="true">→</span>
      </button>

      <nav class="tiles">
        <button
          v-for="tile in tiles"
          :key="tile.id"
          ref="tileEls"
          type="button"
          class="tile"
          :class="{ dim: !tile.to }"
          :data-test="`tile-${tile.id}`"
          :aria-disabled="tile.to ? undefined : 'true'"
          @click="go(tile.to)"
        >
          <span class="swatch" :class="tile.swatch"></span>
          <span class="tile-text">
            <span class="tile-title">{{ t(tile.title) }}</span>
            <span class="tile-line">{{ t(tile.text) }}</span>
          </span>
          <span v-if="!tile.to" class="soon">{{ t('common.soon') }}</span>
        </button>
      </nav>

      <nav class="links">
        <button
          v-for="link in links"
          :key="link.id"
          type="button"
          class="link"
          :class="{ dim: !link.to }"
          :data-test="`link-${link.id}`"
          :aria-disabled="link.to ? undefined : 'true'"
          @click="go(link.to)"
        >
          {{ t(link.label) }}
          <span v-if="!link.to" class="soon">{{ t('common.soon') }}</span>
        </button>
      </nav>

      <aside v-if="showInstall" class="install" data-test="install">
        <p>{{ t('install.text') }}</p>
        <div class="install-actions">
          <button type="button" class="btn btn-secondary install-go" @click="install.install()">
            {{ t('install.action') }}
          </button>
          <button type="button" class="link install-no" data-test="install-dismiss" @click="dismissInstall">
            {{ t('install.dismiss') }}
          </button>
        </div>
      </aside>

      <footer class="footer num" data-test="footer">
        <span data-test="app-version">{{ t('footer.app', { version: APP_VERSION }) }}</span>
        <span v-if="game.engineVersion">{{ t('footer.engine', { version: game.engineVersion }) }}</span>
        <span data-test="footer-model">{{ modelText }}</span>
      </footer>
    </main>
  </div>
</template>

<style scoped>
/* The navy header (template C3-B, Home). With a session to resume, it
   leaves room at the bottom for the floating panel. */
.head {
  background: var(--navy);
  color: var(--on-navy);
}

.head-inner {
  max-width: var(--column);
  margin: 0 auto;
  padding: 36px 16px 28px;
}

.head.lifted .head-inner {
  padding-bottom: 64px;
}

.head-top {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
}

.head h1 {
  font-size: var(--t-xxl);
}

.intro {
  margin-top: 12px;
  max-width: 30ch;
  color: var(--on-navy-soft);
}

.net {
  font-size: var(--t-s);
  color: var(--on-navy-soft);
  white-space: nowrap;
}

/* The dot repeats the word: filled online, hollow offline. */
.net::before {
  content: '';
  display: inline-block;
  width: 8px;
  height: 8px;
  margin-right: 6px;
  border-radius: 50%;
  background: var(--on-navy-soft);
  box-shadow: inset 0 0 0 2px var(--on-navy-soft);
  vertical-align: 1px;
}

.net.off::before {
  background: transparent;
}

.body {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding-top: 16px;
  padding-bottom: 32px;
}

/* The session panel floats over the bottom of the header: white, a
   shadow, no border. */
.resume {
  position: relative;
  margin-top: -56px;
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 4px 16px;
  padding: 16px;
  text-align: left;
  border: 0;
  border-radius: var(--r-m);
  background: var(--ground);
  color: var(--text);
  box-shadow: var(--shadow-float);
  cursor: pointer;
}

.resume:active {
  transform: translateY(1px);
}

.resume-title {
  font-size: var(--t-l);
  font-weight: 700;
}

.resume-line {
  grid-column: 1;
  font-size: var(--t-s);
  color: var(--text-soft);
}

.resume-arrow {
  grid-row: 1 / span 2;
  grid-column: 2;
  align-self: center;
  display: grid;
  place-items: center;
  width: var(--button);
  height: var(--button);
  border-radius: var(--r-m);
  background: var(--navy);
  color: var(--on-navy);
  font-size: var(--t-l);
  font-weight: 700;
}

.resume:hover .resume-arrow {
  background: var(--navy-up);
}

.resume:active .resume-arrow {
  background: var(--navy-down);
}

/* The modes: a list with dividers. */
.tiles {
  display: flex;
  flex-direction: column;
}

.tile {
  display: grid;
  grid-template-columns: 44px 1fr auto;
  gap: 16px;
  align-items: center;
  width: 100%;
  min-height: 64px;
  padding: 8px 4px;
  text-align: left;
  border: 0;
  border-bottom: 1px solid var(--line);
  border-radius: 0;
  background: none;
  color: var(--text);
  cursor: pointer;
  transition: background-color 0.15s ease;
}

.tile:last-child {
  border-bottom: 0;
}

.tile:not(.dim):hover {
  background: var(--tint);
}

.tile:not(.dim):active {
  background: var(--line);
}

.tile.dim {
  cursor: default;
}

/* The mark: navy for the mode that is built, tint for the ones to come. */
.swatch {
  width: 44px;
  height: 44px;
  border-radius: var(--r-s);
  background: var(--tint);
}

.tile:not(.dim) .swatch {
  background: var(--navy);
}

.tile-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.tile-title {
  font-size: var(--t-l);
  font-weight: 700;
  line-height: 1.15;
}

.tile-line {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.soon {
  font-size: var(--t-s);
  color: var(--text-soft);
  white-space: nowrap;
}

/* The install hint: a group on tint. */
.install {
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
}

.install p {
  margin: 0 0 12px;
  font-size: var(--t-s);
}

.install-actions {
  display: flex;
  align-items: center;
  gap: 16px;
}

.install-no {
  font-size: var(--t-m);
}

/* The footer links and the versions. */
.links {
  display: flex;
  flex-wrap: wrap;
  gap: 0 16px;
}

.links .link {
  gap: 6px;
  color: var(--text);
}

.links .link.dim {
  color: var(--text-soft);
  text-decoration: none;
  cursor: default;
}

.footer {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 16px;
  font-size: var(--t-s);
  color: var(--text-soft);
}
</style>
