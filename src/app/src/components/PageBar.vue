<!-- The navy bar of a sub-page: back to Home and the page title. -->
<script setup lang="ts">
import { t } from '../i18n'
import { goBack } from '../lib/router'

defineProps<{ title: string }>()
</script>

<template>
  <header class="bar on-navy">
    <div class="bar-inner">
      <button class="back" type="button" :aria-label="t('nav.back')" @click="goBack()">←</button>
      <h1>{{ title }}</h1>
    </div>
  </header>
</template>

<style scoped>
/* A plain navy bar (template C3-B, the Play bar). */
.bar {
  background: var(--navy);
  color: var(--on-navy);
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
  font-size: var(--t-l);
}

.back {
  display: grid;
  place-items: center;
  width: var(--target);
  height: var(--target);
  border: 0;
  border-radius: var(--r-m);
  background: transparent;
  color: var(--on-navy);
  font-size: var(--t-l);
  font-weight: 700;
  cursor: pointer;
}

.back:hover {
  background: var(--navy-up);
}

.back:active {
  background: var(--navy-down);
}
</style>
