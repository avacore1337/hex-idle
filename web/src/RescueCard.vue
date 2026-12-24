<script setup lang="ts">
// What happened to a game that couldn't be loaded. It stays until it is read.
import { computed, ref, watch } from "vue"
import { amount, exportCopy, importSave, readRescued, rescued } from "./game"
import ItemName from "./ItemName.vue"
import { RESOURCES } from "./types"

const card = computed(() => {
  if (!rescued.value) return null
  const { saved, stock, gold } = rescued.value
  const titles = {
    upgrades: "Your island starts over",
    relics: "Your relics are back",
    refund: "The shrine has changed",
    nothing: "Your game can't be read",
  }
  return {
    ...rescued.value,
    title: titles[saved],
    returned: saved === "relics" || saved === "refund",
    hasGold: Number(gold) > 0,
    produced: RESOURCES.filter((name) => Number(stock[name]) > 0),
    lastSail: saved === "nothing" ? exportCopy("sailed") : null,
  }
})

const text = ref("")
const copied = ref(false)
watch(rescued, () => (text.value = ""))
async function showOldSave() {
  text.value = exportCopy("broken") ?? ""
  try {
    await navigator.clipboard.writeText(text.value)
    copied.value = true
  } catch {
    // Not allowed in this browser. The text can still be copied by hand.
    copied.value = false
  }
}
</script>

<template>
  <section v-if="card" class="away rescue" aria-label="Your rescued game">
    <h2>{{ card.title }}</h2>
    <template v-if="card.saved === 'nothing'">
      <p>Nothing in it could be saved, so this is a new game. Sorry about that.</p>
      <p v-if="card.kept">Your old game is still kept as text. A later version may be able to read it.</p>
    </template>
    <template v-else>
      <p v-if="card.saved === 'upgrades'">
        The game can't read your old island any more, so there is a new one. Your upgrades and relics are still
        yours.
      </p>
      <template v-else>
        <p>
          {{ card.saved === "refund" ? "So all upgrades are open again" : "The game can't read your old upgrades" }},
          and everything they cost is yours to spend again. You now have:
        </p>
        <ul>
          <li><ItemName name="relics" /> {{ card.relics }}</li>
          <li v-if="card.hasGold"><ItemName name="gold" /> {{ amount(card.gold) }}</li>
        </ul>
      </template>
      <p v-if="!card.complete">Some of it couldn't be read, so this may be less than you had.</p>
      <template v-if="card.produced.length">
        <p>
          {{ card.at_shrine ? "Your next run starts" : "It starts" }} with everything the old island had produced:
        </p>
        <ul>
          <li v-for="name in card.produced" :key="name">
            <ItemName :name="name" /> +{{ amount(card.stock[name]) }}
          </li>
        </ul>
      </template>
      <p v-if="card.returned">
        Choose your upgrades here, and then start a new run.
        <template v-if="card.locked">
          To go back to {{ card.locked.map }}, buy “{{ card.locked.upgrade }}” again first.
        </template>
      </p>
      <p v-else-if="card.at_shrine">Start a new run when you are ready.</p>
      <p v-else>Use it to build everything up again.</p>
    </template>
    <div class="row">
      <button @click="readRescued">Continue</button>
      <button v-if="card.lastSail" @click="importSave(card.lastSail)">Go back to when you last set sail</button>
      <button v-if="card.kept" class="small" @click="showOldSave">Copy the old game as text</button>
      <span v-if="text && copied">Copied</span>
    </div>
    <textarea v-if="text" :value="text" aria-label="The old game" rows="3" readonly spellcheck="false" />
    <p v-if="card.why" class="why">Why: {{ card.why }}</p>
  </section>
</template>
