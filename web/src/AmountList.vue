<script setup lang="ts">
import { computed } from "vue"
import ItemName from "./ItemName.vue"
import { amount, resources, view } from "./game"
import type { Cost, Resource } from "./types"

// One line per resource. With `missing`, each line says how much you have of
// what is needed, in red if that isn't enough. `total` is for amounts that
// aren't prices: it also lists zeros, and rounds down.
const props = defineProps<{ amounts: Cost; missing?: Cost; total?: boolean }>()

const rows = computed(() =>
  (Object.keys(props.amounts) as Resource[]).filter((name) =>
    props.total ? resources.value.includes(name) : Number(props.amounts[name]) > 0,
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
      <ItemName :name="name" />
      <span v-if="missing">{{ amount(view.stock[name]) }} / {{ amount(amounts[name], true) }}</span>
      <span v-else>{{ amount(amounts[name], !total) }}</span>
    </div>
    <div v-if="rows.length === 0">free</div>
  </div>
</template>
