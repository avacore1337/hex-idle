# A river and coast with real banks

The plan for ticket 12 (2026-12-26). The models were measured and counted, but nothing has been rendered. So how it looks is still open.

## In short

- **The pack has every river piece this river needs.** The river can stay as it is, and nothing about play has to change.
- **The river:** 8 straight tiles, 6 gentle bends, no sharp bends, and 2 mouths into the sea.
- **The coast** needs one beach piece, turned six ways. It fits 50 of the 60 sea tiles around an island. The other 10 touch land on only one side, which the pack has no piece for, so they stay plain water.
- **The main change:** a river tile will be about half grass and half water. It is still one river tile to click and claim, and scouts still don't walk on it.
- **Moving water** flows under the banks. Performance mode gets the same banks with still water.
- **About 29 small new pictures,** roughly 100 kB (an estimate).
- **Harbour, bridge and watermill** need new pictures of the same models, turned or cut off at the waterline.

## Steps

Each one can be judged by looking.

1. **One still picture,** before the game is touched: the first island's river, both mouths and some coast, next to how it looks today, with a bridge, a harbour and a watermill. *Is half grass, half water nice? Does a green bank look fine beside brown fields and grey rock?*
2. **River banks in the game,** on both maps. 7 pictures, enough where there is no shallow water beside the river. *Zoomed out on a phone, moving water, dark tiles, the ring around the selected tile.*
3. **Beaches.** 6 pictures. *The corners of the island and both mouths.*
4. **Shallow water beside the river.** 16 more river pictures, open towards the shallow tile, which keeps its picture. *The seam between the two water colours.*
5. **The edge of the fog.** `core` says which sides of a visible water tile are open, so that a piece never changes when more of the map appears. *Explore along the river: nothing may jump.*
6. **What stands on the water,** one at a time:
   - **Bridge:** the same 3 directions, with legs that end at the water. It prefers a direction with grass at both ends.
   - **Watermill on the river:** 3 pictures along the flow, with the wheel towards us.
   - **Harbour:** first look at today's picture on the new tiles. If it is wrong, turn the house towards land, up to 6 pictures.
   - **Windmill in shallow water:** a small islet below it, because its base is above the water.
7. **Finish:** tests, computer and phone, `verify`, code review, notes.

Steps 2 to 4 can be on one branch with a preview. Merge after step 5 at the earliest.

## What the owner decided (2026-12-26)

Step 1 is done, and the owner said to build it all on one branch, `river-banks`:

- Half grass, half water is fine, and so is the thin beach (question 1).
- The river banks and the grass on the beach get the colour of our other grass. The sand stays as it is in the pack (question 4).
- The harbour can still stand on the river. It is turned and a bit smaller, with its house on the bank and its boats in the water. On the coast the house is on the beach.
- The watermill stands on the bank, with its wheel towards us.

Questions 2, 3 and 5 follow the suggestion until the owner says otherwise.

**Built on the branch:** steps 2 to 6, without an islet for the windmill in shallow water. It took 30 pictures of banks and beaches and 12 of the harbour and the watermill, 230 kB together. Any island in `data/maps.toml` has all its pictures, and a test checks that. The coast's 10 plain tiles are as planned.

## Questions for the owner

| # | Question | Suggestion |
|---|---|---|
| 1 | Is a river tile that is half grass fine? | Decide from the picture in step 1. The pack has no wider river, so the alternative is today's plain water |
| 2 | Should shallow tiles get a beach too? | Not at first. Some pieces are 73% grass and wouldn't look like water |
| 3 | Plain water at the 10 sea tiles with land on one side? | Yes. A real piece would be a model of our own |
| 4 | May only the grass on the beach piece be coloured like our other grass? | Yes, if step 1 shows a difference. It changes a model, so it needs the owner's approval |
| 5 | Should play change? | No. Two ideas if wanted: farms beside the river make a little more food, or a harbour at a river mouth is cheaper |

## Technical notes

### The course
Sides as in `SIDES` in `mapTiles.ts`: 0 east, 1 south-east, 2 south-west, 3 west, 4 north-west, 5 north-east. Open sides without shallows:

