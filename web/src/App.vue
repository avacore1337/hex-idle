<script setup lang="ts">
import DevPanel from "./DevPanel.vue"
import HexMap from "./HexMap.vue"
import ResourceTable from "./ResourceTable.vue"
import TilePanel from "./TilePanel.vue"
import { message } from "./game"
</script>

<template>
  <main>
    <HexMap />
    <div class="side">
      <ResourceTable />
      <TilePanel />
      <p class="message" role="status">{{ message }}</p>
    </div>
    <DevPanel />
  </main>
</template>
