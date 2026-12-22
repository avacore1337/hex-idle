<script setup lang="ts">
import BonusSummary from "./BonusSummary.vue"
import DevPanel from "./DevPanel.vue"
import HexMap from "./HexMap.vue"
import RelicPanel from "./RelicPanel.vue"
import ResourceTable from "./ResourceTable.vue"
import ShrineView from "./ShrineView.vue"
import TilePanel from "./TilePanel.vue"
import { elsewhere, message, view, visiting } from "./game"

const reload = () => location.reload()
</script>

<template>
  <section v-if="elsewhere" class="elsewhere">
    <h2>The game is open in another tab</h2>
    <p>Only one tab can play at a time. This one has stopped.</p>
    <button @click="reload">Play here instead</button>
  </section>
  <main v-else>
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
