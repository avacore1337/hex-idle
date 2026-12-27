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
/** Low on the screen there is only room above. Decided before anything is drawn. */
const above = ref(false)
watch(open, async () => {
  above.value = false
  await nextTick()
  if (!all.value || !box.value) return
  if (!byMouse.value) return box.value.scrollIntoView({ block: "nearest" })
  // The side panel scrolls by itself.
  const panel = all.value.closest(".side")?.getBoundingClientRect()
  const { bottom, height } = box.value.getBoundingClientRect()
  const roomAbove = all.value.getBoundingClientRect().top - Math.max(0, panel?.top ?? 0)
  above.value = bottom > Math.min(innerHeight, panel?.bottom ?? innerHeight) && height <= roomAbove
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
    <div v-if="open" ref="box" class="info-box" :class="{ hovered: byMouse, above }" role="tooltip">
      <slot name="box" />
    </div>
  </div>
</template>
