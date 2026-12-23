<script setup lang="ts">
import { computed } from "vue"
import InfoBox from "./InfoBox.vue"
import ItemName from "./ItemName.vue"
import { amount, inspection, resources, view } from "./game"
import { RESOURCES, type Cost } from "./types"

const rows = computed(() =>
  resources.value.map((name) => {
    const full = Number(inspection.value.full_income_per_second[name])
    const income = Number(view.value.income_per_second[name])
    return {
      name,
      stock: amount(view.value.stock[name]),
      cap: amount(view.value.cap[name]),
      over: Number(view.value.stock[name]) > Number(view.value.cap[name]),
      income: amount(view.value.income_per_second[name]),
      full: amount(inspection.value.full_income_per_second[name]),
      slowed: income < full,
      percent: full > 0 ? Math.round((income / full) * 100) : 100,
    }
  }),
)

const perSecond = (amounts: Cost) =>
  RESOURCES.filter((name) => Number(amounts[name]) > 0)
    .map((name) => `${amount(amounts[name])} ${name}/s`)
    .join(", ")
</script>

<template>
  <section class="resources" aria-label="Resources">
    <InfoBox v-for="row in rows" :key="row.name" :data-resource="row.name">
      <div class="resource" :class="{ over: row.over }">
        <ItemName :name="row.name" />
        <span class="stock">{{ row.stock }} / {{ row.cap }}</span>
        <!-- Always there, so that nothing moves. -->
        <span class="slowed" :class="{ no: !row.slowed }" :aria-hidden="!row.slowed" aria-label="Less comes in">▾</span>
      </div>
      <template #box>
        <h3>{{ row.name }}</h3>
        <dl>
          <dt>Income</dt>
          <dd :class="{ over: row.slowed }">{{ row.income }}/s</dd>
          <dt>Normal</dt>
          <dd>{{ row.full }}/s</dd>
          <dt>Now</dt>
          <dd :class="{ over: row.slowed }">{{ row.percent }}% of normal</dd>
        </dl>
        <p>Income falls when you have more than {{ row.cap }}, and stops at three times as much.</p>
      </template>
    </InfoBox>
    <p v-if="view.trade" aria-label="Markets">
      Markets sell {{ perSecond(view.trade.sold) }} for {{ perSecond(view.trade.bought) }}.
    </p>
  </section>
</template>
