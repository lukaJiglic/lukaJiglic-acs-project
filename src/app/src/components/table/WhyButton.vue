<!-- "Zakaj?" beside a decision of the review (spec 025, criterion 22). -->
<script setup lang="ts">
import { t } from '../../i18n'

defineProps<{
  /** The decision in the deal's record; null where no seat decided: no button. */
  decision: number | null
  /** What was decided, for a screen reader. */
  what: string
  /** Show what was decided: a row with more than one decision. */
  named?: boolean
}>()
defineEmits<{ why: [decision: number] }>()
</script>

<template>
  <button
    v-if="decision !== null"
    type="button"
    class="why"
    data-test="why"
    :data-decision="decision"
    :aria-label="t('explain.whyOf', { what })"
    @click="$emit('why', decision)"
  >
    {{ named ? t('explain.whyOf', { what }) : t('explain.why') }}
  </button>
</template>

<style scoped>
.why {
  min-width: var(--target);
  min-height: var(--target);
  padding: 0 4px;
  border: 0;
  border-radius: var(--r-s);
  background: none;
  color: var(--text);
  font-size: var(--t-s);
  text-decoration: underline;
  text-underline-offset: 3px;
  cursor: pointer;
}

.why:hover {
  background: var(--tint);
}
</style>
