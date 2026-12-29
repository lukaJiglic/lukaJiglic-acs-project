<!-- "Slovar" (spec 053, criterion 7): the tarok terms, a sentence each. -->
<script setup lang="ts">
import PageBar from '../components/PageBar.vue'
import { t, type Key } from '../i18n'
import { GLOSSARY } from '../lib/glossary'

const groupKey = (id: string) => `terms.${id}` as Key
const termKey = (id: string) => `term.${id}` as Key
const textKey = (id: string) => `term.${id}.text` as Key
</script>

<template>
  <div>
    <PageBar :title="t('terms.title')" />
    <main class="column page" data-test="page">
      <p class="intro">{{ t('terms.intro') }}</p>
      <section v-for="g in GLOSSARY" :key="g.id" :aria-labelledby="`terms-${g.id}`">
        <h2 :id="`terms-${g.id}`">{{ t(groupKey(g.id)) }}</h2>
        <dl>
          <div v-for="id in g.terms" :key="id" class="term" :data-test="`term-${id}`">
            <dt lang="sl">{{ t(termKey(id)) }}</dt>
            <dd>{{ t(textKey(id)) }}</dd>
          </div>
        </dl>
      </section>
    </main>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  gap: 24px;
  padding-top: 16px;
  padding-bottom: 32px;
}

.intro {
  color: var(--text-soft);
}

h2 {
  padding-bottom: 4px;
  font-size: var(--t-m);
}

dl {
  margin: 0;
}

.term {
  padding: 10px 0;
  border-bottom: 1px solid var(--line);
}

.term:last-child {
  border-bottom: 0;
}

dt {
  font-weight: 700;
}

dd {
  margin: 0;
  font-size: var(--t-s);
}
</style>
