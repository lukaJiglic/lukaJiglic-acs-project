<!-- The session table (criterion 50): one row per deal, four columns,
     running totals, radelci as dots under each name. A row's number opens
     the review of that deal (spec 023, criterion 13). -->
<script setup lang="ts">
import { signed, t, type Key } from '../../i18n'
import type { SessionInfo } from '../../engine/types'

/** A session of play, or an evening of the adviser (spec 029). */
defineProps<{ info: Pick<SessionInfo, 'radelci' | 'rows' | 'totals' | 'ended' | 'coach'> }>()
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
      <template v-for="row in info.rows" :key="row.deal">
        <tr data-test="session-row">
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
          <td v-for="s in [0, 1, 2, 3]" :key="s" class="num" :class="{ neg: row.entries[s] < 0 }">{{ signed(row.entries[s]) }}</td>
        </tr>
        <!-- Spec 026, criterion 18: every deal of a coached session says so. -->
        <tr v-if="info.coach" class="helped" data-test="row-coached">
          <td></td>
          <td colspan="4">{{ t('coach.deal', { n: row.stops ?? 0, m: row.takenBack ?? 0 }) }}</td>
        </tr>
        <tr v-if="row.hints" class="helped" data-test="row-helped">
          <td></td>
          <td colspan="4">{{ t('explain.helpedCount', { n: row.hints }) }}</td>
        </tr>
      </template>
      <tr v-if="info.ended" class="penalty" data-test="penalty-row">
        <td>{{ t('session.penalty') }}</td>
        <td v-for="s in [0, 1, 2, 3]" :key="s" class="num" :class="{ neg: info.ended.penalty[s] < 0 }">
          {{ signed(info.ended.penalty[s]) }}
        </td>
      </tr>
    </tbody>
    <tfoot>
      <tr data-test="totals-row">
        <td>{{ info.ended ? t('session.final') : t('session.total') }}</td>
        <td
          v-for="s in [0, 1, 2, 3]"
          :key="s"
          class="num total"
          :class="{ neg: (info.ended ? info.ended.totals[s] : info.totals[s]) < 0 }"
        >
          {{ signed(info.ended ? info.ended.totals[s] : info.totals[s]) }}
        </td>
      </tr>
    </tfoot>
  </table>
</template>

<style scoped>
/* The session table on white (template C3-B): thin dividers, tabular
   figures, negative scores in red (they also carry the minus sign),
   radelci as navy dots. */
.sheet-table {
  width: 100%;
  border-collapse: collapse;
  font-size: var(--t-s);
  font-variant-numeric: tabular-nums;
}

th,
td {
  padding: 4px;
  border-bottom: 1px solid var(--line);
  text-align: right;
}

th:first-child,
td:first-child {
  text-align: left;
}

th {
  vertical-align: bottom;
  font-weight: 400;
  color: var(--text-soft);
}

.name {
  display: block;
  font-weight: 700;
  color: var(--text);
}

.dots {
  display: flex;
  justify-content: flex-end;
  gap: 3px;
  min-height: 8px;
}

.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--navy);
}

.total {
  font-weight: 700;
}

.neg {
  color: var(--red);
}

tfoot td {
  border-top: 2px solid var(--navy);
  border-bottom: 0;
}

/* The deal number opens its review: a text button that reaches 44 px. */
.open {
  font: inherit;
  color: var(--text);
  text-decoration: underline;
  text-underline-offset: 3px;
  background: none;
  border: 0;
  padding: 0 8px;
  min-width: var(--target);
  min-height: var(--target);
  cursor: pointer;
}
</style>
