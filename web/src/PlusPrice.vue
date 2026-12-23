<script setup lang="ts">
import AmountList from "./AmountList.vue"
import type { Cost } from "./types"

// What a click on the plus costs, beside the mouse.
defineProps<{ price: Cost | null; mouse: { x: number; y: number } }>()
</script>

<template>
  <div v-if="price" class="plus-price" :style="{ left: `${mouse.x}px`, top: `${mouse.y}px` }">
    <strong>Claim</strong>
    <AmountList :amounts="price" />
  </div>
</template>
