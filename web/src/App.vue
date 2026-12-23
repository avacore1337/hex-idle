<script setup lang="ts">
import { defineAsyncComponent, ref, watch } from "vue"
import BonusSummary from "./BonusSummary.vue"
import DevPanel from "./DevPanel.vue"
import HexMap from "./HexMap.vue"
import RelicPanel from "./RelicPanel.vue"
import ResourceTable from "./ResourceTable.vue"
import ShrineView from "./ShrineView.vue"
import TilePanel from "./TilePanel.vue"
import TutorialCard from "./TutorialCard.vue"
import { dispatch, drawWithPixi, elsewhere, message, tutorial, view, visiting } from "./game"

// Only loaded when it is used, because Pixi is large.
const PixiMap = defineAsyncComponent(() => import("./PixiMap.vue"))

const reload = () => location.reload()

const DEV_MENU_KEY = "hex-idle-dev-menu"
const showDev = ref(localStorage.getItem(DEV_MENU_KEY) !== "hidden")
watch(showDev, (show) => localStorage.setItem(DEV_MENU_KEY, show ? "shown" : "hidden"))
</script>

<template>
  <section v-if="elsewhere" class="elsewhere">
    <h2>The game is open in another tab</h2>
    <p>Only one tab can play at a time. This one has stopped.</p>
    <button @click="reload">Play here instead</button>
  </section>
  <main v-else :class="{ 'without-dev': !showDev }">
    <div class="stage">
      <PixiMap v-if="drawWithPixi" />
      <HexMap v-else />
      <ShrineView v-if="view.ended || visiting" />
      <TutorialCard />
    </div>
    <div class="side">
      <BonusSummary v-if="view.ended" />
      <template v-else>
        <ResourceTable />
        <RelicPanel />
        <TilePanel />
      </template>
      <p class="message" role="status">{{ message }}</p>
      <button
        v-if="!tutorial.on"
        class="small"
        @click="dispatch({ type: 'set_tutorial', on: true })"
      >
        Show tutorial
      </button>
    </div>
    <DevPanel />
    <button class="dev-menu" @click="showDev = !showDev">
      {{ showDev ? "Hide" : "Show" }} dev menu
    </button>
  </main>
</template>
