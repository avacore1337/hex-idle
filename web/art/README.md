# Map pictures

The pictures in `web/src/art` are rendered from 3D models, so the game itself only loads small images (about 180 kB in total).

**Source:** [KayKit Medieval Hexagon Pack 1.0](https://github.com/KayKit-Game-Assets/KayKit-Medieval-Hexagon-Pack-1.0) by Kay Lousberg. The license is CC0: free for any use, also commercial, without credit. The gold nuggets are our own.

**Also considered:** [Kenney's Hexagon Pack](https://opengameart.org/content/hexagon-pack-310x), also CC0. It has ready-made pictures and good mills and warehouses, but no water, grain or hills.

## Changing or adding a picture

`recipes.mjs` says which models make up each picture. Names follow the ids in `data/`:

- `ground-<terrain>`: an empty tile
- `site-<terrain>`: the same terrain with room for a building
- `building-<id>`: goes on top of a site

Download the pack once, then render:

```text
git clone --depth 1 https://github.com/KayKit-Game-Assets/KayKit-Medieval-Hexagon-Pack-1.0 ~/kaykit
cd web
node art/render.mjs ~/kaykit
node art/render.mjs ~/kaykit --models    # all 102 models, into target/art
```

A terrain or building without a picture is shown as a plain hex with its name, and fails a browser test. The camera angle is in `frame.mjs`.

The pack also has bridges, rivers, coasts, a windmill, a watermill, towers and walls, for later tickets.
