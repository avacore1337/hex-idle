<script setup lang="ts">
import { icon } from "./pictures"

// A resource with its icon, such as in a list of prices.
defineProps<{ name: string }>()
</script>

<template>
  <span class="item"><img v-if="icon(name)" :src="icon(name)" alt="" />{{ name }}</span>
</template>
