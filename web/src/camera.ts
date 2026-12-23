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

  // The fingers on the area, or the mouse: one drags, and two also zoom.
  const fingers = new Map<number, { x: number; y: number }>()
  const dragging = ref(false)

  function onDown(event: PointerEvent) {
    if (event.button > 1 || fingers.size > 1) return
    if (fingers.size === 0) dragging.value = false
    fingers.set(event.pointerId, { x: event.clientX, y: event.clientY })
  }

  function onMove(event: PointerEvent) {
    const from = fingers.get(event.pointerId)
    if (!from) return
    // The button may have been released outside the area.
    if (event.buttons === 0) return onUp(event)
    const [x, y] = [event.clientX - from.x, event.clientY - from.y]
    const other = [...fingers].find(([id]) => id !== event.pointerId)?.[1]
    if (other) return pinch(event, from, other)
    if (!dragging.value) {
      if (Math.hypot(x, y) < DRAG_FROM) return
      dragging.value = true
      area.value?.setPointerCapture(event.pointerId)
    }
    camera.x -= x / camera.zoom
    camera.y -= y / camera.zoom
    fingers.set(event.pointerId, { x: event.clientX, y: event.clientY })
  }

  /** One of two fingers moved. The point between them stays between them. */
  function pinch(event: PointerEvent, from: { x: number; y: number }, other: { x: number; y: number }) {
    const box = area.value?.getBoundingClientRect()
    if (!box) return
    const to = { x: event.clientX, y: event.clientY }
    dragging.value = true
    area.value?.setPointerCapture(event.pointerId)
    camera.x -= (to.x - from.x) / 2 / camera.zoom
    camera.y -= (to.y - from.y) / 2 / camera.zoom
    const apart = (a: { x: number; y: number }) => Math.max(1, Math.hypot(a.x - other.x, a.y - other.y))
    const x = (to.x + other.x) / 2 - box.left - box.width / 2
    const y = (to.y + other.y) / 2 - box.top - box.height / 2
    zoom(apart(to) / apart(from), x, y)
    fingers.set(event.pointerId, to)
  }

  function onUp(event: PointerEvent) {
    // Another finger may still go on.
    if (!fingers.delete(event.pointerId) || fingers.size > 0) return
    // The click event comes after this one, and must still see it.
    setTimeout(() => (dragging.value = false))
  }

  const centre = () => Object.assign(camera, start(size))
  return { area, camera, size, zoom, dragging, centre, onWheel, onDown, onMove, onUp }
}
