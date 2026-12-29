<!-- The chart of "Napredek" (spec 051, criterion 10): mistakes per deal over
     the blocks of deals. One measure, so one colour; every column carries its
     number, and the table under it says the same in words. -->
<script setup lang="ts">
import { computed } from 'vue'
import { decimal } from '../game/strength'
import { blockName, type Block } from '../lib/study'

const props = defineProps<{ blocks: readonly Block[] }>()

/** As many as stand side by side on a phone; the table has them all. */
const SHOWN = 10
const [W, H] = [320, 150]
/** Room for the number on the highest column, and for the names under the line. */
const [TOP, BASE] = [22, 126]
const BAR = 22

const columns = computed(() => {
  const shown = props.blocks.slice(-SHOWN)
  const sums = shown.map((b) => (b.graded ? b.mistakes! + b.blunders! : null))
  const most = Math.max(1, ...sums.map((s) => s ?? 0))
  const band = W / Math.max(shown.length, 5)
  return shown.map((b, k) => {
    const sum = sums[k]
    const height = sum === null ? 0 : (sum / most) * (BASE - TOP)
    const [x, y, r] = [band * k + (band - BAR) / 2, BASE - height, Math.min(4, height)]
    return {
      to: b.to,
      mid: band * k + band / 2,
      y,
      value: sum === null ? '–' : decimal(sum),
      title: blockName(b),
      // Round at the top, square on the line.
      path: height ? `M${x} ${BASE}V${y + r}q0 ${-r} ${r} ${-r}h${BAR - 2 * r}q${r} 0 ${r} ${r}V${BASE}z` : '',
    }
  })
})
</script>

<template>
  <svg :viewBox="`0 0 ${W} ${H}`" class="chart" aria-hidden="true" data-test="progress-chart">
    <line x1="0" :x2="W" :y1="BASE" :y2="BASE" class="base" />
    <g v-for="c in columns" :key="c.to" data-test="progress-column">
      <title>{{ c.title }}</title>
      <path v-if="c.path" :d="c.path" class="bar" />
      <text :x="c.mid" :y="c.y - 6" class="value">{{ c.value }}</text>
      <text :x="c.mid" :y="H - 6">{{ c.to }}</text>
    </g>
  </svg>
</template>

<style scoped>
.chart {
  display: block;
  width: 100%;
  height: auto;
}

.base {
  stroke: var(--line);
}

.bar {
  fill: var(--navy);
}

text {
  font-size: var(--t-s);
  text-anchor: middle;
  fill: var(--text-soft);
  font-variant-numeric: tabular-nums;
}

.value {
  fill: var(--text);
}
</style>
