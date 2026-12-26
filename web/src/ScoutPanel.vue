<script setup lang="ts">
// Always the same number of lines, so that nothing below it moves.
import { computed } from "vue"
import { check, dispatch, isWanted, select, shrine, view } from "./game"
import { icon } from "./pictures"
import { doing, goal, left } from "./scouts"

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
</script>

<template>
  <section v-if="scouts" class="scouts" aria-label="Scouts">
    <details :open="!small">
      <summary>
        <img class="small-icon" :src="icon('scout')" alt="" />
        {{ scouts.crew.length === 1 ? "Scout" : "Scouts" }}
        <span>{{ short }}</span>
      </summary>
      <ul>
        <li v-for="(scout, index) in scouts.crew" :key="index">
          <button class="small" title="Select where it is going" @click="select(goal(scout))">
            {{ doing(scout) }}
          </button>
          <span>{{ left(scout) }}</span>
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
  </section>
</template>
