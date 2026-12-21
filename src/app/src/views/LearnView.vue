<!-- SC-02 the hub "Učenje" (spec 026): "Vodena igra", "Pregledi", the rule
     cards and the lessons with their done marks (spec 028). -->
<script setup lang="ts">
import { computed } from 'vue'
import PageBar from '../components/PageBar.vue'
import { t, type Key } from '../i18n'
import { LESSONS, lessonText, useDoneLessons } from '../lib/lessons'
import { navigate, type RouteName } from '../lib/router'

const entries: { id: string; title: Key; text: Key; to: RouteName; at?: string }[] = [
  { id: 'coached', title: 'mode.coached', text: 'learn.coached.text', to: 'coached' },
  { id: 'reviews', title: 'learn.reviews.title', text: 'learn.reviews.text', to: 'reviews' },
  { id: 'rule-cards', title: 'ruleCards.title', text: 'learn.ruleCards.text', to: 'rules', at: 'pravila-na-karticah' },
]
const { isDone } = useDoneLessons()
const lessons = computed(() => LESSONS.map(({ id }) => ({ id, title: lessonText(id, 'naslov'), line: lessonText(id, 'opis'), done: isDone(id) })))
</script>

<template>
  <div>
    <PageBar :title="t('learn.title')" />
    <main class="column page" data-test="page">
      <button v-for="e in entries" :key="e.id" type="button" class="entry" :data-test="`learn-${e.id}`" @click="navigate(e.to, e.at)">
        <span class="title">{{ t(e.title) }}</span>
        <span class="line">{{ t(e.text) }}</span>
      </button>
      <section class="lessons" data-test="lessons" aria-labelledby="lessons-title">
        <h2 id="lessons-title">{{ t('learn.lessons') }}</h2>
        <button v-for="l in lessons" :key="l.id" type="button" class="entry" :data-test="`lesson-${l.id}`" @click="navigate('lesson', l.id)">
          <span class="title">{{ l.title }}</span>
          <span class="line">{{ l.line }}</span>
          <span v-if="l.done" class="done" data-test="lesson-done">{{ t('learn.lessons.done') }}</span>
        </button>
      </section>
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

.lessons {
  display: flex;
  flex-direction: column;
  padding-top: 24px;
}

.lessons h2 {
  padding: 0 4px 4px;
  font-size: var(--t-m);
}

.done {
  font-size: var(--t-s);
  font-weight: 700;
}
</style>
