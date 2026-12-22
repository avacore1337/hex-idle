<script setup lang="ts">
import { computed } from "vue"
import { duration, view } from "./game"

// Only whole seconds that have passed.
const time = computed(() => duration(view.value.tick - (view.value.tick % 10)))
</script>

<template>
  <span>{{ time }}</span>
</template>
