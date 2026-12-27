<script lang="ts">
import { reactive } from "vue"

// Coming back to the shrine shows the same place. A zoom of 0 isn't set yet.
const place = reactive({ x: 0, y: 0, zoom: 0 })
</script>

<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue"
import { FRAME } from "../art/frame.mjs"
import { introduction } from "./buildings"
import { useCamera } from "./camera"
import { effectLines } from "./effects"
import { amount, arriving, dispatch, duration, freePurchases, isWanted, resources, showWon, shrine, view, visiting } from "./game"
import { HEXAGON, middle, mix, position, surroundings, type Point } from "./scenery"
import { icon, scene, shrinePicture, upgradeIcon } from "./pictures"
import type { Upgrade } from "./types"
import { changeLines } from "./words"

const SECTIONS: Record<string, string> = {
  wood: "#5f9e4a",
  stone: "#8b9bb0",
  metal: "#d9793b",
  food: "#d8566b",
  storage: "#b98a4e",
  land: "#d6c43c",
  faith: "#a06fd8",
  // The bridge, the mountain pass and the Sea chart.
  voyage: "#3fb5b0",
  scouts: "#5b86d6",
}
const MIDDLE = "#ffc46b"

function status({ cost, affordable, needs, spend_first }: Upgrade): string {
  if (cost === null) return "complete"
  if (needs.length > 0 || spend_first) return "blocked"
  return affordable ? "affordable" : "expensive"
}

const canBuy = ({ problem }: Upgrade) =>
  !problem || (freePurchases.value && problem.type.startsWith("not_enough"))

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
      isGoal: upgrade.section === "voyage",
      icon: upgrade.at === "0,0" ? shrinePicture(ownedCount.value) : upgradeIcon(id),
    }
  })
})

const recommended = computed(() => nodes.value.filter((node) => node.recommended))

// For the tiles of upgrades, the first ring around them, and the second.
const DARK = [0.55, 0.44, 0.2]
const LIT = [0.95, 0.72, 0.3]
/** Coloured tiles under the upgrades and around them. The empty ones take the
 * colours of the upgrades nearby, mixed where sections meet. What you own
 * lights up the tiles around it. */
const ground = computed(() =>
  surroundings(
    nodes.value.filter(({ isMiddle }) => !isMiddle).map(({ at, colour, level }) => ({ at, colour, lit: level > 0 })),
    LIT.length - 1,
  ).map(({ at, ring, colours, lit }) => ({
    at,
    ...position(at),
    colour: mix(colours),
    opacity: (lit ? LIT : DARK)[ring],
  })),
)

/** What each section is about: one large picture behind its first cluster. It is
 * a bit darker than the upgrades and not see-through, so that the ground doesn't colour it. */
