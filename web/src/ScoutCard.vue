<script setup lang="ts">
// The scout that is selected on the map, in the place of the selected tile.
import { computed, onUnmounted } from "vue"
import { moving, selectedScout, shrine, view } from "./game"
import { cannotMove, doing, left, startMoving } from "./scouts"

const crew = computed(() => view.value.scouts?.crew ?? [])
const scout = computed(() => crew.value[selectedScout.value ?? -1])

const hint = computed(() => {
  if (!moving.value) return "Press Move, and then the tile where it should go."
  return cannotMove.value ? `${cannotMove.value} Press another tile.` : "Now press the tile where it should go."
})

/** What it does, and how long until that is done. */
const now = computed(() => {
  if (!scout.value) return ""
  const time = left(scout.value)
  const until = scout.value.doing === "dig" ? "done in" : "there in"
  return time ? `${doing(scout.value)}, ${until} ${time}` : doing(scout.value)
})

/** Always there, so that nothing below moves. */
const why = computed(() => {
  const water = (shrine.value.upgrades.swimming?.level ?? 0) > 0 ? ", and longest in water" : ""
  return `Move shows how long each tile takes. It takes longer far from your land${water}.`
})

const onKey = (event: KeyboardEvent) => {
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
    <p>{{ now }}</p>
    <div class="row">
      <button :aria-pressed="moving" @click="startMoving(selectedScout ?? 0)">Move</button>
      <span>{{ hint }}</span>
    </div>
    <p>{{ why }}</p>
    <p v-if="scout.bag > 0 || scout.doing === 'dig'">
      It brings home what it finds before it goes anywhere else.
    </p>
  </section>
</template>
