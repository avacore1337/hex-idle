<script setup lang="ts">
// Opens over the game after buying the upgrade with `win = true` in
// `data/upgrades.toml`, the last thing there is. The text names that upgrade.
import { onMounted, useTemplateRef } from "vue"
import { duration, shrine, showWon } from "./game"

const box = useTemplateRef("box")
onMounted(() => box.value?.showModal())
</script>

<template>
  <dialog ref="box" class="settings victory" aria-label="You have won" @close="showWon = false">
    <h2>★ You have won!</h2>
    <p v-if="shrine.won">
      The Sea chart is yours, after {{ shrine.won.runs }} {{ shrine.won.runs === 1 ? "run" : "runs" }} and
      {{ duration(shrine.won.ticks) }}.
    </p>
    <p>
      This is the end of the game <strong>for now</strong>. Nothing beyond the Sea chart has been made yet, but more is
      planned.
    </p>
    <p>You can go on playing here as long as you like.</p>
    <div class="row end">
      <button autofocus @click="box?.close()">Continue</button>
    </div>
  </dialog>
</template>
