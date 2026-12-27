<script setup lang="ts">
// The scout that is selected on the map, in the place of the selected tile.
import { computed, onUnmounted } from "vue"
import { moving, selectedScout, view } from "./game"
import { cannotMove, doing, left, startMoving } from "./scouts"

const crew = computed(() => view.value.scouts?.crew ?? [])
const scout = computed(() => crew.value[selectedScout.value ?? -1])

const hint = computed(() => {
  if (!moving.value) return ""
  return cannotMove.value ? `${cannotMove.value} Press another tile.` : "Now press the tile where it should go."
})

/** What it does, and how long until that is done. */
const now = computed(() => {
  if (!scout.value) return ""
  const time = left(scout.value)
  const until = scout.value.doing === "dig" ? "done in" : "there in"
  return time ? `${doing(scout.value)}, ${until} ${time}` : doing(scout.value)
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
    <!-- In the same line, so that nothing below moves. -->
    <p>{{ hint || now }}</p>
    <div class="row">
      <button :aria-pressed="moving" @click="startMoving(selectedScout ?? 0)">Move</button>
    </div>
  </section>
</template>
