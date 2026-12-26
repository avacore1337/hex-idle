<script setup lang="ts">
// The scout that is selected on the map, in the place of the selected tile.
import { computed, onUnmounted } from "vue"
import { selectedScout, view } from "./game"
import { cannotMove, doing, left, moving, startMoving } from "./scouts"

const crew = computed(() => view.value.scouts?.crew ?? [])
const scout = computed(() => crew.value[selectedScout.value ?? -1])

const hint = computed(() => {
  if (!moving.value) return "Press Move, and then the tile where it should go."
  return cannotMove.value ? `${cannotMove.value} Press another tile.` : "Now press the tile where it should go."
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
    <p>
      {{ doing(scout) }}
      <template v-if="left(scout)">· {{ left(scout) }}</template>
    </p>
    <div class="row">
      <button :aria-pressed="moving" @click="startMoving(selectedScout ?? 0)">Move</button>
      <span>{{ hint }}</span>
    </div>
    <p v-if="scout.bag > 0 || scout.doing === 'dig'">
      It brings home what it finds before it goes anywhere else.
    </p>
  </section>
</template>
