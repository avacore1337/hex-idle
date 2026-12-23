// Dragging and zooming, for the map and the shrine.
import { onMounted, onUnmounted, reactive, ref, useTemplateRef } from "vue"

/** The point in the middle of the area, and how many pixels one unit is. */
export interface Camera {
  x: number
  y: number
  zoom: number
}

// Small movements are still a click.
const DRAG_FROM = 5

/** The camera only moves when the player moves it. If `start` gives a zoom of 0,
 * it is asked again once the size is known. Pass `camera` to keep it
 * for longer than the component. */
export function useCamera(
  start: (size: { width: number; height: number }) => Camera,
  [min, max]: [number, number],
  camera: Camera = reactive({ ...start({ width: 1, height: 1 }) }),
) {
  // The element with `ref="area"`.
  const area = useTemplateRef<HTMLElement | SVGSVGElement>("area")
  const size = reactive({ width: 1, height: 1 })
  const observer = new ResizeObserver(([entry]) => {
    if (!entry) return
    const { width, height } = entry.contentRect
    Object.assign(size, { width, height })
    // The first time, how large it is decides where to start.
    if (camera.zoom === 0) centre()
  })
  onMounted(() => area.value && observer.observe(area.value))
  onUnmounted(() => observer.disconnect())

  /** Zooms while keeping one point in place, given in pixels from the middle. */
  function zoom(factor: number, x = 0, y = 0) {
    const next = Math.min(max, Math.max(min, camera.zoom * factor))
    camera.x += x / camera.zoom - x / next
    camera.y += y / camera.zoom - y / next
    camera.zoom = next
  }

  function onWheel(event: WheelEvent) {
    const box = area.value?.getBoundingClientRect()
    if (!box) return
    const x = event.clientX - box.left - box.width / 2
    const y = event.clientY - box.top - box.height / 2
    // Some browsers count lines instead of pixels.
    const pixels = event.deltaMode === 0 ? event.deltaY : event.deltaY * 30
    zoom(Math.exp(-pixels / 600), x, y)
  }

  let drag: { id: number; x: number; y: number } | null = null
  const dragging = ref(false)

  function onDown(event: PointerEvent) {
    if (event.button > 1 || drag) return
    drag = { id: event.pointerId, x: event.clientX, y: event.clientY }
    dragging.value = false
  }

  function onMove(event: PointerEvent) {
    if (drag?.id !== event.pointerId) return
    // The button may have been released outside the area.
    if (event.buttons === 0) return onUp(event)
    const [x, y] = [event.clientX - drag.x, event.clientY - drag.y]
    if (!dragging.value) {
      if (Math.hypot(x, y) < DRAG_FROM) return
      dragging.value = true
      area.value?.setPointerCapture(event.pointerId)
    }
    camera.x -= x / camera.zoom
    camera.y -= y / camera.zoom
    drag = { id: drag.id, x: event.clientX, y: event.clientY }
  }

  function onUp(event: PointerEvent) {
    // Another finger doesn't end this drag.
    if (drag?.id !== event.pointerId) return
    drag = null
    // The click event comes after this one, and must still see it.
    setTimeout(() => (dragging.value = false))
  }

  const centre = () => Object.assign(camera, start(size))
  return { area, camera, size, zoom, dragging, centre, onWheel, onDown, onMove, onUp }
}
