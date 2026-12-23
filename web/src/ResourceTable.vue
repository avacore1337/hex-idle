<script setup lang="ts">
import { computed } from "vue"
import ItemName from "./ItemName.vue"
import { amount, inspection, resources, view } from "./game"
import { RESOURCES, type Cost } from "./types"

const rows = computed(() =>
  resources.value.map((name) => {
    const full = Number(inspection.value.full_income_per_second[name])
    const income = Number(view.value.income_per_second[name])
    const percent = full > 0 ? Math.round((income / full) * 100) : 100
    return {
      name,
      stock: amount(view.value.stock[name]),
      cap: amount(view.value.cap[name]),
      over: Number(view.value.stock[name]) > Number(view.value.cap[name]),
      income: amount(view.value.income_per_second[name]),
      full: amount(inspection.value.full_income_per_second[name]),
      slowed: income < full,
      why: `${percent}% of the normal income. It falls when the stock is above the cap, and stops at three times the cap.`,
    }
  }),
)

const perSecond = (amounts: Cost) =>
  RESOURCES.filter((name) => Number(amounts[name]) > 0)
    .map((name) => `${amount(amounts[name])} ${name}/s`)
    .join(", ")
</script>

<template>
  <section aria-label="Resources">
    <table>
      <thead>
        <tr>
          <th></th>
          <th title="What you have, and how much fits before income falls">Stock / cap</th>
          <th title="What you get per second, and what you get while the stock is below the cap">
            Income / normal
          </th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in rows" :key="row.name" :data-resource="row.name">
          <th><ItemName :name="row.name" /></th>
          <td :class="{ over: row.over }">{{ row.stock }} / {{ row.cap }}</td>
          <td :class="{ over: row.slowed }" :title="row.why">{{ row.income }} / {{ row.full }}</td>
        </tr>
      </tbody>
    </table>
    <p v-if="view.trade" aria-label="Markets">
      Markets sell {{ perSecond(view.trade.sold) }} for {{ perSecond(view.trade.bought) }}.
    </p>
  </section>
</template>
