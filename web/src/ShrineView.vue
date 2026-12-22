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

const status = ({ cost, affordable }: Upgrade) =>
  cost === null ? "complete" : affordable ? "affordable" : "expensive"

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
      from: place(parent ? parent.at : "0,0"),
      status: status(upgrade),
      canBuy: canBuy(upgrade),
      icon: upgradeIcon(id),
    }
  })
})

// The details of one upgrade, beside it.
const shownId = ref("")
const shown = computed(() => nodes.value.find(({ id }) => id === shownId.value))

function hover(event: PointerEvent, id: string) {
  if (event.pointerType === "mouse") shownId.value = id
}

// Without a mouse, the first tap only shows the details and the second one
// buys. Focus changes `shownId` before the click arrives, so remember it.
let tap: { shown: string } | null = null
function onDown(event: PointerEvent) {
  tap = event.pointerType === "mouse" ? null : { shown: shownId.value }
}

function onClick(id: string, buyable: boolean) {
  const buys = !tap || tap.shown === id
  tap = null
  shownId.value = id
  if (buys && buyable) dispatch({ type: "buy_upgrade", upgrade: id })
}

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
      <button
        v-if="view.ended"
        class="go"
        @click="dispatch({ type: 'start_run', map: shrine.next_map })"
      >
        Start a new run
      </button>
      <button v-else @click="visiting = false">Back to the map</button>
    </header>

    <div class="tree">
      <div class="grid">
        <svg viewBox="-4 -4 8 8" aria-hidden="true">
          <line
            v-for="node in nodes"
            :key="node.id"
            :class="node.status"
            :x1="node.from.x"
            :y1="node.from.y"
            :x2="node.x"
            :y2="node.y"
          />
        </svg>
        <div class="node centre"><span><img :src="centre" alt="" /></span></div>
        <button
          v-for="node in nodes"
          :key="node.id"
          class="node"
          :class="node.status"
          :style="{ '--x': node.x, '--y': node.y }"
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
          <strong>{{ shown.cost === null ? "Complete" : relics(shown.cost) }}</strong>
        </div>
      </div>
    </div>
  </section>
</template>
