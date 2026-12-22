<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from "vue"
import { TILT } from "../art/frame.mjs"
import { check, choices, claims, planningCore, preview, selected, showPictures, shrine, view } from "./game"
import { FRAME_ON_TILE, pictures } from "./pictures"

const SIZE = 40
const WIDTH = Math.sqrt(3) * SIZE

const corners = (radius: number) =>
  Array.from({ length: 6 }, (_, corner) => {
    const angle = (Math.PI / 180) * (60 * corner - 30)
    return `${(radius * Math.cos(angle)).toFixed(2)},${(radius * Math.sin(angle)).toFixed(2)}`
  })
const shape = corners(SIZE).join(" ")
// Drawn inside the tile, so that neighbours don't cover it.
const outline = corners(SIZE - 3).join(" ")

// The neighbour across each side, where side 0 is between corners 0 and 1.
const SIDES = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]] as const
const borderCorners = corners(SIZE - 1.5)

/** A line along the sides of an owned tile that face land you don't own. */
function border(q: number, r: number): string {
  return SIDES.map(([dq, dr], side) =>
    view.value.tiles[`${q + dq},${r + dr}`]?.owned
      ? ""
      : `M${borderCorners[side]}L${borderCorners[(side + 1) % 6]}`,
  ).join("")
}

/** Whether the core or a tile that it doesn't reach is selected. */
const showReach = computed(() => {
  // Every action replaces this, and only actions change the answer.
  void shrine.value
  if (selected.value === "0,0") return true
  const result = check({ type: "claim", tile: selected.value })
  return "Err" in result && result.Err.type === "too_far"
})

const reach = computed(() => around(view.value.core.claim_distance))

/** What the next level of the core would reach, while the player considers it. */
const nextReach = computed(() => {
  void shrine.value
  if (!planningCore.value || selected.value !== "0,0") return null
  return preview({ type: "upgrade", tile: "0,0" })?.after.claim_distance ?? null
})

/** The land that the next level would open up. */
const opening = computed(() => {
  const found = new Set<string>()
  if (nextReach.value === null) return found
  const next = view.value.core.level + 1
  for (const tile of Object.keys(view.value.tiles)) {
    const result = check({ type: "claim", tile })
    if ("Err" in result && result.Err.type === "too_far" && result.Err.core_level <= next) {
      found.add(tile)
    }
  }
  return found
})

/** A line around all land up to this far from the core. */
function around(limit: number): string {
  const away = (q: number, r: number) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r))
  const points = corners(SIZE).map((corner) => corner.split(",").map(Number))
  let path = ""
  for (let q = -limit; q <= limit; q++) {
    for (let r = -limit; r <= limit; r++) {
      if (away(q, r) !== limit) continue
      const [x, y] = [WIDTH * (q + r / 2), 1.5 * SIZE * r]
      const at = ([dx = 0, dy = 0]: number[] = []) => `${(x + dx).toFixed(2)} ${(y + dy).toFixed(2)}`
      SIDES.forEach(([dq, dr], side) => {
        if (away(q + dq, r + dr) > limit) path += `M${at(points[side])}L${at(points[(side + 1) % 6])}`
      })
    }
  }
  return path
}

// Leaves some ground visible when everything is built on.
const BUILDING_SIZE = 0.87

// The pictures look at the ground from an angle, which makes it less high.
const squash = computed(() => (showPictures.value ? Math.sin((TILT * Math.PI) / 180) : 1))

const tiles = computed(() =>
  Object.entries(view.value.tiles)
    .map(([id, tile]) => {
      const [q = 0, r = 0] = id.split(",").map(Number)
      const claim = claims.value.get(id)
      const { building } = tile
      const core = id === "0,0"
      const name = core ? "Core" : building && choices.buildings[building.building]
      const level = core ? view.value.core.level : building?.level
      const images = showPictures.value
        ? pictures(tile.terrain, core ? "core" : building?.building)
        : null
      return {
        id,
        ...tile,
        r,
        x: WIDTH * (q + r / 2),
        y: 1.5 * SIZE * r * squash.value,
        state: tile.owned ? "owned" : claim ? "claimable" : claim === false ? "reachable" : "far",
        images,
        opening: opening.value.has(id),
        border: tile.owned ? border(q, r) : "",
        // The name is only needed if there is no picture.
        lines: [
          images ? null : name,
          level && (images ? `${level}` : `level ${level}`),
          building?.boost ? `+${building.boost}%` : null,
        ].filter((line) => line),
        title: [
          `${id}: ${choices.terrain[tile.terrain]}`,
          level ? `${name} level ${level}` : name,
        ]
          .filter((part) => part)
          .join(", "),
      }
    })
    // From back to front, because tall things reach over the tile behind.
    .sort((a, b) => a.r - b.r || a.x - b.x),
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
  if (event.buttons === 0) return onUp(event)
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

function onUp(event: PointerEvent) {
  // Another finger doesn't end this drag.
  if (drag?.id !== event.pointerId) return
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
        :class="['tile', tile.state, { selected: tile.id === selected, opening: tile.opening }]"
        :data-tile="tile.id"
        @click="select(tile.id)"
      >
        <title>{{ tile.title }}</title>
        <image v-if="tile.images" :href="tile.images.base" v-bind="FRAME_ON_TILE" />
        <polygon v-else :points="shape" :class="['ground', tile.terrain]" />
        <!-- On the ground, so behind whatever stands on it. -->
        <path
          v-if="tile.border"
          :d="tile.border"
          :transform="`scale(1 ${squash})`"
          class="border"
        />
        <polygon
          v-if="tile.id === selected"
          :points="outline"
          :transform="`scale(1 ${squash})`"
          class="outline"
        />
        <template v-if="tile.images">
          <image
            v-for="(image, layer) in tile.images.things"
            :key="image"
            :href="image"
            v-bind="FRAME_ON_TILE"
            :transform="layer === 1 ? `scale(${BUILDING_SIZE})` : undefined"
          />
        </template>
        <!-- The pictures are see-through for clicks, so that tall things don't
             get in the way of the tile behind. -->
        <polygon
          v-if="tile.images"
          :points="shape"
          :transform="`scale(1 ${squash})`"
          class="ground pictured"
        />
      </g>
      <!-- On top of all pictures. -->
      <path
        v-if="nextReach !== null"
        :d="around(nextReach)"
        :transform="`scale(1 ${squash})`"
        class="reach next"
      />
      <path v-if="showReach" :d="reach" :transform="`scale(1 ${squash})`" class="reach" />
      <g
        v-for="tile in tiles"
        :key="tile.id"
        :transform="`translate(${tile.x} ${tile.y})`"
        class="overlay"
      >
        <g v-if="tile.state === 'claimable'" class="buy">
          <circle r="7" />
          <path d="M-3.5 0H3.5M0 -3.5V3.5" />
        </g>
        <text
          v-for="(line, index) in tile.lines"
          :key="index"
          :y="tile.images ? 14 + 12 * index : -5 + 13 * index"
        >
          {{ line }}
        </text>
      </g>
    </svg>
    <div class="camera">
      <button aria-label="Zoom in" @click="zoom(1.25)">+</button>
      <button aria-label="Zoom out" @click="zoom(0.8)">−</button>
      <button @click="Object.assign(camera, START)">Centre</button>
    </div>
  </div>
</template>
