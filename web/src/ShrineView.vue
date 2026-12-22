<script lang="ts">
import { reactive } from "vue"

// Coming back to the shrine shows the same place. A zoom of 0 isn't set yet.
const place = reactive({ x: 0, y: 0, zoom: 0 })
</script>

<script setup lang="ts">
import { computed, onUnmounted, ref } from "vue"
import { useCamera } from "./camera"
import { effectLines } from "./effects"
import { arriving, dispatch, freePurchases, shrine, view, visiting } from "./game"
import { icon, scene, shrinePicture, upgradeIcon } from "./pictures"
import type { Upgrade } from "./types"

// Distances are in steps between neighbours on the hex grid.
const ROW = Math.sqrt(3) / 2
function position(at: string) {
  const [q = 0, r = 0] = at.split(",").map(Number)
  return { x: q + r / 2, y: r * ROW }
}

const SECTIONS: Record<string, string> = {
  wood: "#5f9e4a",
  stone: "#8b9bb0",
  metal: "#d9793b",
  food: "#d8566b",
  storage: "#b98a4e",
  land: "#d6c43c",
  faith: "#a06fd8",
}
const MIDDLE = "#ffc46b"

function status({ cost, affordable, needs, needs_core_level }: Upgrade): string {
  if (cost === null) return "complete"
  if (needs.length > 0 || needs_core_level !== null) return "blocked"
  return affordable ? "affordable" : "expensive"
}

const canBuy = ({ problem }: Upgrade) =>
  !problem || (freePurchases.value && problem.type === "not_enough_relics")

interface Point {
  x: number
  y: number
}
/** Lines between clusters are thicker. */
const isTrunk = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y) > 1.1

const ownedCount = computed(
  () => Object.values(shrine.value.upgrades).filter(({ level }) => level > 0).length,
)

const nodes = computed(() => {
  const { upgrades } = shrine.value
  const visible = new Set(Object.values(upgrades).map(({ at }) => at))
  return Object.entries(upgrades).map(([id, upgrade]) => {
    const here = position(upgrade.at)
    const from = upgrade.requires.flatMap((required) => {
      const parent = upgrades[required]
      if (!parent) return []
      const there = position(parent.at)
      const inside = parent.section === upgrade.section
      return { ...there, trunk: isTrunk(here, there), inside }
    })
    // What it leads to is a surprise, but not that there is more.
    const hidden = upgrade.leads_to.filter((at) => !visible.has(at))
    return {
      id,
      ...upgrade,
      ...here,
      from,
      hints: hidden.map(position).map((there) => {
        // The whole way would be too long between clusters.
        const length = Math.hypot(there.x - here.x, there.y - here.y)
        const part = Math.min(0.72, 1.1 / length)
        return { x: here.x + (there.x - here.x) * part, y: here.y + (there.y - here.y) * part }
      }),
      colour: SECTIONS[upgrade.section] ?? MIDDLE,
      status: status(upgrade),
      canBuy: canBuy(upgrade),
      isMiddle: upgrade.at === "0,0",
      icon: upgrade.at === "0,0" ? shrinePicture(ownedCount.value) : upgradeIcon(id),
    }
  })
})

/** The coloured ground behind each section, as far as it is visible. */
const regions = computed(() =>
  Object.entries(SECTIONS)
    .map(([section, colour]) => ({
      section,
      colour,
      nodes: nodes.value.filter((node) => node.section === section),
    }))
    // Brighter the more of it you own.
    .map((region) => {
      const owned = region.nodes.filter(({ level }) => level > 0).length
      return { ...region, opacity: 0.18 + 0.27 * (owned / Math.max(1, region.nodes.length)) }
    })
    .filter((region) => region.nodes.length > 0),
)

const NEIGHBOURS = ["1,0", "0,1", "-1,1", "-1,0", "0,-1", "1,-1"].map(position)

/** How far a point is from a line. */
function distance(point: Point, from: Point, to: Point): number {
  const [dx, dy] = [to.x - from.x, to.y - from.y]
  const along = ((point.x - from.x) * dx + (point.y - from.y) * dy) / (dx * dx + dy * dy)
  const part = Math.min(1, Math.max(0, along))
  return Math.hypot(from.x + dx * part - point.x, from.y + dy * part - point.y)
}

/** Something grows beside each upgrade that you own, where there is room. */
const scenery = computed(() => {
  const lines = nodes.value.flatMap((node) => [
    ...node.from.map((from) => [from, node] as const),
    ...node.hints.map((hint) => [node, hint] as const),
  ])
  const placed: (Point & { picture: string; section: string })[] = []
  nodes.value.forEach((node, index) => {
    const picture = scene(node.section)
    if (node.level === 0 || !picture) return
    // Starts in another direction for each, or it would look like a pattern.
    for (let turn = 0; turn < 6; turn++) {
      const step = NEIGHBOURS[(index + turn) % 6]!
      const spot = { x: node.x + step.x, y: node.y + step.y }
      const taken = [...nodes.value, ...placed].some(
        (other) => Math.hypot(other.x - spot.x, other.y - spot.y) < 0.9,
      )
      if (taken || lines.some(([from, to]) => distance(spot, from, to) < 0.42)) continue
      placed.push({ ...spot, picture, section: node.section })
      return
    }
  })
  // The nearest last, so that it covers what is behind it.
  return placed.sort((a, b) => a.y - b.y)
})

