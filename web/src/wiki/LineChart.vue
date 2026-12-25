<script setup lang="ts">
// Lines over levels, or over how many there are. On the log scale, something
// that grows by the same factor each time is a straight line.
import { computed, onMounted, onUnmounted, ref } from "vue"
import { short, ticks, time } from "./numbers"

export interface Line {
  name: string
  colour: string
  /** From 1 on. */
  values: number[]
}

const props = defineProps<{
  lines: Line[]
  log: boolean
  /** Values are seconds. */
  isTime?: boolean
  label: string
  /** What the numbers below the chart count, such as "level". */
  across: string
  /** Writes the names at the ends instead of above. */
  named?: boolean
  height?: number
  unit?: string
}>()

const box = ref<HTMLElement>()
const width = ref(320)
const observer = new ResizeObserver(([entry]) => {
  if (entry) width.value = Math.max(200, entry.contentRect.width)
})
onMounted(() => box.value && observer.observe(box.value))
onUnmounted(() => observer.disconnect())

const LEFT = 44
const TOP = 10
const height = computed(() => props.height ?? 170)
const right = computed(() => width.value - (props.named ? 150 : 10))
const bottom = computed(() => height.value - 34)
const count = computed(() => Math.max(2, ...props.lines.map((line) => line.values.length)))

const text = (value: number) => (props.isTime ? time(value) : short(value)) + (props.unit ?? "")

const range = computed(() => {
  const all = props.lines.flatMap((line) => line.values).filter((value) => value > 0)
  const high = Math.max(...all, 0) || 1
  if (!props.log) return { low: 0, high: high * 1.05 }
  // A little room, so that no line lies on the edge.
  return { low: Math.min(...all, high) / 1.4, high: high * 1.4 }
})

const x = (index: number) => LEFT + (index / (count.value - 1)) * (right.value - LEFT)
function y(value: number): number {
  const { low, high } = range.value
  const part = props.log ? Math.log(value / low) / Math.log(high / low) : value / high
  return bottom.value - part * (bottom.value - TOP)
}

const grid = computed(() => ticks(range.value.low, range.value.high, props.log, props.isTime ?? false))
const steps = computed(() => {
  const every = count.value > 16 ? 10 : count.value > 10 ? 2 : 1
  return Array.from({ length: count.value }, (_, index) => index).filter((index) => index % every === 0)
})
const drawn = computed(() =>
  props.lines.map((line) => {
    const points = line.values.map((value, index) => ({ value, at: x(index) })).filter(({ value }) => !props.log || value > 0)
    const end = points.at(-1)
    return {
      ...line,
      path: points.map(({ value, at }, n) => `${n ? "L" : "M"}${at.toFixed(1)} ${y(value).toFixed(1)}`).join(""),
      end: end && { x: end.at, y: y(end.value) },
    }
  }),
)

/** Where each name stands: next to the end of its line, but never on another. */
const names = computed(() => {
  const ends = drawn.value.flatMap(({ name, end }) => (end ? [{ name, ...end }] : []))
  ends.sort((a, b) => a.y - b.y)
  let lowest = -Infinity
  return ends.map((end) => {
    lowest = Math.max(end.y, lowest + 14)
    return { ...end, y: lowest }
  })
})

/** Two lines that can't be told apart look like one that is missing. */
const alike = computed(() => {
  const [a, b, more] = props.lines
  if (!a || !b || more) return false
  return a.values.every((value, index) => Math.abs(value - (b.values[index] ?? 0)) <= 0.04 * value)
})

const shown = ref(-1)
function point(event: PointerEvent) {
  const left = (event.currentTarget as Element).getBoundingClientRect().left
  const part = (event.clientX - left - LEFT) / (right.value - LEFT)
  shown.value = Math.min(count.value - 1, Math.max(0, Math.round(part * (count.value - 1))))
}
/** What a finger tapped stays, until it taps elsewhere. */
function leave(event: PointerEvent) {
  if (event.pointerType === "mouse") shown.value = -1
}
/** A tap also gives focus, and has already chosen its place. */
function focus(event: FocusEvent) {
  if (shown.value < 0 && (event.target as Element).matches(":focus-visible")) shown.value = 0
}
function move(event: KeyboardEvent) {
  const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key]
  if (!step) return
  event.preventDefault()
  shown.value = Math.min(count.value - 1, Math.max(0, shown.value + step))
}
const read = computed(() =>
  props.lines.flatMap(({ name, colour, values }) => {
    const value = values[shown.value]
    return value === undefined ? [] : [{ name, colour, value }]
  }),
)
</script>

<template>
  <figure ref="box" class="chart">
    <figcaption>{{ label }}</figcaption>
    <ul v-if="lines.length > 1 && !named" class="legend">
      <li v-for="line in lines" :key="line.name"><i :style="{ background: line.colour }" />{{ line.name }}</li>
      <li v-if="alike">(nearly the same)</li>
    </ul>
    <svg
      :width="width"
      :height="height"
      tabindex="0"
      role="img"
      :aria-label="`${label}. The arrow keys read the values.`"
      @pointermove="point"
      @pointerdown="point"
      @pointerleave="leave"
      @focus="focus"
      @blur="shown = -1"
      @keydown="move"
    >
      <g v-for="value in grid" :key="value">
        <line class="grid" :x1="LEFT" :x2="right" :y1="y(value)" :y2="y(value)" />
        <text :x="LEFT - 6" :y="y(value) + 4" text-anchor="end">{{ text(value) }}</text>
      </g>
      <text v-for="step in steps" :key="step" :x="x(step)" :y="bottom + 16" text-anchor="middle">{{ step + 1 }}</text>
      <text :x="(LEFT + right) / 2" :y="bottom + 31" text-anchor="middle">{{ across }}</text>
      <line v-if="shown >= 0" class="cross" :x1="x(shown)" :x2="x(shown)" :y1="TOP" :y2="bottom" />
      <g v-for="line in drawn" :key="line.name">
        <path :d="line.path" :stroke="line.colour" />
        <circle v-if="line.end" :cx="line.end.x" :cy="line.end.y" r="4" :fill="line.colour" />
      </g>
      <template v-if="named">
        <text v-for="{ name, x: end, y: beside } in names" :key="name" class="name" :x="end + 9" :y="beside + 4">{{ name }}</text>
      </template>
    </svg>
    <div v-if="shown >= 0" class="tip" :style="x(shown) > width / 2 ? { right: `${width - x(shown) + 10}px` } : { left: `${x(shown) + 10}px` }">
      <span>{{ across }} {{ shown + 1 }}</span>
      <div v-for="{ name, colour, value } in read" :key="name">
        <i :style="{ background: colour }" /><b>{{ text(value) }}</b> {{ name }}
      </div>
    </div>
  </figure>
</template>
