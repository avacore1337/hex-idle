// Runs in the browser. render.mjs calls `render` once per picture.
import * as THREE from "three"
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js"
import { FRAME, PIXELS, TILT } from "./frame.mjs"

const renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true })
renderer.setSize((FRAME.right - FRAME.left) * PIXELS, (FRAME.top - FRAME.bottom) * PIXELS)
renderer.shadowMap.enabled = true
renderer.shadowMap.type = THREE.PCFSoftShadowMap

const angle = (TILT * Math.PI) / 180
const camera = new THREE.OrthographicCamera(FRAME.left, FRAME.right, FRAME.top, FRAME.bottom, 0.1, 50)
camera.position.set(0, 20 * Math.sin(angle), 20 * Math.cos(angle))
camera.lookAt(0, 0, 0)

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

function recolour(object, tint) {
  object.traverse((node) => {
    if (!node.isMesh) return
    node.material = node.material.clone()
    node.material.color.multiply(new THREE.Color(tint))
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
 * `parts` is a list of [model, { at: [x, z], y, scale, turn, lean, roll, tint }].
 * Angles are in degrees. `lean` tips something back, so that the camera sees all
 * of it, and `roll` tips it sideways. */
window.render = async (parts, paths, tinted) => {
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
      const { at = [0, 0], y = 0, scale = 1, turn = 0, lean = 0, roll = 0, tint } = options
      if (tint && tinted) recolour(object, tint)
      object.position.set(at[0], y, at[1])
      object.scale.setScalar(scale)
      const radians = [-lean, turn, roll].map((degrees) => (degrees * Math.PI) / 180)
      object.rotation.set(...radians, "YXZ")
    }
    object.traverse((node) => {
      node.castShadow = name !== "shadow"
      node.receiveShadow = true
    })
    scene.add(object)
  }
  renderer.render(scene, camera)
  return renderer.domElement.toDataURL("image/webp", 0.92).split(",")[1]
}
