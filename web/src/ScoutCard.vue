<script setup lang="ts">
// The scout that is selected on the map, in the place of the selected tile.
import { computed, onUnmounted } from "vue"
import { selectedScout, shortly, view } from "./game"
import { cannotMove, doing, left, moving, startMoving } from "./scouts"

const crew = computed(() => view.value.scouts?.crew ?? [])
const scout = computed(() => crew.value[selectedScout.value ?? -1])

const hint = computed(() => {
  if (!moving.value) return "Press Move, and then the tile where it should go."
  return cannotMove.value ? `${cannotMove.value} Press another tile.` : "Now press the tile where it should go."
})

/** What it does, and how long that and the tile that it walks to take. */
const now = computed(() => {
  if (!scout.value) return ""
  const { step_ticks } = scout.value
  const step = step_ticks ? `${shortly(step_ticks)} for this tile` : ""
  return [doing(scout.value), left(scout.value), step].filter(Boolean).join(" · ")
})

/** How long tiles take, for choosing where to send it. */
const pace = computed(() => {
  const { step_ticks, farther_ticks, swimming } = view.value.scouts?.pace ?? {}
  if (!step_ticks) return ""
  const farther = farther_ticks ? `, and ${shortly(farther_ticks)} more for each step away from it` : ""
  const water = swimming ? ` Swimming takes ${1 + swimming / 100} times as long.` : ""
  return `When you send it, a tile takes ${shortly(step_ticks)} on your land${farther}.${water}`
})

const onKey =(event: KeyboardEvent) => {
  if (event.key === "Escape") moving.value = false
}
document.addEventListener("keydown", onKey)
onUnmounted(() => {
  document.removeEventListener("keydown", onKey)
  moving.value = false
})
</script>

<template>
  <section v-if="scout" class="tile-panel" aria-label="Selected scout">
    <h2>{{ crew.length > 1 ? `Scout ${(selectedScout ?? 0) + 1}` : "Scout" }}</h2>
    <p>
      {{ now }}
    </p>
    <div class="row">
      <button :aria-pressed="moving" @click="startMoving(selectedScout ?? 0)">Move</button>
      <span>{{ hint }}</span>
    </div>
    <p>{{ pace }}</p>
    <p v-if="scout.bag > 0 || scout.doing === 'dig'">
      It brings home what it finds before it goes anywhere else.
    </p>
  </section>
</template>
