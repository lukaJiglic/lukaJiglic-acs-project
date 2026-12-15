<!-- "Zakaj?" beside a decision of the review (spec 025, criterion 22). -->
<script setup lang="ts">
import { computed, inject } from 'vue'
import { GRADES_KEY } from '../../explain/grades'
import { t } from '../../i18n'
import GradeMark from './GradeMark.vue'

const props = defineProps<{
  /** The decision in the deal's record; null where no seat decided: no button. */
  decision: number | null
  /** What was decided, for a screen reader. */
  what: string
  /** Show what was decided: a row with more than one decision. */
  named?: boolean
  /** No grade here: the cards of a discard share one, at the row (spec 026, reading 5). */
  ungraded?: boolean
}>()
defineEmits<{ why: [decision: number] }>()

/** Spec 026, criterion 20: the user's decisions carry their grade. */
const grades = inject(GRADES_KEY, null)
const graded = computed(() => (props.ungraded || props.decision === null ? undefined : grades?.value.get(props.decision)))
</script>

<template>
  <GradeMark v-if="graded" :verdict="graded.verdict" />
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
