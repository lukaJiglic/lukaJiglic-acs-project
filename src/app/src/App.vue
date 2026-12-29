<!-- The shell: the routes of this slice. -->
<script setup lang="ts">
import { lessonId, route } from './lib/router'
import AdviserView from './views/AdviserView.vue'
import BiddingView from './views/BiddingView.vue'
import CalculatorView from './views/CalculatorView.vue'
import DailyView from './views/DailyView.vue'
import GlossaryView from './views/GlossaryView.vue'
import HomeView from './views/HomeView.vue'
import LearnView from './views/LearnView.vue'
import LessonView from './views/LessonView.vue'
import LevelsView from './views/LevelsView.vue'
import PlayView from './views/PlayView.vue'
import ProgressView from './views/ProgressView.vue'
import PuzzlesView from './views/PuzzlesView.vue'
import ReviewsView from './views/ReviewsView.vue'
import RulesView from './views/RulesView.vue'
import SettingsView from './views/SettingsView.vue'
import SharedView from './views/SharedView.vue'
import WhatIfView from './views/WhatIfView.vue'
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
/** The D98 note is about the agent: for a session of the level net, and for a coached one (spec 026, reading 9). */
const sessionNet = computed(() =>
  game.live ? game.live.info.level === 'net' || !!game.live.info.coach : game.level === 'net' || game.resumable?.mode === 'coached',
)
</script>

<template>
  <HomeView v-if="route === 'home'" />
  <LearnView v-else-if="route === 'learn'" />
  <!-- Another lesson, or the same after a return, starts anew (spec 028, criterion 8). -->
  <LessonView v-else-if="route === 'lesson'" :id="lessonId" :key="lessonId" />
  <PlayView v-else-if="route === 'coached'" key="coached" coached />
  <ReviewsView v-else-if="route === 'reviews'" />
  <PlayView v-else-if="route === 'play'" key="play" />
  <!-- Single deals (spec 050). -->
  <SharedView v-else-if="route === 'shared'" />
  <DailyView v-else-if="route === 'daily'" />
  <WhatIfView v-else-if="route === 'whatIf'" />
  <!-- Learning from the own deals (spec 051). -->
  <PuzzlesView v-else-if="route === 'puzzles'" />
  <BiddingView v-else-if="route === 'bidding'" />
  <ProgressView v-else-if="route === 'progress'" />
  <AdviserView v-else-if="route === 'adviser'" />
  <!-- Spec 052. -->
  <CalculatorView v-else-if="route === 'calculator'" />
  <GlossaryView v-else-if="route === 'glossary'" />
  <LevelsView v-else-if="route === 'levels'" />
  <RulesView v-else-if="route === 'rules'" />
  <!-- Without a session (an ended one, a direct link) the screen shows the next session's rules. -->
  <RulesView v-else-if="route === 'sessionRules'" :session="sessionRules" :agent="sessionNet" />
  <SettingsView v-else />
</template>
