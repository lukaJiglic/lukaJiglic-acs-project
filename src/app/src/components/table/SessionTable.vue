<!-- The session table (criterion 50): one row per deal, four columns,
     running totals, radelci as dots under each name. A row's number opens
     the review of that deal (spec 023, criterion 13). -->
<script setup lang="ts">
import { signed, t, type Key } from '../../i18n'
import type { SessionInfo } from '../../engine/types'

defineProps<{ info: SessionInfo }>()
defineEmits<{ open: [deal: number] }>()

const radelciLabel = (n: number) => `${t('session.radelci')} ${n}`
</script>

<template>
  <table class="sheet-table" data-test="session-table">
    <thead>
      <tr>
        <th>{{ t('session.deal') }}</th>
        <th v-for="s in [0, 1, 2, 3]" :key="s" :data-test="`col-${s}`">
          <span class="name">{{ t(`seat.${s}` as Key) }}</span>
          <span class="dots" :data-test="`radelci-${s}`" :aria-label="radelciLabel(info.radelci[s])">
            <span v-for="d in info.radelci[s]" :key="d" class="dot"></span>
          </span>
        </th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="row in info.rows" :key="row.deal" data-test="session-row">
        <td class="num">
          <button
            type="button"
            class="open"
            data-test="row-review"
            :aria-label="t('session.review', { n: row.deal })"
            @click="$emit('open', row.deal)"
          >
            {{ row.deal }}
          </button>
        </td>
        <td v-for="s in [0, 1, 2, 3]" :key="s" class="num">{{ signed(row.entries[s]) }}</td>
      </tr>
      <tr v-if="info.ended" class="penalty" data-test="penalty-row">
        <td>{{ t('session.penalty') }}</td>
        <td v-for="s in [0, 1, 2, 3]" :key="s" class="num">{{ signed(info.ended.penalty[s]) }}</td>
      </tr>
    </tbody>
    <tfoot>
      <tr data-test="totals-row">
        <td>{{ info.ended ? t('session.final') : t('session.total') }}</td>
        <td v-for="s in [0, 1, 2, 3]" :key="s" class="num total">
          {{ signed(info.ended ? info.ended.totals[s] : info.totals[s]) }}
        </td>
      </tr>
    </tfoot>
  </table>
</template>

<style scoped>
.sheet-table {
  width: 100%;
  border-collapse: collapse;
  font-family: var(--font-mono);
  font-size: 12px;
}

th,
td {
  padding: 5px 4px;
  border-bottom: 1px solid var(--ink-10);
  text-align: right;
}

th:first-child,
td:first-child {
  text-align: left;
}

th {
  vertical-align: bottom;
}

.name {
  display: block;
  font-family: var(--font-display);
  font-size: 13px;
  color: var(--carbon);
}

.dots {
  display: flex;
  justify-content: flex-end;
  gap: 3px;
  min-height: 8px;
}

.dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--clay);
}

.penalty td {
  color: var(--fired-clay);
}

.total {
  font-weight: 700;
  color: var(--carbon);
}

tfoot td {
  border-top: 2px solid var(--ink-20);
  border-bottom: 0;
}

.open {
  font: inherit;
  color: var(--clay);
  text-decoration: underline;
  background: none;
  border: 0;
  padding: 4px 6px;
  min-width: 32px;
  min-height: 32px;
  cursor: pointer;
}
</style>
