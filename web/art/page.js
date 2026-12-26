// Runs in the browser. render.mjs calls `render` once per picture.
import * as THREE from "three"
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js"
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
  if (!loaded.has(path)) loaded.set(path, (await loader.loadAsync(`/models/${path}`)).scene)
  return loaded.get(path).clone()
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

/** Only the grass of a model that has something else, too. */
function recolourGrass(object, tint) {
  const { r, g, b } = new THREE.Color(tint)
  object.traverse((node) => {
    if (!node.isMesh) return
    node.material = node.material.clone()
    node.material.onBeforeCompile = (shader) => {
      shader.fragmentShader = shader.fragmentShader.replace(
        "#include <map_fragment>",
        `#include <map_fragment>
        if (diffuseColor.g > diffuseColor.r) diffuseColor.rgb *= vec3(${[r, g, b].map((part) => part.toFixed(4))});`,
      )
    }
  })
}

/** Can't be seen, but still hides what is behind or below it. */
function hide(object) {
  object.traverse((node) => {
    if (!node.isMesh) return
    node.material = node.material.clone()
    node.material.colorWrite = false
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

/** Tints are made for the spring colours, so other seasons go without.
 * `parts` is a list of [model, { at: [x, z], y, scale, turn, lean, roll, tint, grass,
 * fan, hidden }]. `grass` is a tint for the grass alone, and what is `hidden` only
 * covers what is behind it.
 * Angles are in degrees. `lean` tips something back, so that the camera sees all
 * of it, and `roll` tips it sideways. */
window.render = async (parts, paths, tinted, frame = FRAME) => {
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
      if (!paths[name]) throw new Error(`there is no model called ${name}`)
      object = await model(paths[name])
      const { at = [0, 0], y = 0, scale = 1, turn = 0, lean = 0, roll = 0, tint, grass, fan, hidden } = options
      if (tint && tinted) recolour(object, tint)
      if (grass && tinted) recolourGrass(object, grass)
      if (fan) keepFan(object, fan)
      if (hidden) hide(object)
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
  return renderer.domElement.toDataURL("image/webp", 0.92).split(",")[1]
}
