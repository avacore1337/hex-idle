// The files that page.js loads, for render.mjs and preview.mjs.
import { readFile } from "node:fs/promises"
import { extname, join, relative } from "node:path"
import { SUMMER, pack } from "./made.mjs"

const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".png": "image/png",
  ".gltf": "model/gltf+json",
}
const folders = { models: pack, three: join(import.meta.dirname, "../node_modules/three"), art: import.meta.dirname }

/** Tells the browser what `import "three"` means. */
export const importMap = `<script type="importmap">
  {"imports": {"three": "/three/build/three.module.js", "three/": "/three/"}}
</script>`

/** Such as `/models/tools/Assets/gltf/axe.gltf`, or `null` if there is nothing. */
export async function fileFor(pathname, texture = SUMMER) {
  try {
    const [folder, ...rest] = decodeURIComponent(pathname).slice(1).split("/")
    if (!Object.hasOwn(folders, folder)) return null
    const path = join(folders[folder], ...rest)
    if (relative(folders[folder], path).startsWith("..")) return null
    // All models share one texture, and each season has its own version of it.
    const isTexture = path.endsWith("hexagons_medieval.png")
    const body = await readFile(isTexture ? join(pack, "hexagon/Textures", texture) : path)
    return { body, type: types[extname(path)] ?? "application/octet-stream" }
  } catch {
    return null
  }
}
