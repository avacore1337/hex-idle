# Map pictures

The pictures in `web/src/art` are rendered from 3D models, so the game itself only loads small images (about 180 kB in total).

**Source:** [KayKit Medieval Hexagon Pack 1.0](https://github.com/KayKit-Game-Assets/KayKit-Medieval-Hexagon-Pack-1.0) by Kay Lousberg. The license is CC0: free for any use, also commercial, without credit. The gold nuggets are our own.

**Also considered:** [Kenney's Hexagon Pack](https://opengameart.org/content/hexagon-pack-310x), also CC0. It has ready-made pictures and good mills and warehouses, but no water, grain or hills.

## Changing or adding a picture

`recipes.mjs` says which models make up each picture. Names follow the ids in `data/`:

- `base-<terrain>`: the bare tile
- `ground-<terrain>`: what stands on it when it's empty
- `site-<terrain>`: the same, but with room for a building
- `building-<id>`: goes on top of a site

The models aren't in git. Unzip the pack and copy its `Assets` and `Textures` folders to `web/art/pack`, then:

```text
cd web
node art/render.mjs             # the game's pictures
node art/render.mjs winter      # the same in summer, fall or winter, into target/art
node art/render.mjs --models    # an overview of all models, into target/art
```

A terrain or building without a picture is shown as a plain hex with its name, and fails a browser test. The camera angle is in `frame.mjs`.

## For later

The game only uses models from the free version so far. The owner has also bought Extra and Source, under the same CC0 license. Nothing below has to be used.

- **Free:** bridges, rivers, coasts, roads, windmill, watermill, market, tavern, church, towers, walls
- **Extra:** town hall, workshop, stables, shrine, docks, shipyard, watchtower, tent, carts, ships, horses, simple units, and colours for summer, fall and winter (the seasons could suit different maps)
- **Source:** the Blender file, for making our own models in the same style
