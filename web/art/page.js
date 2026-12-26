// Runs in the browser. render.mjs calls `render` once per picture.
import * as THREE from "three"
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js"
import { clone } from "three/examples/jsm/utils/SkeletonUtils.js"
import { FRAME, PIXELS, TILT } from "./frame.mjs"

const renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true })
renderer.shadowMap.enabled = true
renderer.shadowMap.type = THREE.PCFSoftShadowMap

/** `tilt` is only given for things that are seen from another angle. */
function look({ left, right, top, bottom, tilt = TILT }) {
  renderer.setSize(Math.round((right - left) * PIXELS), Math.round((top - bottom) * PIXELS))
  const angle = (tilt * Math.PI) / 180
  const camera = new THREE.OrthographicCamera(left, right, top, bottom, 0.1, 50)
  camera.position.set(0, 20 * Math.sin(angle), 20 * Math.cos(angle))
  camera.lookAt(0, 0, 0)
  return camera
}

/** Splits the windmill, so that its sails can turn: `fan` is what to keep,
 * which is "none", the "hub" in the middle, or the "sails" around it. */
function keepFan(object, fan) {
  object.traverse((node) => {
    if (!node.isMesh) return
    const isFan = node.name.includes("_fan_")
    if (!isFan || fan === "none") {
      node.material = node.material.clone()
      // Still hides what is behind it, so that the pictures fit together.
      if (fan !== "none") node.material.colorWrite = false
      // Not the node itself, because the fan hangs on it.
      node.material.visible = !isFan && fan !== "sails"
      return
    }
    node.geometry = piecesWithin(node.geometry, 0.17, fan === "hub")
  })
}

/** The parts of a model that do, or don't, stay this close to its axis. */
function piecesWithin(geometry, distance, inside) {
  const at = geometry.getAttribute("position")
  const index = [...geometry.index.array]
  const corner = (i) => [at.getX(i), at.getY(i), at.getZ(i)].map((value) => value.toFixed(4)).join()
  // Corners at the same place belong together, and so do those of a triangle.
  const parents = new Map()
  const root = (key) => {
    while (parents.has(key)) key = parents.get(key)
    return key
  }
  for (let i = 0; i < index.length; i += 3) {
    const first = root(corner(index[i]))
    for (const other of [index[i + 1], index[i + 2]]) {
      const key = root(corner(other))
      if (key !== first) parents.set(key, first)
    }
  }
  const reach = new Map()
  for (const i of index) {
    const key = root(corner(i))
    reach.set(key, Math.max(reach.get(key) ?? 0, Math.hypot(at.getX(i), at.getY(i))))
  }
  const part = geometry.clone()
  part.setIndex(index.filter((i) => reach.get(root(corner(i))) <= distance === inside))
  return part
}

const loader = new GLTFLoader()
const loaded = new Map()
async function model(path) {
  if (!loaded.has(path)) loaded.set(path, await loader.loadAsync(`/models/${path}`))
  return loaded.get(path)
}

/** A copy of a model, also of a character with bones. */
async function copy(name, paths) {
  if (!paths[name]) throw new Error(`there is no model called ${name}`)
  return clone((await model(paths[name])).scene)
}

/** Puts a character in the position it has in an animation. `clip` is
 * "model:animation", and `part` is how far into it, from 0 to 1. */
async function strike(object, { clip, part = 0 }, paths) {
  const [from, name] = clip.split(":")
  if (!paths[from]) throw new Error(`there is no model called ${from}`)
  const { animations } = await model(paths[from])
  const animation = animations.find((one) => one.name === name)
  if (!animation) throw new Error(`${from} has no ${name}, but ${animations.map((one) => one.name).join(", ")}`)
  const mixer = new THREE.AnimationMixer(object)
  mixer.clipAction(animation).play()
  mixer.setTime(animation.duration * part)
}

function nugget({ colour = "#ffc93c", at = [0, 0], y = 0, scale = 0.1, turn = 0 }) {
  const material = new THREE.MeshStandardMaterial({ color: colour, roughness: 0.4, flatShading: true })
  const mesh = new THREE.Mesh(new THREE.OctahedronGeometry(1), material)
  mesh.position.set(at[0], y, at[1])
  mesh.scale.set(scale, scale * 1.3, scale)
  mesh.rotation.set(0.2, turn, 0.3)
  return mesh
}

