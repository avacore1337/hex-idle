<script setup lang="ts">
// More about something, in a box over whatever is below, so that nothing moves.
// The mouse opens it by being there. A finger or the keyboard opens and closes it.
import { onMounted, onUnmounted, ref, useTemplateRef } from "vue"

const open = ref(false)
const all = useTemplateRef<HTMLElement>("all")

const isMouse = (event: Event) => (event as PointerEvent).pointerType === "mouse"
const onClick = (event: MouseEvent) => {
  if (!isMouse(event)) open.value = !open.value
}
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
    @pointerenter="isMouse($event) && (open = true)"
    @pointerleave="isMouse($event) && (open = false)"
    @click="onClick"
    @keydown.enter="open = !open"
    @keydown.esc="open = false"
    @blur="open = false"
  >
    <slot />
    <div v-if="open" class="info-box" role="tooltip"><slot name="box" /></div>
  </div>
</template>
