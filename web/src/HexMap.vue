<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from "vue"
import { choices, claims, selected, view } from "./game"

const SIZE = 40
const WIDTH = Math.sqrt(3) * SIZE

const hexagon = (radius: number) =>
  Array.from({ length: 6 }, (_, corner) => {
    const angle = (Math.PI / 180) * (60 * corner - 30)
    return `${(radius * Math.cos(angle)).toFixed(2)},${(radius * Math.sin(angle)).toFixed(2)}`
  }).join(" ")
const shape = hexagon(SIZE)
// Drawn inside the tile, so that neighbours don't cover it.
const outline = hexagon(SIZE - 2.5)

const tiles = computed(() =>
  Object.entries(view.value.tiles).map(([id, tile]) => {
    const [q = 0, r = 0] = id.split(",").map(Number)
    const claim = claims.value.get(id)
    const building = tile.building && choices.buildings[tile.building.building]
    return {
      id,
      ...tile,
      x: WIDTH * (q + r / 2),
      y: 1.5 * SIZE * r,
      state: tile.owned ? "owned" : claim ? "claimable" : claim === false ? "reachable" : "far",
      label: id === "0,0" ? "Core" : building,
      title: `${id}: ${choices.terrain[tile.terrain]}`,
    }
  }),
)

// The camera only moves when the player moves it. `x` and `y` are the point of
// the map in the middle of the screen, and `zoom` is in pixels per map unit.
const START = { x: 0, y: 0, zoom: 1.25 }
const camera = reactive({ ...START })
const svg = ref<SVGSVGElement>()
const size = reactive({ width: 1, height: 1 })

const observer = new ResizeObserver(([entry]) => {
  if (entry) Object.assign(size, { width: entry.contentRect.width, height: entry.contentRect.height })
})
onMounted(() => svg.value && observer.observe(svg.value))
onUnmounted(() => observer.disconnect())

const box = computed(() => {
  const [width, height] = [size.width / camera.zoom, size.height / camera.zoom]
  return `${camera.x - width / 2} ${camera.y - height / 2} ${width} ${height}`
})

/** Zooms while keeping one point in place, given in pixels from the middle. */
function zoom(factor: number, x = 0, y = 0) {
  const next = Math.min(4, Math.max(0.3, camera.zoom * factor))
  camera.x += x / camera.zoom - x / next
  camera.y += y / camera.zoom - y / next
  camera.zoom = next
}

function onWheel(event: WheelEvent) {
  const area = svg.value?.getBoundingClientRect()
  if (!area) return
  const x = event.clientX - area.left - area.width / 2
  const y = event.clientY - area.top - area.height / 2
  // Some browsers count lines instead of pixels.
  const pixels = event.deltaMode === 0 ? event.deltaY : event.deltaY * 30
  zoom(Math.exp(-pixels / 600), x, y)
}

// Small movements are still a click.
const DRAG_FROM = 5
let drag: { id: number; x: number; y: number } | null = null
const dragging = ref(false)

function onDown(event: PointerEvent) {
  if (event.button > 1 || drag) return
  drag = { id: event.pointerId, x: event.clientX, y: event.clientY }
  dragging.value = false
}

function onMove(event: PointerEvent) {
  if (drag?.id !== event.pointerId) return
  // The button may have been released outside the map.
  if (event.buttons === 0) return onUp()
  const [x, y] = [event.clientX - drag.x, event.clientY - drag.y]
  if (!dragging.value) {
    if (Math.hypot(x, y) < DRAG_FROM) return
    dragging.value = true
    svg.value?.setPointerCapture(event.pointerId)
  }
  camera.x -= x / camera.zoom
  camera.y -= y / camera.zoom
  drag = { id: drag.id, x: event.clientX, y: event.clientY }
}

function onUp() {
  drag = null
  // The click event comes after this one, and must still see it.
  setTimeout(() => (dragging.value = false))
}

function select(tile: string) {
  if (!dragging.value) selected.value = tile
}
</script>

<template>
  <div class="map">
    <svg
      ref="svg"
      :viewBox="box"
      :class="{ dragging }"
      aria-label="Map"
      @wheel.prevent="onWheel"
      @pointerdown="onDown"
      @pointermove="onMove"
      @pointerup="onUp"
      @pointercancel="onUp"
    >
      <g
        v-for="tile in tiles"
        :key="tile.id"
        :transform="`translate(${tile.x} ${tile.y})`"
        :class="['tile', tile.state, { selected: tile.id === selected }]"
        :data-tile="tile.id"
        @click="select(tile.id)"
      >
        <title>{{ tile.title }}</title>
        <polygon :points="shape" :class="['ground', tile.terrain]" />
        <polygon :points="outline" class="outline" />
        <text v-if="tile.label" y="-5">{{ tile.label }}</text>
        <text v-if="tile.building" y="8">level {{ tile.building.level }}</text>
        <text v-if="tile.building?.boost" y="21">+{{ tile.building.boost }}%</text>
      </g>
    </svg>
    <div class="camera">
      <button aria-label="Zoom in" @click="zoom(1.25)">+</button>
      <button aria-label="Zoom out" @click="zoom(0.8)">−</button>
      <button @click="Object.assign(camera, START)">Centre</button>
    </div>
  </div>
</template>
