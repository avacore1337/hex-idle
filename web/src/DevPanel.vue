<script setup lang="ts">
// Nothing here may depend on the tick: a redraw makes open dropdowns flicker.
// What changes with time belongs in DevClock and DevState.
import { reactive, ref } from "vue"
import DevClock from "./DevClock.vue"
import DevState from "./DevState.vue"
import * as game from "./game"
import { choices, dispatch, freePurchases, mapEffects, plainMap, selected, shipCalls, showPictures, speed, speeds } from "./game"
import { Game } from "../pkg/hex_wasm.js"
import type { Cheat, DevChoices } from "./types"

const dev: DevChoices = JSON.parse(Game.devChoices())
const steps = { "1 tick": 1, "1 s": 10, "1 min": 600, "1 h": 36_000, "1 day": 864_000 }

const preset = ref(dev.presets[0]?.id ?? "")
const presets = {
  "Steps of the game": dev.presets.filter(({ stage }) => stage !== null),
  "For testing": dev.presets.filter(({ stage }) => stage === null),
}
const map = ref("first")
const seed = ref("")
const newGame = () => game.newGame(map.value, seed.value === "" ? undefined : Number(seed.value))

const cheat = (cheat: Cheat) => dispatch({ type: "cheat", cheat })
const stock = reactive({ timber: "1000", stone: "1000", metal: "1000", food: "1000", gold: "1000" })
const broughtGold = ref("1000")
const building = ref("warehouse")
const level = ref(1)
const coreLevel = ref(2)
const relics = ref(10)
const sailed = ref(1)
const upgrade = ref(Object.keys(choices.upgrades)[0] ?? "")
const upgradeLevel = ref(1)
const step = ref(dev.tutorial[0]?.[0] ?? "")

const text = ref("")
const copied = ref(false)
async function show(value: string) {
  text.value = value
  try {
    await navigator.clipboard.writeText(value)
    copied.value = true
    setTimeout(() => (copied.value = false), 1500)
  } catch {
    // Not allowed in this browser. The text can still be copied by hand.
  }
}
function showCopy(of: "broken" | "sailed") {
  const copy = game.exportCopy(of)
  if (copy) void show(copy)
  else game.message.value = "There is no such copy yet."
}

const breaks = {
  "The run": { part: "run", title: "Upgrades and relics stay" },
  "The shrine": { part: "upgrades", title: "All relics come back" },
  "The whole save": { part: "save", title: "All relics come back from the lifeline" },
  "Only the lifeline": { part: "lifeline", title: "Nothing happens, and it is made again" },
  Everything: { part: "everything", title: "Nothing can be saved" },
} as const
</script>

