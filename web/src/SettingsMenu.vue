<script setup lang="ts">
// Settings and saves, in a box over the game. The game goes on behind it.
import { nextTick, ref, useTemplateRef } from "vue"
import {
  dispatch,
  exportSave,
  importSave,
  mapEffects,
  message,
  newGame,
  performanceMode,
  plainMap,
  readable,
  tutorial,
} from "./game"

const box = useTemplateRef("box")
const open = ref(false)
const text = ref("")
const copied = ref(false)
/** What the player is asked about, because it replaces their game. */
const asking = ref<"load" | "part" | "new" | null>(null)
const QUESTIONS = {
  load: "Load this text? It replaces the game you have now.",
  part:
    "This text comes from another version, and only a part of that game can be read. You may lose its island or " +
    "more. Load it anyway? It replaces the game you have now.",
  new: "Start all over? You lose your island, your relics and all upgrades.",
}
const problem = ref("")

async function show() {
  text.value = problem.value = ""
  copied.value = false
  asking.value = null
  open.value = true
  await nextTick()
  box.value?.showModal()
}

function askToLoad() {
  const found = readable(text.value)
  asking.value = found === "all" ? "load" : found
  problem.value = found ? "" : message.value
}

function askToStartOver() {
  asking.value = "new"
  problem.value = ""
}

async function copy() {
  text.value = exportSave()
  asking.value = null
  problem.value = ""
  try {
    await navigator.clipboard.writeText(text.value)
    copied.value = true
  } catch {
    // Not allowed in this browser. The text can still be copied by hand.
    copied.value = false
  }
}

/** The same text as `copy`, as a file. */
function download() {
  const url = URL.createObjectURL(new Blob([exportSave()], { type: "text/plain" }))
  const link = document.createElement("a")
  link.href = url
  const now = new Date()
  const two = (number: number) => String(number).padStart(2, "0")
  link.download = `hex-idle-${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}.txt`
  link.click()
  // Some browsers only start reading it after the click.
  setTimeout(() => URL.revokeObjectURL(url), 60_000)
}

function replaceGame() {
  const done = asking.value === "new" ? newGame("first") : importSave(text.value)
  asking.value = null
  if (done) box.value?.close()
  else problem.value = message.value
}
</script>

<template>
  <button class="small" @click="show">Settings</button>
  <dialog v-if="open" ref="box" class="settings" aria-label="Settings" @close="open = false">
    <h2>Settings</h2>
    <label>
      <input
        type="checkbox"
        :checked="tutorial.on"
        @change="dispatch({ type: 'set_tutorial', on: !tutorial.on })"
      />
      Tutorial
    </label>
    <label>
      <input
        type="checkbox"
        :checked="plainMap"
        :disabled="plainMap && !performanceMode"
        @change="performanceMode = !performanceMode"
      />
      Performance mode
    </label>
    <p>A plain map without moving water and other effects. Easier on phones and batteries.</p>
    <label>
      <input v-model="mapEffects" type="checkbox" :disabled="plainMap" />
      Effects on the map
    </label>

    <h2>Wiki</h2>
    <a href="./wiki.html" target="_blank">All prices and numbers</a>

    <h2>Saved game</h2>
    <p>Kept in this browser, and saved all the time. A copy as text can be loaded anywhere.</p>
    <div class="row">
      <button @click="copy">Copy save</button>
      <button @click="download">Download save</button>
      <span v-if="copied">Copied</span>
    </div>
    <textarea
      v-model="text"
      aria-label="Your game as text"
      placeholder="To load a game, paste its text here"
      rows="4"
      spellcheck="false"
      @input="((copied = false), (asking = null))"
    />
    <div class="row">
      <button :disabled="!text.trim()" @click="askToLoad">Load this text</button>
      <button @click="askToStartOver">Start all over</button>
    </div>
    <p v-if="asking" class="ask">
      {{ QUESTIONS[asking] }}
      <span class="row">
        <button class="danger" @click="replaceGame">{{ asking === "new" ? "Yes, start over" : "Yes, load it" }}</button>
        <button @click="asking = null">No</button>
      </span>
    </p>
    <p v-if="problem" class="message">{{ problem }}</p>

    <div class="row end">
      <button autofocus @click="box?.close()">Close</button>
    </div>
  </dialog>
</template>
