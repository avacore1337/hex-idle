<script setup lang="ts">
// What something was in the older version, if that reads differently.
defineProps<{ now: string | number; old: string | number | undefined }>()
</script>

<template>
  <small v-if="old !== undefined && old !== '' && String(old) !== String(now)" class="was">was {{ old }}</small>
</template>
