<!-- "Svetovalec" (spec 029): the setup, or the open evening. -->
<script setup lang="ts">
import { onBeforeUnmount, watch } from 'vue'
import PageBar from '../components/PageBar.vue'
import EntryTable from '../components/adviser/EntryTable.vue'
import SetupSheet from '../components/adviser/SetupSheet.vue'
import { t } from '../i18n'
import { useAdviserStore } from '../stores/adviser'
import { useGameStore } from '../stores/game'

const adviser = useAdviserStore()
const game = useGameStore()

void adviser.open().catch((err: unknown) => console.error(err))

// The names the learner gave the seats, while this page is open.
watch(
  () => [adviser.live !== null, adviser.names],
  () => adviser.useNames(true),
  { immediate: true, deep: true, flush: 'sync' },
)
// The model may load later than the evening opens.
watch(
  () => game.model.state,
  () => adviser.warm(),
)
onBeforeUnmount(() => adviser.useNames(false))
</script>

<template>
  <EntryTable v-if="adviser.live" />
  <div v-else>
    <PageBar :title="t('tile.adviser.title')" />
    <main class="column page" data-test="page">
      <p v-if="adviser.notice" class="notice" data-test="notice">{{ t(adviser.notice) }}</p>
      <SetupSheet v-if="adviser.initialised" />
    </main>
  </div>
</template>

<style scoped>
.page {
  padding-top: 16px;
  padding-bottom: 32px;
}

.notice {
  margin: 0 0 12px;
  padding: 12px 16px;
  border-radius: var(--r-m);
  background: var(--tint);
  font-size: var(--t-s);
}
</style>
