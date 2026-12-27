<script setup lang="ts">
import { computed, defineAsyncComponent, ref, watch } from "vue"
import AwayCard from "./AwayCard.vue"
import BonusSummary from "./BonusSummary.vue"
import DevPanel from "./DevPanel.vue"
import HexMap from "./HexMap.vue"
import InfoBox from "./InfoBox.vue"
import RelicPanel from "./RelicPanel.vue"
import RescueCard from "./RescueCard.vue"
import ResourceTable from "./ResourceTable.vue"
import SettingsMenu from "./SettingsMenu.vue"
import ShrineView from "./ShrineView.vue"
import ScoutCard from "./ScoutCard.vue"
import ScoutPanel from "./ScoutPanel.vue"
import TilePanel from "./TilePanel.vue"
import TutorialCard from "./TutorialCard.vue"
import WonCard from "./WonCard.vue"
import { elsewhere, hasCheats, message, noPixi, plainMap, rescued, selectedScout, showWon, view, visiting } from "./game"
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
    <!-- A bar above the map, or on a phone parts of the page like the others. -->
    <div v-if="!view.ended" class="top">
      <ResourceTable />
      <RelicPanel />
    </div>
    <div class="corner">
      <template v-if="!view.ended">
        <button :aria-pressed="visiting" @click="visiting = !visiting">Shrine</button>
        <InfoBox class="bonuses">
          <span>Bonuses</span>
          <template #box><BonusSummary /></template>
        </InfoBox>
      </template>
      <SettingsMenu />
    </div>
    <div class="stage">
      <!-- Hidden and not removed, so that it is at the same place afterwards. -->
      <HexMap v-if="plainMap" :class="{ covered: atShrine }" />
      <PixiMap v-else :class="{ covered: atShrine }" />
      <ShrineView v-if="atShrine" />
      <!-- It is about the map, and on a phone it would cover the upgrades. -->
      <TutorialCard v-if="!atShrine" />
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
      </template>
      <p class="message" role="status">{{ message }}</p>
    </div>
    <template v-if="hasCheats">
      <DevPanel />
      <button class="dev-menu" @click="showDev = !showDev">
        {{ showDev ? "Hide" : "Show" }} dev menu
      </button>
    </template>
  </main>
</template>
