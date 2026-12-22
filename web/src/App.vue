<script setup lang="ts">
import BonusSummary from "./BonusSummary.vue"
import DevPanel from "./DevPanel.vue"
import HexMap from "./HexMap.vue"
import RelicPanel from "./RelicPanel.vue"
import ResourceTable from "./ResourceTable.vue"
import ShrineView from "./ShrineView.vue"
import TilePanel from "./TilePanel.vue"
import { message, view, visiting } from "./game"
</script>

<template>
  <main>
    <div class="stage">
      <HexMap />
      <ShrineView v-if="view.ended || visiting" />
    </div>
    <div class="side">
      <BonusSummary v-if="view.ended" />
      <template v-else>
        <ResourceTable />
        <RelicPanel />
        <TilePanel />
      </template>
      <p class="message" role="status">{{ message }}</p>
    </div>
    <DevPanel />
  </main>
</template>
