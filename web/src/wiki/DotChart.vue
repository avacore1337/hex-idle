<script setup lang="ts">
// One row for each thing, with a dot for now and one for before. Always on the
// log scale, because a church costs thousands of times as much as a farm.
import { computed } from "vue"
import { ticks, time } from "./numbers"

const props = defineProps<{
  label: string
  /** In seconds. */
  rows: { name: string; now: number; before?: number }[]
}>()

const sorted = computed(() => [...props.rows].sort((a, b) => a.now - b.now))
const range = computed(() => {
  const all = props.rows.flatMap(({ now, before }) => (before ? [now, before] : [now]))
  return { low: Math.min(...all) / 1.3, high: Math.max(...all) * 1.3 }
})
const at = (value: number) => {
  const { low, high } = range.value
  return `${(Math.log(value / low) / Math.log(high / low)) * 100}%`
}
const grid = computed(() => ticks(range.value.low, range.value.high, true, true))
const compares = computed(() => props.rows.some((row) => row.before))
</script>

<template>
  <figure class="chart dots">
    <figcaption>{{ label }}</figcaption>
    <ul v-if="compares" class="legend">
      <li><i class="now" />Now</li>
      <li><i class="before" />Before</li>
    </ul>
    <div v-for="{ name, now, before } in sorted" :key="name" class="line">
      <span>{{ name }}</span>
      <div class="track">
        <i v-for="value in grid" :key="value" class="tick" :style="{ left: at(value) }" />
        <b v-if="before" class="before" :style="{ left: at(before) }" />
        <b class="now" :style="{ left: at(now) }" />
      </div>
      <strong>{{ time(now) }}</strong>
      <small v-if="compares">{{ before ? (time(before) === time(now) ? "same" : `was ${time(before)}`) : "new" }}</small>
    </div>
    <div class="line axis">
      <span />
      <div class="track">
        <small v-for="value in grid" :key="value" :style="{ left: at(value) }">{{ time(value) }}</small>
      </div>
    </div>
  </figure>
</template>
