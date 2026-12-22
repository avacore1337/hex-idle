<script setup lang="ts">
import { computed } from "vue"
import { summary } from "./effects"
import { shrine } from "./game"

const total = computed(() => summary(shrine.value.bonuses))
</script>

<template>
  <section class="summary" aria-label="Your bonuses">
    <div>
      <h3>Bonuses</h3>
      <ul>
        <li v-for="line in total.bonuses" :key="line">{{ line }}</li>
        <li v-if="total.bonuses.length === 0">None yet</li>
      </ul>
    </div>
    <div>
      <h3>Unlocked</h3>
      <ul>
        <li v-for="line in total.unlocks" :key="line">{{ line }}</li>
        <li v-if="total.unlocks.length === 0">Nothing yet</li>
      </ul>
    </div>
  </section>
</template>
