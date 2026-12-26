<script setup lang="ts">
import { computed } from "vue"
import InfoBox from "./InfoBox.vue"
import ItemName from "./ItemName.vue"
import { amount, duration, inspection, resources, TICKS_PER_SECOND, view } from "./game"
import { RESOURCES, type Cost } from "./types"

/** Until a store holds `goal` times its cap, if nothing else changes. Above the
 * cap, less and less comes in: see the soft cap in DESIGN.md. */
function until(goal: 1 | 2, stock: number, cap: number, income: number): string {
  if (stock >= goal * cap) return "now"
  if (income <= 0) return "never"
  const filling = Math.max(0, cap - stock) / income
  const above = goal === 1 ? 0 : ((4 * cap * cap) / income) * (1 / cap - 1 / (3 * cap - Math.max(stock, cap)))
  return duration((filling + above) * TICKS_PER_SECOND)
}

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
      full_in: until(1, Number(view.value.stock[name]), Number(view.value.cap[name]), full),
      twice_in: until(2, Number(view.value.stock[name]), Number(view.value.cap[name]), full),
    }
  }),
)

/** Faith towards the next relic. Always there, so that a first church moves nothing. */
const faith = computed(() => view.value.relics)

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
          <dt>Full in</dt>
          <dd>{{ row.full_in }}</dd>
          <dt>2× in</dt>
          <dd>{{ row.twice_in }}</dd>
        </dl>
        <p>Income falls when you have more than {{ row.cap }}, and stops at three times as much.</p>
        <p v-if="view.trade && [view.trade.sold, view.trade.bought].some((amounts) => Number(amounts[row.name]) > 0)">
          Markets sell {{ perSecond(view.trade.sold) }} for {{ perSecond(view.trade.bought) }}.
        </p>
      </template>
    </InfoBox>
    <InfoBox data-resource="faith">
      <div class="resource">
        <ItemName name="faith" />
        <span class="stock">
          {{ amount(faith.towards_next) }} / {{ faith.next_needs === null ? "–" : amount(faith.next_needs, true) }}
        </span>
        <span class="slowed no" aria-hidden="true">▾</span>
      </div>
      <template #box>
        <h3>faith</h3>
        <dl>
          <dt>Income</dt>
          <dd>{{ amount(faith.faith_per_second) }}/s</dd>
          <dt>Next relic in</dt>
          <dd>{{ faith.next_in_ticks === null ? "needs a church" : duration(faith.next_in_ticks) }}</dd>
          <dt>So far</dt>
          <dd>+{{ faith.from_faith }} for {{ amount(faith.faith) }}</dd>
        </dl>
        <p>Churches make faith. It turns into relics when you set sail, and each one needs more than the last.</p>
      </template>
    </InfoBox>
  </section>
</template>
