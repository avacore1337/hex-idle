<script setup lang="ts">
// More about something, in a box over whatever is below, so that nothing moves.
// The mouse opens it by being there. A finger or the keyboard opens and closes it.
import { nextTick, onMounted, onUnmounted, ref, useTemplateRef, watch } from "vue"

const open = ref(false)
const all = useTemplateRef<HTMLElement>("all")
const box = useTemplateRef<HTMLElement>("box")

// A click doesn't say this in every browser.
const byMouse = ref(false)
function onEnter(event: PointerEvent) {
  byMouse.value = event.pointerType === "mouse"
  if (byMouse.value) open.value = true
}
function onLeave() {
  if (byMouse.value) open.value = false
}
function onKey() {
  byMouse.value = false
  open.value = !open.value
}
// On a phone it may open below what is in sight.
watch(open, async () => {
  await nextTick()
  if (!byMouse.value) box.value?.scrollIntoView({ block: "nearest" })
})
const onElsewhere = (event: PointerEvent) => {
  if (!all.value?.contains(event.target as Node)) open.value = false
}
onMounted(() => document.addEventListener("pointerdown", onElsewhere))
onUnmounted(() => document.removeEventListener("pointerdown", onElsewhere))
</script>

<template>
  <div
    ref="all"
    class="info"
    tabindex="0"
    @pointerenter="onEnter"
    @pointerleave="onLeave"
    @click="!byMouse && (open = !open)"
    @keydown.enter="onKey"
    @keydown.esc="open = false"
    @blur="open = false"
  >
    <slot />
    <div v-if="open" ref="box" class="info-box" :class="{ hovered: byMouse }" role="tooltip"><slot name="box" /></div>
  </div>
</template>
