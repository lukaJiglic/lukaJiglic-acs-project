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

// D2 order: Učenje, Igra, Svetovalec. Only Igra is built (D176 C).
const tiles: Tile[] = [
  { id: 'learn', swatch: 'sage', title: 'tile.learn.title', text: 'tile.learn.text', to: null },
  { id: 'play', swatch: 'clay', title: 'tile.play.title', text: 'tile.play.text', to: 'play' },
  { id: 'adviser', swatch: 'ochre', title: 'tile.adviser.title', text: 'tile.adviser.text', to: null },
]
const links: { id: string; label: Key; to: RouteName | null }[] = [
  { id: 'rules', label: 'link.rules', to: null },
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

const firstRun = computed(() => !settings.everStarted.value && !game.resumable)
const showInstall = computed(() => install.available.value && !settings.installHintDismissed.value)

function go(to: RouteName | null): void {
  if (to) navigate(to)
}

function resume(): void {
  game.resumeRequested = true
  navigate('play')
}

function dismissInstall(): void {
  settings.installHintDismissed.value = true
}

onMounted(() => enterStagger(tileEls.value))
</script>

<template>
  <div class="home">
    <header class="band" data-test="band">
      <div class="band-inner">
        <h1>{{ t('app.name') }}</h1>
        <span class="net" data-test="net" :class="{ off: !online }">
          {{ online ? t('net.online') : t('net.offline') }}
        </span>
      </div>
    </header>

    <main class="column body" data-test="page">
      <button v-if="game.resumable" class="resume" type="button" data-test="resume" @click="resume">
        <span class="resume-title">{{ t('home.resume') }}</span>
        <span class="resume-line">
          {{ t('home.resumeLine', { mode: t('mode.play'), deal: game.resumable.deal, score: signed(game.resumable.score) }) }}
        </span>
        <span class="resume-arrow" aria-hidden="true">→</span>
      </button>

      <p v-if="firstRun" class="intro" data-test="intro">{{ t('home.intro') }}</p>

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
          <button type="button" class="install-go" @click="install.install()">{{ t('install.action') }}</button>
          <button type="button" class="install-no" data-test="install-dismiss" @click="dismissInstall">
            {{ t('install.dismiss') }}
          </button>
        </div>
      </aside>

      <footer class="footer" data-test="footer">
        <span data-test="app-version">{{ t('footer.app', { version: APP_VERSION }) }}</span>
        <span v-if="game.engineVersion">{{ t('footer.engine', { version: game.engineVersion }) }}</span>
        <span data-test="footer-model">{{ modelText }}</span>
      </footer>
    </main>
  </div>
</template>

<style scoped>
.band {
  background: var(--carbon);
  color: var(--chalk);
  min-height: var(--band-height);
  clip-path: polygon(0 0, 100% 0, 100% 100%, 0 calc(100% - 40px));
  padding-bottom: 40px;
}

.band-inner {
  max-width: var(--column);
  margin: 0 auto;
  padding: 28px 16px 0;
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
}

.band h1 {
  color: var(--chalk);
  font-size: 34px;
  letter-spacing: 0.01em;
}

.net {
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--chalk-60);
  white-space: nowrap;
}

.net::before {
  content: '';
  display: inline-block;
  width: 7px;
  height: 7px;
  margin-right: 6px;
  border-radius: 50%;
  background: var(--sage);
  vertical-align: 1px;
}

.net.off::before {
  background: var(--clay);
}

.body {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding-top: 4px;
  padding-bottom: 28px;
}

.intro {
  margin: 0;
  color: var(--stone);
  font-style: italic;
}

.resume {
  display: grid;
  grid-template-columns: 1fr auto;
  text-align: left;
  gap: 2px 12px;
  padding: 14px 16px;
  border: 1px solid var(--ink-20);
  border-left: 4px solid var(--clay);
  border-radius: var(--radius);
  background: var(--chalk);
  box-shadow: var(--shadow-clay-small);
  cursor: pointer;
}

.resume-title {
  font-family: var(--font-display);
  font-weight: 700;
  font-size: 20px;
  color: var(--carbon);
}

.resume-line {
  font-family: var(--font-mono);
  font-size: 13px;
  color: var(--stone);
  grid-column: 1;
}

.resume-arrow {
  grid-row: 1 / span 2;
  grid-column: 2;
  align-self: center;
  font-family: var(--font-mono);
  color: var(--clay);
  font-size: 20px;
}

.tiles {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.tile {
  display: flex;
  align-items: center;
  gap: 14px;
  min-height: 92px;
  padding: 14px 16px;
  text-align: left;
  border: 1px solid var(--ink-10);
  border-radius: var(--radius);
  background: var(--chalk);
  box-shadow: var(--shadow-clay-small);
  cursor: pointer;
  /* Hover and press move the tile with the translate property, apart from
     the transform that GSAP sets on entrance, so the two never fight. */
  transition: translate 0.15s ease, box-shadow 0.15s ease;
}

.tile:not(.dim):hover {
  translate: 0 -2px;
  box-shadow: var(--shadow-clay);
}

.tile:not(.dim):active {
  translate: 0 1px;
}

.tile.dim {
  cursor: default;
  box-shadow: none;
  background: var(--parchment);
}

.tile.dim .swatch,
.tile.dim .tile-text {
  opacity: 0.55;
}

.swatch {
  flex: none;
  width: 48px;
  height: 64px;
  border-radius: 6px;
  border: 3px solid var(--chalk);
  outline: 1px solid var(--ink-20);
}

.swatch.sage {
  background: var(--sage);
}

.swatch.clay {
  background: var(--clay);
}

.swatch.ochre {
  background: var(--ochre);
}

.tile-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
  min-width: 0;
}

.tile-title {
  font-family: var(--font-display);
  font-weight: 700;
  font-size: 22px;
  color: var(--carbon);
}

.tile-line {
  font-size: 14px;
  color: var(--ink);
}

.soon {
  font-family: var(--font-mono);
  font-size: 11px;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--ink);
  border: 1px solid var(--ink-20);
  border-radius: 999px;
  padding: 2px 8px;
  white-space: nowrap;
}

.links {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 8px 14px;
  border: 1px solid var(--ink-20);
  border-radius: 999px;
  background: transparent;
  font-family: var(--font-mono);
  font-size: 13px;
  cursor: pointer;
}

.link.dim {
  color: var(--stone);
  cursor: default;
}

.link .soon {
  border: 0;
  padding: 0;
}

.install {
  padding: 14px 16px;
  border: 1px dashed var(--ink-20);
  border-radius: var(--radius);
  background: var(--parchment);
}

.install p {
  margin: 0 0 10px;
  font-size: 14px;
}

.install-actions {
  display: flex;
  gap: 8px;
}

.install-go,
.install-no {
  min-height: 44px;
  padding: 6px 14px;
  border-radius: 6px;
  font-family: var(--font-mono);
  font-size: 13px;
  cursor: pointer;
}

.install-go {
  border: 0;
  background: var(--carbon);
  color: var(--chalk);
}

.install-no {
  border: 1px solid var(--ink-20);
  background: transparent;
}

.footer {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 14px;
  margin-top: 8px;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--stone);
}
</style>
