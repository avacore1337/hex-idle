<script setup lang="ts">
import icon from "./art/icon-shrine.webp"
import { effectLines } from "./effects"
import {
  describe,
  dispatch,
  freePurchases,
  inspection,
  shrine,
  upgradeName,
  view,
  visiting,
} from "./game"
import type { Upgrade } from "./types"

/** What to say instead of only a price. */
function note({ problem }: Upgrade): string {
  if (!problem || problem.type === "max_level" || problem.type === "run_not_ended") return ""
  if (problem.type === "not_enough_relics") return ""
  return problem.type === "locked" ? `Needs “${upgradeName(problem.upgrade)}”.` : describe(problem)
}

const canBuy = ({ problem }: Upgrade) =>
  !problem || (freePurchases.value && problem.type === "not_enough_relics")
</script>

<template>
  <section class="shrine" aria-label="Shrine">
    <header>
      <img :src="icon" alt="" />
      <div>
        <h1>Shrine</h1>
        <p>
          <strong>{{ view.relics.owned }}</strong> relics to spend.
          <template v-if="!view.ended">You can buy upgrades after setting sail.</template>
        </p>
      </div>
      <button
        v-if="view.ended"
        class="go"
        @click="dispatch({ type: 'start_run', map: inspection.map })"
      >
        Start a new run
      </button>
      <button v-else @click="visiting = false">Back to the map</button>
    </header>

    <div class="branches">
      <section v-for="(upgrades, branch) in shrine.branches" :key="branch">
        <h2>{{ branch }}</h2>
        <article
          v-for="upgrade in upgrades"
          :key="upgrade.id"
          :data-upgrade="upgrade.id"
          :class="{ locked: note(upgrade), bought: upgrade.level > 0 }"
        >
          <h3>
            {{ upgrade.name }}
            <span>{{ upgrade.level }}/{{ upgrade.max_level }}</span>
          </h3>
          <p v-for="line in effectLines(upgrade.effect)" :key="line">{{ line }}</p>
          <p v-if="note(upgrade)">{{ note(upgrade) }}</p>
          <button
            v-if="upgrade.cost !== null"
            :disabled="!canBuy(upgrade)"
            :class="{ short: upgrade.cost > view.relics.owned }"
            @click="dispatch({ type: 'buy_upgrade', upgrade: upgrade.id })"
          >
            {{ upgrade.cost }} {{ upgrade.cost === 1 ? "relic" : "relics" }}
          </button>
        </article>
      </section>
    </div>
  </section>
</template>
