// Ending the run, which both the relics panel and the harbour offer.
import { computed, ref, watch } from "vue"
import { check, describe, shrine, view } from "./game"

export const earned = computed(() => {
  const { from_core, from_churches, from_ruins, from_scouts, from_faith } = view.value.relics
  return from_core + from_churches + from_ruins + from_scouts + from_faith
})

/** Why this run can't end yet. */
export const tooEarly = computed(() => {
  void [earned.value, shrine.value]
  const result = check({ type: "set_sail" })
  return "Err" in result ? describe(result.Err) : ""
})

/** Whether the player has to confirm now. */
export const asking = ref(false)
watch(tooEarly, (reason) => {
  if (reason) asking.value = false
})
