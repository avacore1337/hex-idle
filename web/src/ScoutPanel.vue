<script setup lang="ts">
// All scouts, and what they can do at the selected tile. What is above that has
// always the same number of lines, so that nothing moves by itself.
import { computed } from "vue"
import {
  check,
  choices,
  describe,
  dispatch,
  isWanted,
  moving,
  selected,
  selectedScout,
  shortly,
  shrine,
  trip,
  tutorial,
  view,
} from "./game"
import { icon } from "./pictures"
import { doing, left, startMoving } from "./scouts"
import type { Action } from "./types"

const scouts = computed(() => view.value.scouts)
/** On a phone, one line says enough until you want to know more. */
const small = matchMedia("(max-width: 700px)").matches

const short = computed(() => {
  const crew = scouts.value?.crew ?? []
  const idle = crew.filter((scout) => scout.doing === "idle").length
  const carried = scouts.value?.in_bags ?? 0
  if (idle > 0) return idle === crew.length ? "nothing to do" : `${idle} with nothing to do`
  return carried > 0 ? `carrying ${carried} ${carried === 1 ? "relic" : "relics"}` : "busy"
})

const canOrderAll = computed(() => {
  // Changes with every order, and with what scouts find.
  void [shrine.value, view.value]
  return "Ok" in check({ type: "order_ruins" })
})

/** Sending a scout to the selected tile, or taking the order back. */
const here = computed(() => {
  const id = selected.value
  const tile = view.value.tiles[id]
  if (!scouts.value || !tile || id === "0,0" || selectedScout.value !== null) return null
  const place = `${choices.terrain[tile.terrain]} ${id}`
  const cancel: Action = { type: "cancel_order", tile: id }
  if ("Ok" in check(cancel)) {
    const text = "A scout has the order to go here."
    return { place, label: "Take back the order", action: cancel, possible: true, text }
  }
  const action: Action = { type: "order_scout", tile: id }
  const result = check(action)
  const takes = trip(id)
  let text = "Err" in result ? describe(result.Err) : ""
  if (!text && takes) {
    const time = shortly(takes.ticks)
    text = takes.relics > 0
      ? `Brings ${takes.relics} ${takes.relics === 1 ? "relic" : "relics"} home in about ${time}, ${shortly(takes.dig_ticks)} of that for digging.`
      : `There in about ${time}. Then it ${scouts.value.auto ? "explores from" : "waits"} here.`
  }
  return { place, label: "Send a scout", action, possible: "Ok" in result, text }
})

/** Whether the tutorial asks for this, here. */
const wanted = computed(() => {
  const asked = tutorial.value.step?.tiles.includes(selected.value) ?? false
  return asked && here.value !== null && isWanted(here.value.action.type)
})
</script>

<template>
  <section v-if="scouts" class="scouts" aria-label="Scouts">
    <details :open="!small">
      <summary>
        <img class="small-icon" :src="icon('scout')" alt="" />
        <strong>{{ scouts.crew.length === 1 ? "Scout" : "Scouts" }}</strong>
        <span>{{ ` ${short}` }}</span>
      </summary>
      <ul>
        <li v-for="(scout, index) in scouts.crew" :key="index">
          <span>{{ doing(scout) }}</span>
          <span class="left">{{ left(scout) }}</span>
          <button
            class="small"
            title="Then press the tile where it should go"
            :aria-pressed="moving && selectedScout === index"
            @click="startMoving(index)"
          >
            Move
          </button>
        </li>
      </ul>
      <div class="row">
        <button
          class="small"
          :class="{ wanted: isWanted('order_ruins') }"
          :disabled="!canOrderAll"
          title="An order for each of them, the nearest to the castle first"
          @click="dispatch({ type: 'order_ruins' })"
        >
          Send to all known ruins
        </button>
        <span>{{ scouts.orders.length }} / {{ scouts.most_orders }} orders waiting</span>
      </div>
      <label title="Otherwise they wait for your orders">
        <input
          type="checkbox"
          :checked="scouts.auto"
          @change="dispatch({ type: 'set_auto_scouts', on: !scouts.auto })"
        />
        Explore and fetch without orders
      </label>
    </details>
    <div v-if="here" class="here">
      <h3>{{ here.place }}</h3>
      <div class="row">
        <button :class="{ wanted }" :disabled="!here.possible" @click="dispatch(here.action)">
          {{ here.label }}
        </button>
        <span>{{ here.text }}</span>
      </div>
    </div>
  </section>
</template>