<template>
  <aside aria-label="Dev panel">
    <h2>Dev</h2>
    <label><input v-model="showPictures" type="checkbox" /> Pictures on the map</label>
    <label v-if="!plainMap"><input v-model="mapEffects" type="checkbox" /> Effects on the map</label>
    <button v-if="!plainMap && mapEffects" title="It needs a harbour, and open water that you have seen" @click="shipCalls++">
      Send the ship out
    </button>
    <p><a href="./wiki.html" target="_blank">Wiki: all prices and numbers</a></p>

    <fieldset>
      <legend>Time: <DevClock /></legend>
      <div class="row">
        <button
          v-for="option in speeds"
          :key="option"
          :aria-pressed="speed === option"
          @click="speed = option"
        >
          {{ option === 0 ? "Pause" : `${option}×` }}
        </button>
      </div>
      <div class="row">
        <button v-for="(ticks, label) in steps" :key="label" @click="game.skip(ticks)">
          +{{ label }}
        </button>
      </div>
    </fieldset>

    <fieldset>
      <legend>Presets</legend>
      <div class="row">
        <select v-model="preset" aria-label="Preset">
          <optgroup v-for="(group, name) in presets" :key="name" :label="name">
            <option v-for="{ id } in group" :key="id">{{ id }}</option>
          </optgroup>
        </select>
        <button @click="game.startPreset(preset)">Start</button>
      </div>
      <p>{{ dev.presets.find(({ id }) => id === preset)?.description }}</p>
    </fieldset>

    <fieldset>
      <legend>New game</legend>
      <div class="row">
        <select v-model="map" aria-label="Map">
          <option v-for="(_, name) in dev.maps" :key="name">{{ name }}</option>
        </select>
        <input
          v-model.trim="seed"
          aria-label="Seed"
          inputmode="numeric"
          size="8"
          :placeholder="`seed ${dev.maps[map]}`"
        />
        <button :disabled="!/^\d{0,9}$/.test(seed)" @click="newGame">Start</button>
      </div>
    </fieldset>

    <fieldset>
      <legend>Cheats</legend>
      <label><input v-model="freePurchases" type="checkbox" /> Free purchases</label>
      <div class="row">
        <label v-for="(_, name) in stock" :key="name">
          {{ name }} <input v-model.trim="stock[name]" size="7" />
        </label>
        <button @click="cheat({ type: 'set_stock', stock: { ...stock } })">Set</button>
      </div>
      <div class="row">
        Stock to
        <button v-for="caps in ['0', '1', '2', '3']" :key="caps" @click="cheat({ type: 'fill', caps })">
          {{ caps }}× cap
        </button>
      </div>
      <div class="row">
        <button @click="cheat({ type: 'reveal_all' })">Reveal map</button>
        <button @click="cheat({ type: 'own', tile: selected })">Own {{ selected }}</button>
        <button @click="cheat({ type: 'set_sail' })">End run</button>
        <button title="Only for scouts, time passes until one brings something home" @click="cheat({ type: 'hurry_scouts' })">
          Hurry scouts
        </button>
      </div>
      <div class="row">
        <select v-model="building" aria-label="Building">
          <option v-for="(name, id) in choices.buildings" :key="id" :value="id">{{ name }}</option>
        </select>
        <label>level <input v-model.number="level" type="number" min="1" max="40" /></label>
        <button @click="cheat({ type: 'place', tile: selected, building, level })">
          Place on {{ selected }}
        </button>
      </div>
      <div class="row">
        <label>
          castle level <input v-model.number="coreLevel" type="number" min="1" />
        </label>
        <button @click="cheat({ type: 'set_core_level', level: coreLevel })">Set castle level</button>
      </div>
      <div class="row">
        <label>relics <input v-model.number="relics" type="number" min="0" /></label>
        <button @click="cheat({ type: 'set_relics', relics })">Set relics</button>
      </div>
      <div class="row">
        <label title="Decides which island the next run gets">
          runs so far <input v-model.number="sailed" type="number" min="0" />
        </label>
        <button @click="cheat({ type: 'set_sailed', runs: sailed })">Set runs</button>
      </div>
      <div class="row">
        <label>gold at the shrine <input v-model.trim="broughtGold" size="7" /></label>
        <button @click="cheat({ type: 'set_gold', gold: broughtGold })">Set gold</button>
      </div>
      <div class="row">
        <select v-model="upgrade" aria-label="Upgrade">
          <option v-for="({ name }, id) in choices.upgrades" :key="id" :value="id">{{ name }}</option>
        </select>
        <input
          v-model.number="upgradeLevel"
          aria-label="Upgrade level"
          type="number"
          min="0"
          :max="choices.upgrades[upgrade]?.max_level"
        />
        <button @click="cheat({ type: 'set_upgrade', upgrade, level: upgradeLevel })">
          Set upgrade
        </button>
      </div>
      <div class="row">
        <select v-model="step" aria-label="Tutorial step">
          <option v-for="[id, title] in dev.tutorial" :key="id" :value="id">{{ title }}</option>
        </select>
        <button @click="cheat({ type: 'jump_in_tutorial', step })">Go to step</button>
      </div>
    </fieldset>

    <fieldset>
      <legend>Saves</legend>
      <div class="row">
        <button @click="show(game.exportSave())">Save text</button>
        <button @click="show(game.exportJson())">Save JSON</button>
        <button @click="show(game.exportReplay())">Replay</button>
        <button @click="show(game.exportPreset())">Export preset</button>
        <span v-if="copied">Copied</span>
      </div>
      <textarea v-model="text" aria-label="Save or replay" rows="5" spellcheck="false" />
      <div class="row">
        <button :disabled="!text" @click="game.importSave(text)">Load save</button>
        <button :disabled="!text" @click="game.playReplay(text)">Play replay</button>
      </div>
      <div class="row">
        Kept copies
        <button title="The last save that couldn't be loaded" @click="showCopy('broken')">Broken save</button>
        <button @click="showCopy('sailed')">Last time at sea</button>
      </div>
      <div class="row">
        Break
        <button
          v-for="(what, name) in breaks"
          :key="name"
          :title="`${what.title}. Loads the page again.`"
          @click="game.breakStored(what.part)"
        >
          {{ name }}
        </button>
      </div>
      <div class="row">
        <button title="As if the shrine had changed on purpose" @click="game.refund()">Refund all upgrades</button>
      </div>
    </fieldset>

    <fieldset>
      <legend>State</legend>
      <DevState />
    </fieldset>
  </aside>
</template>