const { camera, size, zoom, dragging, centre, onWheel, onDown, onMove, onUp } = useCamera(
  // So that the first cluster of each section fits.
  ({ width, height }) => ({
    x: 0,
    y: 0,
    zoom: Math.max(28, Math.min(66, width / 11, height / 9.5)),
  }),
  [28, 160],
  place,
)

// The details of one upgrade, beside it.
const shownId = ref("")
const shown = computed(() => nodes.value.find(({ id }) => id === shownId.value))

function hover(event: PointerEvent, id: string) {
  if (event.pointerType === "mouse") shownId.value = id
}

/** Keeps the details on the screen, whichever edge the upgrade is near. */
const side = computed(() => {
  if (!shown.value) return {}
  const y = ((shown.value.y - camera.y) * camera.zoom) / (size.height / 2)
  const share = Math.min(1, Math.max(-1, y))
  return { "--up": `${-50 - 48 * share}%` }
})

// Without a mouse, the first tap only shows the details and the second one
// buys. Focus changes `shownId` before the click arrives, so remember it.
let tap: { shown: string } | null = null
function onTap(event: PointerEvent) {
  tap = event.pointerType === "mouse" ? null : { shown: shownId.value }
}

// With a keyboard you can reach upgrades that are off the screen.
function onFocus(event: FocusEvent, node: Point & { id: string }) {
  shownId.value = node.id
  const byKeyboard = (event.target as HTMLElement).matches(":focus-visible")
  const [x, y] = [Math.abs(node.x - camera.x), Math.abs(node.y - camera.y)]
  const outside = x * camera.zoom > size.width / 2 - 40 || y * camera.zoom > size.height / 2 - 40
  if (byKeyboard && outside) Object.assign(camera, { x: node.x, y: node.y })
}

// A flash on what was just bought.
const bought = ref({ id: "", count: 0 })

function onClick(id: string, buyable: boolean) {
  if (dragging.value) return
  const buys = !tap || tap.shown === id
  tap = null
  shownId.value = id
  if (!buys || !buyable) return
  dispatch({ type: "buy_upgrade", upgrade: id })
  bought.value = { id, count: bought.value.count + 1 }
}

// The relics of the last run fly to the counter, which counts them.
const calm = matchMedia("(prefers-reduced-motion: reduce)").matches
const brought = calm ? 0 : arriving.value
arriving.value = 0
const FLYING = 1400
const flying = ref(Math.min(brought, 16))
const counted = ref(brought > 0 ? 0 : 1)
if (brought > 0) {
  const start = performance.now()
  let frame = requestAnimationFrame(function count(now) {
    counted.value = Math.min(1, Math.max(0, (now - start) / FLYING))
    if (counted.value < 1) frame = requestAnimationFrame(count)
    else flying.value = 0
  })
  onUnmounted(() => cancelAnimationFrame(frame))
}
const relicsShown = computed(
  () => view.value.relics.owned - Math.round(brought * (1 - counted.value)),
)

const flash = computed(() => nodes.value.find(({ id }) => id === bought.value.id))

/** The buttons that start a run, by map. */
const starts = computed(() => {
  const { maps, next_map } = shrine.value
  const names = Object.entries(maps)
  if (names.length < 2) return { [next_map]: "Start a new run" }
  return Object.fromEntries(names.map(([id, name]) => [id, `Start on ${name}`]))
})

const relics = (count: number) => `${count} ${count === 1 ? "relic" : "relics"}`
</script>