const symbols = Object.keys(SECTIONS).map((section) => {
  const { x, y } = middle(shrine.value.layout, section)
  const width = 2.9
  const height = (width * (FRAME.top - FRAME.bottom)) / (FRAME.right - FRAME.left)
  // What it shows stands a bit below the middle of the picture.
  return { section, href: scene(section), width, x: x - width / 2, y: y - height * 0.55 }
})
const shownSymbols = computed(() => {
  const visible = new Set(nodes.value.map(({ section }) => section))
  return symbols.filter(({ section, href }) => href && visible.has(section))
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
const changes = computed(() => {
  const { now, next } = shown.value ?? {}
  return now && next ? changeLines(effectLines(now), effectLines(next)) : null
})

function hover(event: PointerEvent, id: string) {
  if (event.pointerType === "mouse") shownId.value = id
}

/** Keeps the details on the screen, whichever edge the upgrade is near. */
const side = computed(() => {
  if (!shown.value) return {}
  const y = ((shown.value.y - camera.y) * camera.zoom) / (size.height / 2)
  const share = Math.min(1, Math.max(-1, y))
  return { "--up": `${-50 - 48 * share}%`, "--half": `${size.width / 2}px` }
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
const FLYING = 1400
const flying = ref(0)
/** Those that the counter doesn't show yet. */
const underway = ref(0)
let frame = 0
function land() {
  cancelAnimationFrame(frame)
  flying.value = underway.value = 0
}
onUnmounted(land)

// The shrine may already be open when a run ends.
watch(
  arriving,
  (brought) => {
    if (brought === 0) return
    arriving.value = 0
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return
    flying.value = Math.min(brought, 16)
    underway.value = brought
    const start = performance.now()
    frame = requestAnimationFrame(function count(now) {
      const part = Math.min(1, Math.max(0, (now - start) / FLYING))
      underway.value = Math.round(brought * (1 - part))
      if (part < 1) frame = requestAnimationFrame(count)
      else land()
    })
  },
  { immediate: true },
)
// Buying something or leaving doesn't wait for them.
watch([() => bought.value.count, () => view.value.ended], land)
const relicsShown = computed(() => view.value.relics.owned - underway.value)

const flash = computed(() => nodes.value.find(({ id }) => id === bought.value.id))

/** The buttons that start a run, by map. */
const starts = computed(() => {
  const { maps, next_map } = shrine.value
  const names = Object.entries(maps)
  if (names.length < 2) return { [next_map]: "Next island" }
  return Object.fromEntries(names.map(([id, name]) => [id, `Start on ${name}`]))
})

const relics = (count: number) => `${count} ${count === 1 ? "relic" : "relics"}`

/** Whether the question about resetting the upgrades is open. */
const resetting = ref(false)
/** How many relics that gives back, and the gold. */
const returned = computed(() => {
  const { relics: count, gold } = shrine.value.gives_back ?? { relics: 0, gold: "0" }
  return Number(gold) > 0 ? ` (${count}) and gold (${amount(gold)})` : ` (${count})`
})
function reset() {
  land()
  dispatch({ type: "reset_upgrades" })
}
// Also after a new run or another game.
watch(
  () => shrine.value.gives_back === null,
  () => (resetting.value = false),
)
</script>

<template>
  <section class="shrine" aria-label="Shrine">
    <header>
      <div>
        <div class="title">
          <h1>Shrine</h1>
          <!-- Its room is always there, or the upgrades would move. -->
          <button
            v-if="view.ended"
            class="small worse"
            :class="{ covered: !shrine.gives_back }"
            @click="resetting = !resetting"
          >
            Reset upgrades
          </button>
        </div>
        <p>
          <img class="small-icon" :src="icon('relics')" alt="" />
          <strong>{{ relicsShown }}</strong>
          {{ relicsShown === 1 ? "relic" : "relics" }}
          <template v-if="resources.includes('gold')">
            and <img class="small-icon" :src="icon('gold')" alt="" />
            <strong>{{ amount(view.relics.gold) }}</strong> gold
          </template>
          to spend.
          <template v-if="!view.ended">You can buy upgrades after setting sail.</template>
        </p>
        <p v-if="shrine.won" class="won">
          ★ You have won, after {{ shrine.won.runs }} {{ shrine.won.runs === 1 ? "run" : "runs" }} and
          {{ duration(shrine.won.ticks) }}.
          <button class="small" @click="showWon = true">Show again</button>
        </p>
        <p class="legend">
          <!-- Always there, or the upgrades would move when the last one is bought. -->
          <span class="good">★ Recommended</span>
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
          :class="{ wanted: isWanted('start_run') }"
          @click="dispatch({ type: 'start_run', map })"
        >
          {{ name }}
        </button>
      </div>
      <button v-else @click="visiting = false">Back to the map</button>
      <!-- Over the header, so that nothing moves and no second click buys what is below. -->
      <p v-if="resetting && shrine.gives_back" class="ask">
        Reset upgrades? This gives back all relics{{ returned }}.
        <span class="row">
          <button @click="reset">Yes</button>
          <button @click="resetting = false">No</button>
        </span>
      </p>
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
          <polygon
            v-for="tile in ground"
            :key="tile.at"
            class="ground-tile"
            :points="HEXAGON"
            :transform="`translate(${tile.x} ${tile.y})`"
            :fill="tile.colour"
            :style="{ opacity: tile.opacity }"
          />
        </svg>
        <!-- Not in the drawing, because Safari can't darken a part of one. -->
        <img
          v-for="symbol in shownSymbols"
          :key="symbol.section"
          class="symbol"
          :data-symbol="symbol.section"
          :src="symbol.href"
          alt=""
          :style="{ '--x': symbol.x, '--y': symbol.y, '--width': symbol.width }"
        />
        <svg viewBox="-13 -13 26 26" aria-hidden="true">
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
        <div
          v-if="flash"
          :key="bought.count"
          class="flash"
          :style="{ '--x': flash.x, '--y': flash.y, '--arm': flash.colour }"
        />
        <!-- A golden edge, which has to lie behind because upgrades are cut out. -->
        <div
          v-for="node in recommended"
          :key="node.id"
          class="recommended"
          :class="{ middle: node.isMiddle }"
          :data-recommended="node.id"
          :style="{ '--x': node.x, '--y': node.y }"
        />
        <button
          v-for="node in nodes"
          :key="node.id"
          class="node"
          :class="[node.status, { owned: node.level > 0, middle: node.isMiddle, goal: node.isGoal, wanted: isWanted('buy_upgrade', node.id) }]"
          :style="{ '--x': node.x, '--y': node.y, '--arm': node.colour }"
          :data-upgrade="node.id"
          :aria-label="node.recommended ? `${node.name}, recommended` : node.name"
          :aria-disabled="!node.canBuy"
          @pointerenter="hover($event, node.id)"
          @pointerleave="hover($event, '')"
          @pointerdown="onTap"
          @focus="onFocus($event, node)"
          @blur="shownId = ''"
          @click="onClick(node.id, node.canBuy)"
        >
          <span><img v-if="node.icon" :key="node.icon" :src="node.icon" alt="" /></span>
          <small v-if="node.spend_first">{{ node.spend_first.spent }}/{{ node.spend_first.needed }}</small>
          <small v-else-if="!node.isMiddle || node.level === 0">{{ node.level }}/{{ node.max_level }}</small>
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
          <p v-if="shown.recommended" class="good">★ Recommended</p>
          <template v-if="shown.now && shown.next">
            <p v-for="line in changes" :key="line">{{ line }}</p>
            <template v-if="!changes">
              <p>Now:</p>
              <p v-for="line in effectLines(shown.now)" :key="line">{{ line }}</p>
              <p>Next:</p>
              <p v-for="line in effectLines(shown.next)" :key="line">{{ line }}</p>
            </template>
          </template>
          <template v-else>
            <p v-for="line in effectLines(shown.now ?? shown.effect)" :key="line">{{ line }}</p>
            <template v-if="shown.effect.unlock">
              <p v-for="line in introduction(shown.effect.unlock)" :key="line">{{ line }}</p>
            </template>
          </template>
          <p v-if="shown.spend_first">
            Needs {{ shown.spend_first.needed }} relics spent on other upgrades. So far: {{ shown.spend_first.spent }}
          </p>
          <template v-else>
            <p v-for="name in shown.needs" :key="name">Also needs {{ name }}</p>
          </template>
          <p v-if="shown.hints.length > 0">Leads to more upgrades</p>
          <strong>
            {{ shown.cost === null ? "Complete" : relics(shown.cost) }}
            <template v-if="Number(shown.gold) > 0">and {{ amount(shown.gold, true) }} gold</template>
          </strong>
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