/** `tint` is a colour, or three numbers that may be above 1 to make it lighter. */
function recolour(object, tint) {
  object.traverse((node) => {
    if (!node.isMesh) return
    node.material = node.material.clone()
    node.material.color.multiply(new THREE.Color(...[tint].flat()))
  })
}

/** Can't be seen, but still hides what is behind or below it, so it's drawn first. */
function hide(object) {
  object.traverse((node) => {
    if (!node.isMesh) return
    node.material = node.material.clone()
    node.material.colorWrite = false
    node.renderOrder = -1
  })
}

/** An invisible ground that only shows shadows. */
function shadow() {
  const material = new THREE.ShadowMaterial({ opacity: 0.3 })
  const mesh = new THREE.Mesh(new THREE.CircleGeometry(2 / Math.sqrt(3), 6, Math.PI / 6), material)
  mesh.rotation.x = -Math.PI / 2
  mesh.position.y = 0.01
  return mesh
}

/** `parts` is a list of [model, { at: [x, z], y, scale, turn, lean, roll, tint, fan,
 * hidden, pose, holds }]. What is `hidden` only covers what is behind it.
 * Angles are in degrees. `lean` tips something back, so that the camera sees all
 * of it, and `roll` tips it sideways. `pose` is for characters, see `strike`, and
 * `holds` is the model in their right hand. */
async function draw(parts, paths, frame) {
  const camera = look(frame)
  const scene = new THREE.Scene()
  scene.add(new THREE.HemisphereLight("#ffffff", "#7d86a8", 1.5))
  const sun = new THREE.DirectionalLight("#fff0d8", 2.0)
  sun.position.set(-4, 8, 3)
  sun.castShadow = true
  sun.shadow.mapSize.set(2048, 2048)
  Object.assign(sun.shadow.camera, { left: -2, right: 2, top: 3, bottom: -2 })
  sun.shadow.normalBias = 0.02
  scene.add(sun)

  for (const [name, options = {}] of parts) {
    let object
    if (name === "nugget") {
      object = nugget(options)
    } else if (name === "shadow") {
      object = shadow()
    } else {
      object = await copy(name, paths)
      const { at = [0, 0], y = 0, scale = 1, turn = 0, lean = 0, roll = 0, tint, fan, hidden, pose, holds } = options
      if (tint) recolour(object, tint)
      if (fan) keepFan(object, fan)
      if (hidden) hide(object)
      if (pose) await strike(object, pose, paths)
      // It is `handslot.r` in the file, but the loader leaves out dots.
      if (holds) object.getObjectByName("handslotr").add(await copy(holds, paths))
      object.position.set(at[0], y, at[1])
      object.scale.setScalar(scale)
      const radians = [-lean, turn, roll].map((degrees) => (degrees * Math.PI) / 180)
      object.rotation.set(...radians, "YXZ")
    }
    object.traverse((node) => {
      node.castShadow = name !== "shadow" && !options.hidden
      node.receiveShadow = true
    })
    scene.add(object)
  }
  renderer.render(scene, camera)
  return renderer.domElement
}

const encode = (canvas, quality = 0.92) => canvas.toDataURL("image/webp", quality).split(",")[1]

window.render = async (parts, paths, frame = FRAME) => encode(await draw(parts, paths, frame))

/** Many pictures of the same size on one, row by row. */
window.renderSheet = async (pictures, columns, paths, frame) => {
  const sheet = document.createElement("canvas")
  const context = sheet.getContext("2d")
  for (const [index, parts] of pictures.entries()) {
    const picture = await draw(parts, paths, frame)
    const { width, height } = picture
    if (index === 0) {
      sheet.width = columns * width
      sheet.height = Math.ceil(pictures.length / columns) * height
    }
    context.drawImage(picture, (index % columns) * width, Math.floor(index / columns) * height)
  }
  // Nobody sees the difference in something so small that moves.
  return encode(sheet, 0.75)
}
