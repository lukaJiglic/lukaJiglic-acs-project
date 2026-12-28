<!-- The code of a rule set (spec 050, criteria 13 and 14): the one in force
     to pass on, and another one to look at and take over. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { t } from '../i18n'
import { addressOf, dropQuery, query } from '../lib/router'
import type { RuleValues } from '../lib/rules'
import { readRulesCode, ruleChanges, rulesCode } from '../lib/rules-code'
import { useRulesStore } from '../stores/rules'
import RuleChanges from './RuleChanges.vue'
import ShareButton from './ShareButton.vue'

/** `readOnly`: the rules of the session; only its code is shown. */
const props = defineProps<{ values: RuleValues; readOnly?: boolean }>()
const rules = useRulesStore()

const code = computed(() => rulesCode(props.values))
const url = computed(() => addressOf('rules', `koda=${code.value}`))

const typed = ref('')
/** The code under look: opened with the address, or typed and checked. */
const looked = ref<string | null>(null)
const applied = ref(false)
watch(
  query,
  (q) => {
    const opened = new URLSearchParams(q).get('koda')
    if (opened === null || props.readOnly) return
    typed.value = opened
    check()
  },
  { immediate: true },
)
function check() {
  applied.value = false
  looked.value = typed.value
}
const read = computed(() => (looked.value === null ? null : readRulesCode(looked.value)))
const next = computed(() => (read.value && 'values' in read.value && ruleChanges(props.values, read.value.values).length ? read.value.values : null))
const status = computed(() => {
  if (applied.value) return t('code.applied')
  if (!read.value) return ''
  if ('error' in read.value) return t(`code.${read.value.error}`)
  return t(next.value ? 'code.changes' : 'code.same')
})
function apply() {
  if (!next.value) return
  rules.setValues(next.value)
  applied.value = true
  looked.value = null
  typed.value = ''
  if (query.value) dropQuery()
}
</script>

<template>
  <section data-test="code">
    <h2>{{ t('code.title') }}</h2>
    <p class="code num" data-test="rules-code">{{ code }}</p>
    <ShareButton name="share-rules" text="share.rules" subject="share.rulesTitle" :url="url" />
    <template v-if="!readOnly">
      <p class="soft">{{ t('code.hint') }}</p>
      <form class="enter" @submit.prevent="check">
        <input v-model="typed" class="field" data-test="code-input" :aria-label="t('code.input')" :placeholder="t('code.input')" autocapitalize="off" autocomplete="off" spellcheck="false" />
        <button type="submit" class="btn btn-secondary" data-test="code-check" @click.prevent="check">{{ t('code.check') }}</button>
      </form>
      <p class="status" data-test="code-status" role="status">{{ status }}</p>
      <template v-if="next">
        <RuleChanges :from="values" :to="next" />
        <button type="button" class="btn btn-primary" data-test="code-apply" @click="apply">{{ t('code.apply') }}</button>
      </template>
    </template>
  </section>
</template>

<style scoped>
h2 {
  font-size: var(--t-l);
}

.code {
  font-size: var(--t-l);
  overflow-wrap: anywhere;
  user-select: all;
}

.soft {
  font-size: var(--t-s);
  color: var(--text-soft);
}

.enter {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.field {
  flex: 1 1 200px;
  min-width: 0;
  min-height: var(--button);
  padding: 0 12px;
  border: 0;
  border-radius: var(--r-s);
  background: var(--ground);
  box-shadow: inset 0 0 0 2px var(--line);
  color: var(--text);
  font: inherit;
}

.status:empty {
  display: none;
}
</style>
