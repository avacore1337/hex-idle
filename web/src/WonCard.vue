<script setup lang="ts">
import { duration, shrine, showWon } from "./game"
</script>

<template>
  <section v-if="showWon && shrine.won" class="away won-card" aria-label="You have won">
    <h2>★ You have won</h2>
    <p>
      The Sea chart is yours, after {{ shrine.won.runs }} {{ shrine.won.runs === 1 ? "run" : "runs" }} and
      {{ duration(shrine.won.ticks) }}.
    </p>
    <p>One day it will lead to other islands. Until then you can go on here as long as you like.</p>
    <button @click="showWon = false">Continue</button>
  </section>
</template>
