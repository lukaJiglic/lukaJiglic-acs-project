<!-- The carbon bar of a sub-page: back to Home and the page title. -->
<script setup lang="ts">
import { t } from '../i18n'
import { goBack } from '../lib/router'

defineProps<{ title: string }>()
</script>

<template>
  <header class="bar">
    <div class="bar-inner">
      <button class="back" type="button" :aria-label="t('nav.back')" @click="goBack">←</button>
      <h1>{{ title }}</h1>
    </div>
  </header>
</template>

<style scoped>
.bar {
  background: var(--carbon);
  color: var(--chalk);
  clip-path: polygon(0 0, 100% 0, 100% 100%, 0 calc(100% - 14px));
  padding-bottom: 14px;
}

.bar-inner {
  max-width: var(--column);
  margin: 0 auto;
  display: flex;
  align-items: center;
  gap: 8px;
  height: 56px;
  padding: 0 8px;
}

.bar h1 {
  color: var(--chalk);
  font-size: 22px;
}

.back {
  width: 44px;
  height: 44px;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: var(--chalk);
  font-family: var(--font-mono);
  font-size: 20px;
  cursor: pointer;
}

.back:active {
  background: var(--ink-20);
}
</style>
