<script setup lang="ts">
import { computed, ref } from "vue"
import ship from "./art/icon-ship.webp"
import BonusSummary from "./BonusSummary.vue"
import { dispatch, duration, view, visiting } from "./game"

const relics = computed(() => view.value.relics)
const earned = computed(() => relics.value.from_churches + relics.value.from_faith)

const asking = ref(false)
</script>

<template>
  <section class="relics" aria-label="Relics">
    <img :src="ship" alt="" />
    <div>
      <h2>Relics</h2>
      <!-- Every line is always there, so that nothing moves. -->
      <dl>
        <dt>You have</dt>
        <dd>{{ relics.owned }}</dd>
        <dt>Churches</dt>
        <dd>+{{ relics.from_churches }}</dd>
        <dt>Faith</dt>
        <dd>+{{ relics.from_faith }}</dd>
        <dt>Next</dt>
        <dd>
          {{ relics.next_in_ticks === null ? "needs a church" : duration(relics.next_in_ticks) }}
        </dd>
      </dl>
    </div>
    <p v-if="asking" class="ask">
      End this run for {{ earned }} {{ earned === 1 ? "relic" : "relics" }}? You lose your land,
      buildings and resources.
      <span class="row">
        <button @click="dispatch({ type: 'set_sail' })">Yes, set sail</button>
        <button @click="asking = false">Not yet</button>
      </span>
    </p>
    <div v-else class="row">
      <button @click="asking = true">Set sail for +{{ earned }}</button>
      <button :aria-pressed="visiting" @click="visiting = !visiting">Shrine</button>
    </div>
    <details>
      <summary>Your bonuses</summary>
      <BonusSummary />
    </details>
  </section>
</template>
