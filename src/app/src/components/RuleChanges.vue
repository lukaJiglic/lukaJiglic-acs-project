<!-- The toggles two rule sets differ in (spec 050, criteria 5 and 14). -->
<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../i18n'
import type { RuleValues } from '../lib/rules'
import { ruleChanges } from '../lib/rules-code'

const props = defineProps<{ from: RuleValues; to: RuleValues }>()
const changes = computed(() => ruleChanges(props.from, props.to))
</script>

<template>
  <ul class="changes">
    <li v-for="c in changes" :key="c.id" data-test="rule-change" :data-id="c.id">
      <span class="name">{{ c.name }}</span>
      <span>{{ t('code.change', { from: c.from, to: c.to }) }}</span>
    </li>
  </ul>
</template>

<style scoped>
.changes {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
  font-size: var(--t-s);
}

.changes li {
  display: flex;
  flex-direction: column;
}

.name {
  font-weight: 700;
}
</style>
