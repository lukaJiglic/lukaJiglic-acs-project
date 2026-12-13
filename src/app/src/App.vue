<!-- The shell: the routes of this slice. -->
<script setup lang="ts">
import { route } from './lib/router'
import HomeView from './views/HomeView.vue'
import PlayView from './views/PlayView.vue'
import RulesView from './views/RulesView.vue'
import SettingsView from './views/SettingsView.vue'
import { useGameStore } from './stores/game'
import { cleanValues, valuesOfText } from './lib/rules'
import { computed } from 'vue'

const game = useGameStore()
/**
 * The session's rules for the read-only SC-07: the live session's, or
 * after a reload the stored one's. A session of before spec 036 is the Default.
 */
const sessionRules = computed(() => {
  if (game.live) return cleanValues(game.live.info.rules?.values ?? {})
  return game.resumable ? valuesOfText(game.resumable.rules) : undefined
})
/** The D98 note is about the agent: only for a session of the level net. */
const sessionNet = computed(() => (game.live ? game.live.info.level === 'net' : game.level === 'net'))
</script>

<template>
  <HomeView v-if="route === 'home'" />
  <PlayView v-else-if="route === 'play'" />
  <RulesView v-else-if="route === 'rules'" />
  <!-- Without a session (an ended one, a direct link) the screen shows the next session's rules. -->
  <RulesView v-else-if="route === 'sessionRules'" :session="sessionRules" :agent="sessionNet" />
  <SettingsView v-else />
</template>
