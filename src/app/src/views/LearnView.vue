<!-- SC-02 the hub "Učenje" (spec 026): "Vodena igra" and "Pregledi". The
     lessons and the rule cards come with spec 028. -->
<script setup lang="ts">
import PageBar from '../components/PageBar.vue'
import { t, type Key } from '../i18n'
import { navigate, type RouteName } from '../lib/router'

const entries: { id: string; title: Key; text: Key; to: RouteName }[] = [
  { id: 'coached', title: 'mode.coached', text: 'learn.coached.text', to: 'coached' },
  { id: 'reviews', title: 'learn.reviews.title', text: 'learn.reviews.text', to: 'reviews' },
]
</script>

<template>
  <div>
    <PageBar :title="t('learn.title')" />
    <main class="column page" data-test="page">
      <button v-for="e in entries" :key="e.id" type="button" class="entry" :data-test="`learn-${e.id}`" @click="navigate(e.to)">
        <span class="title">{{ t(e.title) }}</span>
        <span class="line">{{ t(e.text) }}</span>
      </button>
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  padding-top: 8px;
  padding-bottom: 32px;
}

.entry {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 16px 4px;
  border: 0;
  border-bottom: 1px solid var(--line);
  background: none;
  text-align: left;
  cursor: pointer;
}

.entry:last-child {
  border-bottom: 0;
}

.entry:hover {
  background: var(--tint);
}

.title {
  font-size: var(--t-l);
  font-weight: 700;
  line-height: 1.15;
}

.title::after {
  content: ' ›';
}

.line {
  font-size: var(--t-s);
  color: var(--text-soft);
}
</style>
