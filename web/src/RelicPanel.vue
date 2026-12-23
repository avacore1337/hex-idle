<script setup lang="ts">
import { computed, ref } from "vue"
import ship from "./art/icon-ship.webp"
import BonusSummary from "./BonusSummary.vue"
import { icon } from "./pictures"
import { amount, check, describe, dispatch, duration, isWanted, resources, shrine, view, visiting } from "./game"

const relics = computed(() => view.value.relics)
const earned = computed(() => {
  const { from_core, from_churches, from_ruins, from_faith } = relics.value
  return from_core + from_churches + from_ruins + from_faith
})

const asking = ref(false)

/** Why this run can't end yet. */
const tooEarly = computed(() => {
  void [earned.value, shrine.value]
  const result = check({ type: "set_sail" })
  return "Err" in result ? describe(result.Err) : ""
})
</script>

<template>
  <section class="relics" aria-label="Relics">
    <img :src="ship" alt="" />
    <div>
      <h2>Relics</h2>
      <!-- Every line is always there, so that nothing moves. -->
      <dl>
        <dt>You have</dt>
        <dd>{{ relics.owned }} <img class="small-icon" :src="icon('relics')" alt="" /></dd>
        <template v-if="resources.includes('gold')">
          <dt>Gold there</dt>
          <dd title="Brought to the shrine by earlier runs. What is in your store when you set sail is added.">
            {{ amount(relics.gold) }}
          </dd>
        </template>
        <dt>Core</dt>
        <dd title="From the level of your core">+{{ relics.from_core }}</dd>
        <dt>Churches</dt>
        <dd title="From the levels of your churches">+{{ relics.from_churches }}</dd>
        <dt>Ruins</dt>
        <dd title="From the ruins you claimed in this run">+{{ relics.from_ruins }}</dd>
        <dt>Faith</dt>
        <dd title="From the faith your churches have made in this run">
          +{{ relics.from_faith }} for {{ amount(relics.faith) }}
        </dd>
        <dt>Per second</dt>
        <dd>{{ amount(relics.faith_per_second) }} faith</dd>
        <dt>Next one</dt>
        <dd title="Faith towards the next relic, and what it needs">
          {{ amount(relics.towards_next) }} /
          {{ relics.next_needs === null ? "–" : amount(relics.next_needs, true) }}
        </dd>
        <dt>Ready in</dt>
        <dd>
          {{ relics.next_in_ticks === null ? "needs a church" : duration(relics.next_in_ticks) }}
        </dd>
      </dl>
    </div>
    <p v-if="asking" class="ask">
      End this run for {{ earned }} {{ earned === 1 ? "relic" : "relics" }}? You lose your land,
      buildings and resources.
      <template v-if="Number(view.stock.gold) > 0">
        The {{ amount(view.stock.gold) }} gold in your store comes home with you.
      </template>
      <span class="row">
        <button @click="dispatch({ type: 'set_sail' })">Yes, set sail</button>
        <button @click="asking = false">Not yet</button>
      </span>
    </p>
    <div v-else class="row">
      <span v-if="tooEarly">{{ tooEarly }}</span>
      <button v-else :class="{ wanted: isWanted('set_sail') }" @click="asking = true">Set sail for +{{ earned }}</button>
      <button :aria-pressed="visiting" @click="visiting = !visiting">Shrine</button>
    </div>
    <details>
      <summary>Your bonuses</summary>
      <BonusSummary />
    </details>
  </section>
</template>
