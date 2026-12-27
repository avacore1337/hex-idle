// Puts the KayKit models where render.mjs looks for them, and says if they are
// others than those in the pictures. See README.md in this folder.
//
//   node art/packs.mjs <folder>   from the zips in this folder, such as your downloads
//   node art/packs.mjs            only checks what is there
import { execFileSync } from "node:child_process"
import { existsSync } from "node:fs"
import { cp, mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import { list, otherModels, pack } from "./made.mjs"

const itch = "https://kaylousberg.itch.io"
/** `inside` is the folder in the zip, whatever the zip itself is called, and
 * `copy` says which of its folders go where. */
const ZIPS = {
  hexagon: {
    inside: "KayKit_Medieval_Hexagon_Pack_1.0_EXTRA",
    from: `${itch}/kaykit-medieval-hexagon`,
    copy: { "Assets/gltf": "Assets/gltf", Textures: "Textures" },
  },
  tools: {
    inside: "KayKit_RPGToolsBits_1.0_EXTRA",
    from: itch,
    copy: { "Assets/gltf": "Assets/gltf", Textures: "Textures" },
  },
  resources: {
    inside: "KayKit_ResourceBits_1.0_EXTRA",
    from: itch,
    copy: { "Assets/gltf": "Assets/gltf", Textures: "Textures" },
  },
  adventurers: {
    inside: "KayKit_Adventurers_2.0_FREE",
    from: `${itch}/kaykit-adventurers`,
    copy: { "Characters/gltf": "Assets" },
  },
  animations: {
    inside: "KayKit_Character_Animations_1.1",
    from: `${itch}/kaykit-character-animations`,
    copy: { "Animations/gltf/Rig_Medium": "Assets" },
  },
}
/** From these only a few files are needed, and GitHub has them. */
const github = "https://raw.githubusercontent.com/KayKit-Game-Assets"
const FILES = {
  halloween: {
    from: `${github}/KayKit-Halloween-Bits-1.0/6dc69bf6b2fa766a985754f35ec6a0324090e6c6/addons/kaykit_halloween_bits/Assets/gltf`,
    files: ["gravemarker_A.gltf", "gravemarker_A.bin", "candle_triple.gltf", "candle_triple.bin", "halloweenbits_texture.png"],
  },
  dungeon: {
    from: `${github}/KayKit-Dungeon-Remastered-1.0/b0ca9bd96a8072ab36a3a5464f00ed1e06a16d07/addons/kaykit_dungeon_remastered/Assets/gltf`,
    files: ["coin.gltf.glb", "coin_stack_small.gltf.glb", "chest_gold.glb"],
  },
}

const unzip = (...args) => execFileSync("unzip", args, { encoding: "utf8", maxBuffer: 1e8 })

/** The zips in a folder, by the folder inside them. */
async function zipsIn(folder) {
  const zips = {}
  for (const name of await readdir(folder)) {
    if (!/kaykit.*\.zip$/i.test(name)) continue
    const path = join(folder, name)
    try {
      zips[unzip("-Z1", path).split("/")[0]] = path
    } catch {
      console.log(`${name} can't be read, so it is skipped. Maybe it isn't fully downloaded`)
    }
  }
  return zips
}

const folder = process.argv[2]
if (folder) {
  const zips = await zipsIn(folder)
  for (const [name, { inside, from, copy }] of Object.entries(ZIPS)) {
    const zip = zips[inside]
    if (!zip) {
      const there = existsSync(join(pack, name))
      console.log(`${name}: no zip with ${inside}. ${there ? "The models from before stay" : `It is at ${from}`}`)
      continue
    }
    const temporary = await mkdtemp(join(tmpdir(), "kaykit-"))
    try {
      unzip("-qo", zip, ...Object.keys(copy).map((part) => `${inside}/${part}/*`), "-d", temporary)
      // Some folders in the zips are read-only, and couldn't be updated or removed.
      execFileSync("chmod", ["-R", "u+rwX", temporary])
      for (const [part, to] of Object.entries(copy)) {
        await cp(join(temporary, inside, part), join(pack, name, to), { recursive: true })
      }
    } finally {
      await rm(temporary, { recursive: true })
    }
    console.log(`${name}: from ${zip}`)
  }
  for (const [name, { from, files }] of Object.entries(FILES)) {
    const missing = files.filter((file) => !existsSync(join(pack, name, "Assets/gltf", file)))
    for (const file of missing) {
      const answer = await fetch(`${from}/${file}`)
      if (!answer.ok) throw new Error(`${from}/${file}: ${answer.status}`)
      const path = join(pack, name, "Assets/gltf", file)
      await mkdir(dirname(path), { recursive: true })
      await writeFile(path, Buffer.from(await answer.arrayBuffer()))
    }
    console.log(`${name}: ${missing.length ? "from GitHub" : "was there already"}`)
  }
}

const { missing, changed } = await otherModels()
if (Object.keys(missing).length) console.error(`Not all models are there:\n${list(missing)}`)
if (Object.keys(changed).length) {
  console.error(`Some models are other versions than in the pictures. \`render.mjs --new\` makes these again:\n${list(changed)}`)
}
if (Object.keys({ ...missing, ...changed }).length) {
  process.exitCode = 1
} else {
  console.log("All models are there, in the versions that the pictures were made of.")
}
