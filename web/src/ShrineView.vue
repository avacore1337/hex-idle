<script setup lang="ts">
import { computed, ref } from "vue"
import centre from "./art/icon-shrine.webp"
import { effectLines } from "./effects"
import { dispatch, freePurchases, shrine, view, visiting } from "./game"
import { icon, upgradeIcon } from "./pictures"
import type { Upgrade } from "./types"

// Distances are in steps between neighbours on the hex grid.
const ROW = Math.sqrt(3) / 2
function place(at: string) {
  const [q = 0, r = 0] = at.split(",").map(Number)
  return { x: q + r / 2, y: r * ROW }
}

// Each arm has the colour of the first upgrade on it, by its place.
const ARMS: Record<string, string> = {
  "0,-2": "#5f9e4a",
  "2,-2": "#8b9bb0",
  "2,0": "#d9793b",
  "0,2": "#b98a4e",
  "-2,2": "#d6b93c",
  "-2,0": "#a06fd8",
}
const MIDDLE = "#ffc46b"
/** The number of steps from the middle. */
function steps(at: string): number {
  const [q = 0, r = 0] = at.split(",").map(Number)
  return Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r))
}

function colour(id: string | null): string {
  const upgrade = id ? shrine.value.upgrades[id] : undefined
  if (!upgrade) return MIDDLE
  return ARMS[upgrade.at] ?? colour(upgrade.requires)
}

const status = ({ cost, affordable, needs_core_level }: Upgrade) =>
  cost === null
    ? "complete"
    : affordable && needs_core_level === null ? "affordable" : "expensive"

const canBuy = ({ problem }: Upgrade) =>
  !problem || (freePurchases.value && problem.type === "not_enough_relics")

const nodes = computed(() => {
  const { upgrades } = shrine.value
  return Object.entries(upgrades).map(([id, upgrade]) => {
    const parent = upgrade.requires && upgrades[upgrade.requires]
    return {
      id,
      ...upgrade,
      ...place(upgrade.at),
      from: parent ? place(parent.at) : null,
      colour: colour(id),
      // What it leads to is a surprise, but not that there is more.
      hints: upgrade.level > 0 ? [] : upgrade.leads_to.map(place),
      status: status(upgrade),
      canBuy: canBuy(upgrade),
      icon: upgradeIcon(id) ?? (upgrade.at === "0,0" ? centre : undefined),
    }
  })
})

// The details of one upgrade, beside it.
const shownId = ref("")
const shown = computed(() => nodes.value.find(({ id }) => id === shownId.value))

// Buying can make the tree smaller, which moves it away under the mouse. The
// details of what was bought stay then.
let moved = false
function hover(event: PointerEvent, id: string) {
  if (event.pointerType !== "mouse") return
  if (id || !moved) shownId.value = id
  moved = false
}

// Without a mouse, the first tap only shows the details and the second one
// buys. Focus changes `shownId` before the click arrives, so remember it.
let tap: { shown: string } | null = null
function onDown(event: PointerEvent) {
  tap = event.pointerType === "mouse" ? null : { shown: shownId.value }
}

// A flash on what was just bought.
const bought = ref({ id: "", count: 0 })

function onClick(id: string, buyable: boolean) {
  const buys = !tap || tap.shown === id
  tap = null
  shownId.value = id
  if (!buys || !buyable) return
  const before = reach.value
  dispatch({ type: "buy_upgrade", upgrade: id })
  moved = reach.value !== before
  bought.value = { id, count: bought.value.count + 1 }
}

/** How many steps out to make room for. The tree gets smaller as it grows. */
const reach = computed(() => {
  const places = Object.values(shrine.value.upgrades).flatMap(({ at, level, leads_to }) =>
    level > 0 ? [at] : [at, ...leads_to],
  )
  return Math.max(3, ...places.map(steps))
})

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
          <strong>{{ view.relics.owned }}</strong>
          {{ view.relics.owned === 1 ? "relic" : "relics" }} to spend.
          <template v-if="!view.ended">You can buy upgrades after setting sail.</template>
        </p>
        <p class="legend">
          <span class="affordable">Can buy</span>
          <span class="expensive">Too expensive</span>
          <span class="complete">Complete</span>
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

    <div class="tree">
      <div class="grid" :style="{ '--reach': reach }">
        <svg viewBox="-6 -6 12 12" aria-hidden="true">
          <template v-for="node in nodes" :key="node.id">
            <line
              v-if="node.from"
              :class="[node.status, { owned: node.level > 0 }]"
              :x1="node.from.x"
              :y1="node.from.y"
              :x2="node.x"
              :y2="node.y"
            />
            <line
              v-for="hint in node.hints"
              :key="`${hint.x},${hint.y}`"
              class="hint"
              :x1="node.x"
              :y1="node.y"
              :x2="node.x + (hint.x - node.x) * 0.72"
              :y2="node.y + (hint.y - node.y) * 0.72"
            />
          </template>
        </svg>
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
          :class="[node.status, { owned: node.level > 0 }]"
          :style="{ '--x': node.x, '--y': node.y, '--arm': node.colour }"
          :data-upgrade="node.id"
          :aria-label="node.name"
          :aria-disabled="!node.canBuy"
          @pointerenter="hover($event, node.id)"
          @pointerleave="hover($event, '')"
          @pointerdown="onDown"
          @focus="shownId = node.id"
          @blur="shownId = ''"
          @click="onClick(node.id, node.canBuy)"
        >
          <span><img v-if="node.icon" :src="node.icon" alt="" /></span>
          <small>{{ node.level }}/{{ node.max_level }}</small>
        </button>
        <div
          v-if="shown"
          class="details"
          :class="[shown.status, { left: shown.x > 0 }]"
          :style="{ '--x': shown.x, '--y': shown.y }"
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
          <p v-if="shown.needs_core_level !== null">Reach core level {{ shown.needs_core_level }} first.</p>
          <p v-if="shown.hints.length > 0">Opens up more</p>
          <strong>{{ shown.cost === null ? "Complete" : relics(shown.cost) }}</strong>
        </div>
      </div>
    </div>
  </section>
</template>
