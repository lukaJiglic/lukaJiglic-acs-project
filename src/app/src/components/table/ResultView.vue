<!-- The deal result (criteria 48, 51; SC-05). Every number is one of the
     engine's score parts. -->
<script setup lang="ts">
import { computed } from 'vue'
import { kontraFactor, resultLines } from '../../game/result'
import { signed, t, type Key } from '../../i18n'
import type { DealResult, UserView } from '../../engine/types'

const props = defineProps<{ result: DealResult; view: UserView }>()

const contractName = computed(() => (props.result.contract === null ? '' : t(`contract.${props.result.contract}` as Key)))
const kontras = computed(() =>
  props.result.kontra
    .map((level, target) => ({ level, target }))
    .filter((k) => k.level > 0)
    .map((k) =>
      t('result.kontraLine', {
        target: t(`target.${k.target}` as Key),
        level: t(`kontra.${k.level - 1}` as Key),
        factor: kontraFactor(k.level),
      }),
    ),
)
// D125: after a valat nothing else counts but a lost mond. A valat as the
// contract (11) is scored in the game part; a silent or announced valat in
// the valat part.
const valat = computed(() => props.result.contract === 11 || props.result.parts.some((p) => p[6] !== 0))
/** D163: berač and valat end where the engine ends them, with one line that says why. */
const early = computed(() => {
  const n = props.view.tricks.length
  if (n >= 12) return null
  const c = props.result.contract
  if (c === 7 || c === 9) return t('result.earlyBerac', { n })
  if (c === 10 || c === 11) return t('result.earlyValat', { n })
  return t('result.earlyOther', { n })
})
</script>

<template>
  <section class="result" data-test="result">
    <h2>{{ t('result.title') }}</h2>
    <dl class="facts">
      <dt>{{ t('result.contract') }}</dt>
      <dd data-test="result-contract">{{ contractName }}</dd>
      <template v-if="result.declarer !== null">
        <dt>{{ t('result.declarer') }}</dt>
        <dd data-test="result-declarer">
          {{ t(`seat.${result.declarer}` as Key) }} · {{ result.declarerWon ? t('result.won') : t('result.lost') }}
        </dd>
        <dt>{{ t('result.partner') }}</dt>
        <dd data-test="result-partner">{{ result.partner !== null ? t(`seat.${result.partner}` as Key) : t('result.partnerNone') }}</dd>
        <dt>{{ t('result.points') }}</dt>
        <dd data-test="result-points">{{ t('result.pointsLine', { d: result.declarerPoints, o: result.opponentsPoints }) }}</dd>
      </template>
      <template v-else>
        <dt>{{ t('result.declarer') }}</dt>
        <dd>{{ t('result.noDeclarer') }}</dd>
      </template>
    </dl>
    <p v-if="early" class="note" data-test="early-end">{{ early }}</p>
    <p v-if="valat" class="note" data-test="valat-note">{{ t('result.valatNote') }}</p>
    <ul v-if="kontras.length" class="kontras" data-test="kontras">
      <li v-for="k in kontras" :key="k">{{ k }}</li>
    </ul>

    <div class="seats">
      <div v-for="s in [0, 1, 2, 3]" :key="s" class="seat-lines" :data-test="`lines-${s}`">
        <h3>
          {{ t(`seat.${s}` as Key) }}
          <span v-if="result.doubled[s]" class="radelc" data-test="radelc">{{ t('result.radelc') }}</span>
        </h3>
        <ul>
          <li v-for="l in resultLines(result, s)" :key="l.key" data-test="line">
            <span>{{ t(l.key) }}</span><span class="num">{{ signed(l.value) }}</span>
          </li>
        </ul>
        <p class="entry" data-test="entry">
          <span>{{ t('result.entry') }}</span><span class="num">{{ signed(result.entries[s]) }}</span>
        </p>
      </div>
    </div>
  </section>
</template>

<style scoped>
.result {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

h2 {
  font-size: 20px;
}

.facts {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 2px 12px;
  margin: 0;
  font-size: 14px;
}

dt {
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--stone);
  padding-top: 3px;
}

dd {
  margin: 0;
}

.note {
  margin: 0;
  font-size: 13px;
  font-style: italic;
  color: var(--fired-clay);
}

.kontras {
  margin: 0;
  padding-left: 18px;
  font-family: var(--font-mono);
  font-size: 12px;
}

.seats {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.seat-lines {
  padding: 8px;
  border: 1px solid var(--ink-10);
  border-radius: 8px;
  background: var(--chalk);
}

h3 {
  font-size: 15px;
  display: flex;
  justify-content: space-between;
  align-items: baseline;
}

.radelc {
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--fired-clay);
}

ul {
  list-style: none;
  margin: 4px 0;
  padding: 0;
  font-size: 12px;
}

li,
.entry {
  display: flex;
  justify-content: space-between;
  gap: 6px;
}

.num {
  font-family: var(--font-mono);
}

.entry {
  margin: 0;
  padding-top: 4px;
  border-top: 1px solid var(--ink-20);
  font-weight: 700;
  font-size: 13px;
}
</style>