<template>
  <section class="shrine" aria-label="Shrine">
    <header>
      <div>
        <h1>Shrine</h1>
        <p>
          <img class="small-icon" :src="icon('relics')" alt="" />
          <strong>{{ relicsShown }}</strong>
          {{ relicsShown === 1 ? "relic" : "relics" }} to spend.
          <template v-if="!view.ended">You can buy upgrades after setting sail.</template>
        </p>
        <p class="legend">
          <span class="affordable">Can buy</span>
          <span class="expensive">Too expensive</span>
          <span class="complete">Complete</span>
          <span class="blocked">Needs something else first</span>
        </p>
      </div>
      <div v-if="view.ended" class="row">
        <button
          v-for="(name, map) in starts"
          :key="map"
          class="go"
          @click="dispatch({ type: 'start_run', map })"
        >
          {{ name }}
        </button>
      </div>
      <button v-else @click="visiting = false">Back to the map</button>
    </header>

    <div
      ref="area"
      class="tree"
      :class="{ dragging }"
      @wheel.prevent="onWheel"
      @pointerdown="onDown"
      @pointermove="onMove"
      @pointerup="onUp"
      @pointercancel="onUp"
      @dragstart.prevent
    >
      <div
        class="grid"
        :style="{ '--step': `${camera.zoom}px`, '--camera-x': camera.x, '--camera-y': camera.y }"
      >
        <svg viewBox="-13 -13 26 26" aria-hidden="true">
          <g
            v-for="region in regions"
            :key="region.section"
            class="region"
            :data-section="region.section"
            :style="{ '--arm': region.colour, opacity: region.opacity }"
          >
            <template v-for="node in region.nodes" :key="node.id">
              <circle :cx="node.x" :cy="node.y" r="0.95" />
              <template v-for="(from, index) in node.from" :key="index">
                <line v-if="from.inside" :x1="from.x" :y1="from.y" :x2="node.x" :y2="node.y" />
              </template>
            </template>
            <template v-for="spot in scenery" :key="`${spot.x},${spot.y}`">
              <circle v-if="spot.section === region.section" :cx="spot.x" :cy="spot.y" r="0.8" />
            </template>
          </g>
          <template v-for="node in nodes" :key="node.id">
            <line
              v-for="(from, index) in node.from"
              :key="index"
              :class="['link', node.status, { owned: node.level > 0, trunk: from.trunk }]"
              :x1="from.x"
              :y1="from.y"
              :x2="node.x"
              :y2="node.y"
            />
            <line
              v-for="hint in node.hints"
              :key="`${hint.x},${hint.y}`"
              class="hint"
              :x1="node.x"
              :y1="node.y"
              :x2="hint.x"
              :y2="hint.y"
            />
          </template>
        </svg>
        <img
          v-for="spot in scenery"
          :key="`${spot.x},${spot.y}`"
          class="scenery"
          :src="spot.picture"
          alt=""
          :style="{ '--x': spot.x, '--y': spot.y }"
        />
        <div
          v-if="flash"
          :key="bought.count"
          class="flash"
          :style="{ '--x': flash.x, '--y': flash.y, '--arm': flash.colour }"
        />
        <button
          v-for="node in nodes"
          :key="node.id"
          class="node"
          :class="[node.status, { owned: node.level > 0, middle: node.isMiddle }]"
          :style="{ '--x': node.x, '--y': node.y, '--arm': node.colour }"
          :data-upgrade="node.id"
          :aria-label="node.name"
          :aria-disabled="!node.canBuy"
          @pointerenter="hover($event, node.id)"
          @pointerleave="hover($event, '')"
          @pointerdown="onTap"
          @focus="onFocus($event, node)"
          @blur="shownId = ''"
          @click="onClick(node.id, node.canBuy)"
        >
          <span><img v-if="node.icon" :key="node.icon" :src="node.icon" alt="" /></span>
          <small v-if="!node.isMiddle || node.level === 0">{{ node.level }}/{{ node.max_level }}</small>
        </button>
        <div
          v-if="shown"
          class="details"
          :class="[shown.status, { left: shown.x > camera.x }]"
          :style="{ '--x': shown.x, '--y': shown.y, ...side }"
          role="tooltip"
        >
          <h3>
            {{ shown.name }} <span>{{ shown.level }}/{{ shown.max_level }}</span>
          </h3>
          <template v-if="shown.now && shown.next">
            <p v-for="line in effectLines(shown.now)" :key="line">Now: {{ line }}</p>
            <p v-for="line in effectLines(shown.next)" :key="line">Next: {{ line }}</p>
          </template>
          <template v-else>
            <p v-for="line in effectLines(shown.now ?? shown.effect)" :key="line">{{ line }}</p>
          </template>
          <p v-for="name in shown.needs" :key="name">Also needs {{ name }}</p>
          <p v-if="shown.needs_core_level !== null">Reach core level {{ shown.needs_core_level }} first.</p>
          <p v-if="shown.hints.length > 0">Opens up more</p>
          <strong>{{ shown.cost === null ? "Complete" : relics(shown.cost) }}</strong>
        </div>
      </div>
    </div>
    <div v-if="flying > 0" class="flight" aria-hidden="true">
      <img class="ship" :src="icon('ship')" alt="" />
      <img
        v-for="number in flying"
        :key="number"
        class="relic"
        :src="icon('relics')"
        alt=""
        :style="{ '--number': number, '--side': ((number * 5) % 7) - 3 }"
      />
    </div>
    <div class="camera">
      <button aria-label="Zoom in" @click="zoom(1.25)">+</button>
      <button aria-label="Zoom out" @click="zoom(0.8)">−</button>
      <button @click="centre">Centre</button>
    </div>
  </section>
</template>
