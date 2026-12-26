<script setup lang="ts">
import { computed, defineAsyncComponent, ref, watch } from "vue"
import AwayCard from "./AwayCard.vue"
import BonusSummary from "./BonusSummary.vue"
import DevPanel from "./DevPanel.vue"
import HexMap from "./HexMap.vue"
import RelicPanel from "./RelicPanel.vue"
import RescueCard from "./RescueCard.vue"
import ResourceTable from "./ResourceTable.vue"
import ShrineView from "./ShrineView.vue"
import ScoutCard from "./ScoutCard.vue"
import ScoutPanel from "./ScoutPanel.vue"
import TilePanel from "./TilePanel.vue"
import TutorialCard from "./TutorialCard.vue"
import WonCard from "./WonCard.vue"
import { dispatch, elsewhere, hasCheats, message, noPixi, performanceMode, plainMap, rescued, selectedScout, showWon, tutorial, view, visiting } from "./game"
import { storage } from "./storage"

// Not loaded in performance mode, because Pixi is large.
const atShrine = computed(() => view.value.ended || visiting.value)

const PixiMap = defineAsyncComponent({
  loader: () => import("./PixiMap.vue"),
  onError(error, _retry, fail) {
    console.error(error)
    noPixi("The moving map couldn't be downloaded, so performance mode is on. Reload the page to try again.")
    fail()
  },
})

const reload = () => location.reload()

const DEV_MENU_KEY = "hex-idle-dev-menu"
const showDev = ref(hasCheats && storage.getItem(DEV_MENU_KEY) !== "hidden")
watch(showDev, (show) => storage.setItem(DEV_MENU_KEY, show ? "shown" : "hidden"))
</script>

<template>
  <section v-if="elsewhere" class="elsewhere">
    <h2>The game is open in another tab</h2>
    <p>Only one tab can play at a time. This one has stopped.</p>
    <button @click="reload">Play here instead</button>
  </section>
  <main v-else :class="{ 'without-dev': !showDev, performance: plainMap }">
    <!-- A bar above everything, or on a phone parts of the page like the others. -->
    <div v-if="!view.ended" class="top">
      <ResourceTable />
      <RelicPanel />
    </div>
    <div class="stage">
      <!-- Hidden and not removed, so that it is at the same place afterwards. -->
      <HexMap v-if="plainMap" :class="{ covered: atShrine }" />
      <PixiMap v-else :class="{ covered: atShrine }" />
      <ShrineView v-if="atShrine" />
      <TutorialCard v-if="!view.ended" />
      <RescueCard v-if="rescued" />
      <WonCard v-else-if="showWon" />
      <AwayCard v-else />
    </div>
    <div class="side">
      <!-- After setting sail it is about the upgrades, and on a phone it would cover them. -->
      <TutorialCard v-if="view.ended" />
      <BonusSummary v-if="view.ended" />
      <template v-else>
        <TilePanel v-if="selectedScout === null" />
        <ScoutCard v-else />
        <ScoutPanel />
        <details class="bonuses">
          <summary><strong>Your bonuses</strong></summary>
          <BonusSummary />
        </details>
      </template>
      <p class="message" role="status">{{ message }}</p>
      <div class="row">
        <button
          class="small"
          title="A plain map without moving water and other effects. Easier on phones and batteries."
          :aria-pressed="plainMap"
          :disabled="plainMap && !performanceMode"
          @click="performanceMode = !performanceMode"
        >
          Performance mode
        </button>
        <button
          v-if="!tutorial.on"
          class="small"
          @click="dispatch({ type: 'set_tutorial', on: true })"
        >
          Show tutorial
        </button>
      </div>
    </div>
    <template v-if="hasCheats">
      <DevPanel />
      <button class="dev-menu" @click="showDev = !showDev">
        {{ showDev ? "Hide" : "Show" }} dev menu
      </button>
    </template>
  </main>
</template>