| Tiles | Open | Model |
|---|---|---|
| 4,4 · 2,3 · 1,3 · 0,3 · -1,3 · -2,3 · -3,3 · -8,5 | 0,3 | `hex_river_A` |
| 3,4 | 0,4 | `hex_river_B` |
| 3,3 | 1,3 | `hex_river_B` |
| -4,3 · -6,4 | 0,2 | `hex_river_B` |
| -5,4 · -7,5 | 3,5 | `hex_river_B` |
| 5,4 (east mouth) | 0,1,3 | `hex_river_F` |
| -9,5 (west mouth) | 0,2,3 | `hex_river_E`, turned |

That is 7 pictures. With shallows, all 21 islands together needed 23 when this was counted: 013, 0134, 01345, 0135, 02, 023, 0234, 02345, 0235, 024, 0245, 025, 03, 034, 0345, 035, 04, 045, 13, 134, 135, 345, 35. **Count again** if the islands have changed since.

### Models
In `web/art/pack/hexagon/Assets/gltf/`. Open sides unturned:
- A and `A_curvy` 03, B 35, C 34 (sharp, unused), D 135, E 035, F 013, G 234, H 0234, I 1245, J 0123, K 12345, L all. With turning, this covers every set of 2 to 6 open sides. `turn: 60` moves side k to k-1.
- Each has a `_waterless` version in `tiles/rivers/waterless/`. River water in the pack is at height -0.1, and `hex_water` and coast water at -0.2. So use the `_waterless` ones over our `hex_water`, or there is a step at the mouths.
- `hex_coast_A` to `D` have 1, 2, 3 and 4 water sides, and `E` is only a sandy corner. D is 74% water, 20% sand and 7% grass, with land on sides 3 and 4.
- `building_bridge_A` crosses from side 4 to 1, and `_B` is its mirror. Its legs reach -1.0.
- `building_watermill_blue` is made for an east-west channel. Unturned, the house hides the wheel (`docs/pixi/watermill-turned.webp`).
- `building_shipyard_blue` fills nearly the whole tile and stands at height 0. `building_docks_blue` is a narrow pier, unused.

### Drawing: banks as a layer on top
- **Pixi:** a new sorted container `banks` between `water` and `lines` in `build()` in `pixiMap.ts`. The shader stays and flows underneath. This replaces the extra water pictures suggested in `docs/PIXI_ART_PLAN.md`.
- **`HexMap.vue`:** one more `<image>` after `base`, before the border.
- **`page.js`** needs a `hidden` option (`colorWrite = false`, as in `keepFan`). Each bank picture has hidden `hex_water` under it and hidden front neighbours at (±1, 1.732): `hex_grass` at closed sides and `hex_water` at open ones. Otherwise the banks' side walls cover the tile in front.
- **Names:** `bank-<sides>` and `beach-<sides>`, both in the filter of `allPictures`, with a flat frame (about ±1.1) in `frame.mjs`.
- Tint river pieces `#a9d683`. On D that would also colour the sand, hence question 4.
- No picture for a set of sides means plain water, as today.

### Who picks the piece
- **Steps 2 to 4:** `web/`, from the neighbours, like `bridgeSide`. That is drawing, not a rule. Judge it with "Reveal map".
- **Step 5:** `web/` doesn't know hidden neighbours, so a new field in `TileView` comes from the full map. It needs a new `water` flag in `terrain.toml`, with `#[serde(default)]`.
- **Trap:** `Hex::neighbours()` goes counterclockwise, and `SIDES` in `web/` clockwise.

### Tests
- All islands with "Reveal map" in performance mode: every river tile has a bank, and every ocean tile with two land sides a beach.
- The piece for given sides, and `bridgeSide` with shallows, in the style of `map-life.spec.ts`.
- The new field is right for a tile at the edge of the fog, and doesn't change when more is revealed.

### Risks
- Green banks beside brown or grey land may look patchy.
- Tiles that are half grass may look as if you could walk or build on them.
- Thin seams between tiles.
- Graphics memory: about 12 MB more, now roughly 50 MB (estimates). Battery use on a phone isn't measured.
