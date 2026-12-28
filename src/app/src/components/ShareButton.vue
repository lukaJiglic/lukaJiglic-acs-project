<!-- Passes on an address (spec 050, criteria 4 and 13). Where it can be
     neither shared nor copied, it stands there to be copied by hand. -->
<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { language, t, type Key } from '../i18n'
import { shareAddress } from '../lib/share'

const props = defineProps<{ text: Key; subject: Key; url: string; name: string }>()

const status = ref('')
const byHand = ref(false)
const field = ref<HTMLInputElement | null>(null)

async function share() {
  status.value = ''
  byHand.value = false
  const done = await shareAddress(props.url, t(props.subject))
  if (done === 'copied') status.value = t('share.copied')
  if (done !== 'failed') return
  status.value = t('share.address')
  byHand.value = true
  await nextTick()
  field.value?.select()
}
// Another deal or other rules: what was said is about the old address.
// Another language: it was said in the old one.
watch(
  () => [props.url, language.value],
  () => {
    status.value = ''
    byHand.value = false
  },
)
</script>

<template>
  <div class="share">
    <button type="button" class="btn btn-secondary" :data-test="name" @click="share">{{ t(text) }}</button>
    <!-- Always in the page, so a screen reader announces each new text. -->
    <small class="status" data-test="share-status" role="status">{{ status }}</small>
    <input v-if="byHand" ref="field" class="address" data-test="share-address" readonly :value="url" :aria-label="t('share.address')" @focus="field?.select()" />
  </div>
</template>

<style scoped>
.share {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 12px;
}

.status {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.address {
  flex: 1 1 100%;
  min-width: 0;
  min-height: var(--target);
  padding: 0 12px;
  border: 0;
  border-radius: var(--r-s);
  background: var(--ground);
  box-shadow: inset 0 0 0 2px var(--line);
  color: var(--text);
  font: inherit;
  font-size: var(--t-s);
}
</style>
