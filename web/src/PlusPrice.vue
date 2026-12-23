<script setup lang="ts">
import AmountList from "./AmountList.vue"
import type { Cost } from "./types"

// What a double click on the plus costs, beside the mouse.
defineProps<{ price: Cost | null }>()
</script>

<template>
  <div v-if="price" class="plus-price">
    <strong>Double click to claim</strong>
    <AmountList :amounts="price" />
  </div>
</template>
