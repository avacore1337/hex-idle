# Map pictures

The pictures in `web/src/art` are rendered from 3D models, so the game itself only loads small images (about 1.2 MB in total, of which the map uses 500 kB). Characters are animated in advance too, so a phone never works with 3D models.

**Sources**, all by Kay Lousberg and all CC0, so free for any use, also commercial, without credit:

| Pack | In `pack/` as | Used for |
|---|---|---|
| [Medieval Hexagon Pack 1.0](https://kaylousberg.itch.io/kaykit-medieval-hexagon) | `hexagon` | terrain, buildings, some upgrades |
| RPG Tools Bits 1.0 | `tools` | upgrades |
| Resource Bits 1.0 | `resources` | resources, relics, upgrades |
| [Halloween Bits 1.0](https://github.com/KayKit-Game-Assets/KayKit-Halloween-Bits-1.0), free version | `halloween` | the cross (`gravemarker_A`) and candles |
| [Dungeon Remastered 1.0](https://github.com/KayKit-Game-Assets/KayKit-Dungeon-Remastered-1.0), free version | `dungeon` | coins and a wooden chest |
| [Adventurers 2.0](https://kaylousberg.itch.io/kaykit-adventurers), free version | `adventurers` | the scouts (`Rogue`) |
| [Character Animations 1.1](https://kaylousberg.itch.io/kaykit-character-animations), free version | `animations` | how the scouts walk, stand, dig and ride |

The owner bought the Extra and Source versions of the first three. The gold nuggets on the map are our own.

**Colours:** the Hexagon pack comes in four colour sets. The game uses **summer**, and nothing on the map is recoloured (the owner's choice, note 65 in `FEEDBACK.md`). Only the metal bars and the cross in the panels are.

**What the symbols mean:** a coin is something that gets cheaper (and gold itself), a cross is faith, and a gem is a relic.

**Also considered:** [Kenney's Hexagon Pack](https://opengameart.org/content/hexagon-pack-310x), also CC0. It has ready-made pictures and good mills and warehouses, but no water, grain or hills.

## Changing or adding a picture

`recipes.mjs` says which models make up each picture. Names follow the ids in `data/`:

- `base-<terrain>`: the bare tile
- `bank-<terrain>-<sides>`: the banks of a river or a beach, on top of the water, by the sides that have land. 0 is in the east, and they go on clockwise. If an island has a bend without a picture, a test in `crates/sim` says which one
- `ground-<terrain>`: what stands on it when it's empty
- `site-<terrain>`: the same, but with room for a building
- `building-<id>`: goes on top of a site. The castle is `building-core-<level>`. A bridge, a harbour and a watermill have a number for the way they are turned
- `part-<name>`: pieces of a building that moves, for the normal map only
- `sheet-<name>`: whatever moves over the map, as many small pictures in one: the ship looking all ways, and everything a scout does, also on a horse. `SHIP_MOVES` and `SCOUT_MOVES` in `frame.mjs` say from how many sides, which animations and how fast
- `upgrade-<id>`: an upgrade at the shrine
- `scene-<section>`: the large, faint picture behind a section of the shrine
- `icon-<name>`: a resource, relics and other things in the panels

Models from the other packs are named with their pack, such as `tools/axe`.

**Characters:** `pose: { clip: "animations/Rig_Medium_Tools:Digging", part: 0.5 }` puts one in the middle of an animation, and `holds: "tools/shovel"` puts something in the right hand. A wrong name for an animation gives an error with the right ones. All characters from Adventurers share the same bones, so any animation in the `Rig_Medium` files fits.

**Choosing an animation:** `node art/preview.mjs` in `web/` opens a page on http://localhost:5175 that plays all of them, with any character and tool. It draws the same small pictures as `render.mjs`, as large as on the map and four times larger. Below them is the line for `SCOUT_MOVES`.

**The models aren't in git.** Download the packs as zips, without renaming or unpacking anything, and run `node art/packs.mjs <folder with the zips>` in `web/`. It puts the models into `web/art/pack`, gets the few free files of Halloween and Dungeon from GitHub, and says if a model is missing or isn't the version that the pictures were made of. Without a folder it only checks. The zips of the last two packs are kept in `art/pack/zips`.

**`made.json` remembers what each picture was made of.** `render.mjs` writes it, and it belongs in the same commit as the pictures. `verify` fails if a recipe, the camera or the light has changed without rendering again, and `--new` renders just what is outdated.

```text
cd web
node art/render.mjs             # the game's pictures
node art/render.mjs --new       # only those that don't exist yet, or whose recipe changed
node art/render.mjs --check     # says which those are
node art/render.mjs --only scout   # only those with this in their name
node art/render.mjs winter      # the same in spring, fall or winter, into target/art
node art/render.mjs --models    # an overview of all models, into target/art
```

A terrain or building without a picture is shown as a plain hex with its name, and fails a browser test. The camera angle is in `frame.mjs`.

## For later

Nothing below has to be used.

- **Hexagon, free:** bridges, rivers, coasts, roads, windmill, watermill, market, tavern, church, towers, walls
- **Hexagon, Extra:** town hall, workshop, stables, shrine, docks, shipyard, watchtower, tent, carts, ships, horses, simple units, and colours for spring, fall and winter (the seasons could suit different maps)
- **Hexagon, Source:** the Blender file, for making our own models in the same style
- **Resource Bits:** food, coins, gems, textiles and copper, for new resources such as food and gold
- **RPG Tools Bits:** anvil, fishing rod, lantern, keys, compass, magnifying glass
