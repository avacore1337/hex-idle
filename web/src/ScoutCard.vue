<script setup lang="ts">
// The scout that is selected on the map, in the place of the selected tile.
import { computed } from "vue"
import { select, selectedScout, view } from "./game"
import { doing, goal, left } from "./scouts"

const crew = computed(() => view.value.scouts?.crew ?? [])
const scout = computed(() => crew.value[selectedScout.value ?? -1])
</script>

<template>
  <section v-if="scout" class="tile-panel" aria-label="Selected scout">
    <h2>{{ crew.length > 1 ? `Scout ${(selectedScout ?? 0) + 1}` : "Scout" }}</h2>
    <p>
      {{ doing(scout) }}
      <template v-if="left(scout)">· {{ left(scout) }}</template>
    </p>
    <div class="row">
      <button :disabled="scout.path.length === 0" @click="select(goal(scout))">Select where it is going</button>
    </div>
    <p>To send a scout somewhere, select a tile and press "Send a scout".</p>
  </section>
</template>
