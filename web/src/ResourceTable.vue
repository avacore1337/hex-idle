<script setup lang="ts">
import { computed } from "vue"
import { amount, inspection, view } from "./game"
import type { Resource } from "./types"

const resources: Resource[] = ["timber", "stone", "metal"]

const rows = computed(() =>
  resources.map((name) => {
    const full = Number(inspection.value.full_income_per_second[name])
    const income = Number(view.value.income_per_second[name])
    return {
      name,
      stock: amount(view.value.stock[name]),
      caps: Number(view.value.stock[name]) / Number(view.value.cap),
      income: amount(view.value.income_per_second[name]),
      share: full > 0 ? `${Math.round((income / full) * 100)}%` : "–",
    }
  }),
)
</script>

<template>
  <section aria-label="Resources">
    <table>
      <thead>
        <tr>
          <th></th>
          <th>Stock</th>
          <th>× cap</th>
          <th title="Per second">Income</th>
          <th title="How much of the full income is left after the soft cap">Of full</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in rows" :key="row.name" :data-resource="row.name">
          <th>{{ row.name }}</th>
          <td>{{ row.stock }}</td>
          <td>{{ row.caps.toFixed(2) }}</td>
          <td>{{ row.income }}</td>
          <td>{{ row.share }}</td>
        </tr>
      </tbody>
    </table>
    <p>Cap {{ amount(view.cap) }}</p>
  </section>
</template>
