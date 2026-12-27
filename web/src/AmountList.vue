<script setup lang="ts">
import { computed } from "vue"
import InfoBox from "./InfoBox.vue"
import ItemName from "./ItemName.vue"
import { amount, resources, roomFor, view } from "./game"
import type { Cost, Resource } from "./types"

// One line per resource. With `missing`, each line says how much you have of
// what is needed, in red if that isn't enough. `total` is for amounts that
// aren't prices: it also lists zeros, and rounds down. With `explain`, a price
// that doesn't fit in the store has a mark and a tooltip.
const props = defineProps<{ amounts: Cost; missing?: Cost; total?: boolean; explain?: boolean }>()

const rooms = computed(() => (props.explain ? roomFor(props.amounts) : null))

const rows = computed(() =>
  (Object.keys(props.amounts) as Resource[])
    .filter((name) => (props.total ? resources.value.includes(name) : Number(props.amounts[name]) > 0))
    .map((name) => ({ name, room: rooms.value?.[name] ?? "fits" })),
)
</script>

<template>
  <div class="amounts">
    <!-- A `div` only shows the first part, without the box. -->
    <component
      :is="row.room === 'fits' ? 'div' : InfoBox"
      v-for="row in rows"
      :key="row.name"
      :data-amount="row.name"
      :class="{ short: missing && Number(missing[row.name]) > 0 }"
    >
      <template #default>
        <span>
          <ItemName :name="row.name" />
          <span v-if="row.room !== 'fits'" class="too-big" aria-label="Doesn't fit in the store">▾</span>
        </span>
        <span v-if="missing">{{ amount(view.stock[row.name]) }} / {{ amount(amounts[row.name], true) }}</span>
        <span v-else>{{ amount(amounts[row.name], !total) }}</span>
      </template>
      <template #box>
        <h3>More than fits in your store</h3>
        <p v-if="row.room === 'never'">
          You have room for {{ amount(view.cap[row.name]) }} {{ row.name }}. Income stops before you have enough for
          this.
        </p>
        <p v-else>
          You have room for {{ amount(view.cap[row.name]) }} {{ row.name }}. You can save up more, but less and less
          comes in.
        </p>
        <p>Warehouses give more room, and so does each of their levels.</p>
      </template>
    </component>
    <div v-if="rows.length === 0">free</div>
  </div>
</template>
