<script setup lang="ts">
import { computed } from "vue"
import { amount, view } from "./game"
import type { Cost, Resource } from "./types"

// One line per resource. With `missing`, each line says how much you have of
// what is needed, in red if that isn't enough.
const props = defineProps<{ amounts: Cost; missing?: Cost; all?: boolean }>()

const rows = computed(() =>
  (Object.keys(props.amounts) as Resource[]).filter(
    (name) => props.all || Number(props.amounts[name]) > 0,
  ),
)
</script>

<template>
  <div class="amounts">
    <div
      v-for="name in rows"
      :key="name"
      :data-amount="name"
      :class="{ short: missing && Number(missing[name]) > 0 }"
    >
      <span>{{ name }}</span>
      <span v-if="missing">{{ amount(view.stock[name]) }} / {{ amount(amounts[name], true) }}</span>
      <span v-else>{{ amount(amounts[name]) }}</span>
    </div>
    <div v-if="rows.length === 0">free</div>
  </div>
</template>
