<!-- "Kaj če" (spec 050, criteria 10 and 11): a finished deal goes on from one
     of the user's decisions. It is opened from "Zakaj?" and kept nowhere. -->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import PageBar from '../components/PageBar.vue'
import TableView from '../components/table/TableView.vue'
import { t } from '../i18n'
import { goBack, navigate } from '../lib/router'
import { useGameStore } from '../stores/game'

const game = useGameStore()
const mine = computed(() => game.single?.kind === 'whatIf')
/** Each try is a table of its own: nothing lifted or open stays from the last. */
const tries = ref(0)

game.sit()
if (mine.value) game.driveIfSeated()
onBeforeUnmount(() => game.leaveTable())

async function again() {
  const single = game.single
  if (single?.kind !== 'whatIf') return
  if (await game.openSingle(single, single.again)) {
    tries.value++
    // The old table stopped the bots when it went.
    game.driveIfSeated()
  }
}

/** Back to the review it came from. A table there has its session again. */
async function back() {
  await game.closeSingle()
  goBack('reviews')
}
</script>

<template>
  <TableView v-if="mine" :key="tries" @again="again" @done="back" />
  <div v-else>
    <PageBar :title="t('mode.whatIf')" />
    <main class="column page" data-test="page">
      <p data-test="what-if-gone">{{ t('whatIf.gone') }}</p>
      <button type="button" class="btn btn-secondary" data-test="to-reviews" @click="navigate('reviews')">{{ t('whatIf.toReviews') }}</button>
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 16px;
  padding-top: 16px;
  padding-bottom: 32px;
}
</style>
