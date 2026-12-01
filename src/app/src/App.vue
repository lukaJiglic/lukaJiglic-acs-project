<!-- The shell: the noise overlay and the three routes of this slice. -->
<script setup lang="ts">
import NoiseOverlay from './components/NoiseOverlay.vue'
import { route } from './lib/router'
import HomeView from './views/HomeView.vue'
import PlayView from './views/PlayView.vue'
import SettingsView from './views/SettingsView.vue'
</script>

<template>
  <NoiseOverlay />
  <HomeView v-if="route === 'home'" />
  <PlayView v-else-if="route === 'play'" />
  <SettingsView v-else />
</template>
