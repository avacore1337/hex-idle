<script setup lang="ts">
import AmountList from "./AmountList.vue"
import { inspection, view } from "./game"
</script>

<template>
  <dl>
    <dt>Map</dt>
    <dd>{{ inspection.map }}, seed {{ inspection.seed }}</dd>
    <dt>Tick</dt>
    <dd>{{ view.tick }}</dd>
    <dt>Hash</dt>
    <dd>{{ inspection.state_hash }}</dd>
    <dt>Cheated</dt>
    <dd>{{ inspection.cheated ? "yes" : "no" }}</dd>
    <dt>Produced</dt>
    <dd><AmountList :amounts="inspection.total_produced" total /></dd>
    <dt>Next claim</dt>
    <dd>
      <AmountList v-if="view.claim_cost" :amounts="view.claim_cost" />
      <template v-else>nothing left</template>
    </dd>
  </dl>
</template>
