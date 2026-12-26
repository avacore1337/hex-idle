// Which models make up each picture, by terrain and building id from `data/`.
// Each part is [model, { at: [x, z], y, scale, turn, lean, roll, tint }]. x goes
// right, z towards the viewer, and a tile is 2 units wide. page.js explains the
// angles and a few more.
//
// `base-*` is the bare tile. On top of it goes either `ground-*`, or `site-*`,
// which leaves room for a building, and then `building-*`. They are separate so
// that the ring around the selected tile can lie on the ground, behind things.

import { BANKS, HEADINGS, SCOUT_HEADINGS, SCOUT_MOVES, WINDMILL } from "./frame.mjs"

/** Six walls around the tile with a small tower on each corner. `far` is how
 * far the walls are from the middle, and `tower` how large the towers are. */
const ringWall = (far, tower) =>
  Array.from({ length: 6 }, (_, side) => {
    const [out, corner] = [(side * Math.PI) / 3, ((side + 0.5) * Math.PI) / 3]
    const long = far / Math.cos(Math.PI / 6)
    return [
      [
        side === 5 ? "wall_straight_gate" : "wall_straight",
        { scale: far / Math.sqrt(3), at: [Math.cos(out) * far, -Math.sin(out) * far], turn: 60 * side + 90 },
      ],
      ["building_tower_base_blue", { scale: tower * 2, at: [Math.cos(corner) * long, -Math.sin(corner) * long] }],
    ]
  }).flat()

const grass = ["hex_grass"]
const water = ["hex_water"]

const gold = (x, y, z, scale = 0.1) => ["nugget", { at: [x, z], y, scale, turn: x * 9 }]

/** Next to something that gets cheaper. */
const coin = (at, scale = 2.6) => ["dungeon/coin", { at, y: 0.35, scale, lean: -45 }]
/** On everything about faith. Lighter wood, because the dark one can't be seen on the dark page. */
const cross = (at, scale) => ["halloween/gravemarker_A", { at, scale, lean: 15, tint: [1.9, 1.6, 1.25] }]

// Several houses, with room for what they make.
const village = [
  ["building_home_A_blue", { scale: 0.85, at: [-0.5, -0.05] }],
  ["building_home_B_blue", { scale: 0.85, at: [0.35, -0.35] }],
  ["building_home_A_blue", { scale: 0.85, at: [-0.15, 0.55] }],
]

// The shrine's island is made of seven small tiles.
const SMALL = 0.36
const tile = ([x, z], ...things) => [
  ["hex_grass", { at: [x, z], scale: SMALL }],
  ...things.map(([name, { at = [0, 0], y = 0, scale = 1, ...rest } = {}]) => [
    name,
    { ...rest, at: [x + at[0] * SMALL, z + at[1] * SMALL], y: y * SMALL, scale: scale * SMALL },
  ]),
]
const [EAST, WEST] = [[2 * SMALL, 0], [-2 * SMALL, 0]]
const [NORTH_WEST, NORTH_EAST] = [[-SMALL, -SMALL * Math.sqrt(3)], [SMALL, -SMALL * Math.sqrt(3)]]
const [SOUTH_WEST, SOUTH_EAST] = [[-SMALL, SMALL * Math.sqrt(3)], [SMALL, SMALL * Math.sqrt(3)]]
const MIDDLE = [0, 0]
const shrineTile = tile(MIDDLE, ["building_shrine_blue", { scale: 1.45 }])
const island = {
  woods: tile(WEST, ["trees_A_medium", { scale: 0.9 }]),
  rocks: tile(EAST, ["mountain_C", { scale: 0.85 }]),
  field: tile(SOUTH_EAST, ["building_grain", { scale: 0.9 }]),
  camp: tile(SOUTH_WEST, ["building_tent_blue", { scale: 1.3 }]),
  forge: tile(NORTH_EAST, ["building_blacksmith_blue", { scale: 1.2 }]),
  homes: tile(NORTH_WEST, ["building_home_A_blue", { scale: 1.3 }]),
  mill: tile(SOUTH_EAST, ["building_windmill_blue", { scale: 1.1 }]),
  market: tile(SOUTH_WEST, ["building_market_blue", { scale: 1.1 }]),
  church: tile(NORTH_WEST, ["building_church_blue", { scale: 1.3 }]),
  tower: tile(NORTH_EAST, ["building_tower_A_blue", { scale: 1.3 }]),
  mine: tile(EAST, ["building_mine_blue", { scale: 0.9 }]),
  castle: tile(MIDDLE, ["building_castle_blue", { scale: 0.75, at: [0, -0.25] }], ["building_shrine_blue", { scale: 0.9, at: [0, 0.7] }]),
}

/** A road between two mountains. `turn` is 0 for a way from west to east, and goes
 * counterclockwise. */
const pass = (turn) => {
  const out = (way, far) => {
    const angle = ((turn + way) * Math.PI) / 180
    return [Math.cos(angle) * far, -Math.sin(angle) * far]
  }
  return [
    ["shadow"],
    ["hex_road_A", { y: 0.01, turn }],
    ["mountain_B", { at: out(90, 0.58), scale: 0.5 }],
    ["mountain_C", { at: out(-90, 0.6), scale: 0.45 }],
    ["flag_blue", { at: out(35, 0.32), scale: 2.4 }],
  ]
}

// Sides are counted clockwise from the east, as in `shore` in core.
const SIDES = [0, 1, 2, 3, 4, 5]
/** The pack's river pieces, by the sides where the water goes on. */
const RIVERS = { A: "03", B: "35", C: "34", D: "135", E: "035", F: "013", G: "234", H: "0234", I: "1245", J: "0123", K: "12345" }
/** What exists on the islands, by the sides with land. A test in `crates/sim`
 * says if one is missing. */
const RIVER_BANKS = [
  "1", "2", "12", "13", "14", "15", "24", "25", "012", "024", "025", "123", "124", "125", "134", "135", "145", "245",
  "0124", "0125", "0245", "1235", "1245", "1345",
]
const BEACHES = ["01", "12", "23", "34", "45", "05"]

/** Invisible water, so that nothing below it shows. */
const sea = ["hex_water", { hidden: true }]
/** Banks without water, which lie on top of the river's or the ocean's. The tiles
 * in front are there because they hide the side of this one. */
const bank = (model, turn, land) => [
  sea,
  ...[1, 2].map((side) => [
    land.includes(side) ? "hex_grass" : "hex_water",
    { at: [side === 1 ? 1 : -1, Math.sqrt(3)], hidden: true },
  ]),
  [`${model}_waterless`, { turn }],
]
const riverBank = (shore) => {
  const land = SIDES.filter((side) => shore.includes(side))
  const open = SIDES.filter((side) => !land.includes(side))
  for (const [piece, sides] of Object.entries(RIVERS)) {
    // Turned by one side, what was open in 1 is open in 0.
    const by = SIDES.find((by) => open.length === sides.length && open.every((side) => sides.includes((side + by) % 6)))
    if (by !== undefined) return bank(`hex_river_${piece}`, 60 * by, land)
  }
  throw new Error(`there is no river piece with land at ${shore}`)
}
/** The only piece with two sides of land has them at 3 and 4. */
const beach = (shore) => {
  const land = SIDES.filter((side) => shore.includes(side))
  const by = SIDES.find((by) => land.every((side) => [3, 4].includes((side + by) % 6)))
  return bank("hex_coast_D", 60 * by, land)
}

/** The same building for each of `BANKS` in frame.mjs: `parts` gets how far it is
 * turned from the first of them, and the way to the bank. */
const onBank = (id, parts) =>
  Object.fromEntries(
    BANKS.map((side, index) => {
      const turn = 60 * (BANKS[0] - side)
      const angle = ((90 + turn) * Math.PI) / 180
      return [`building-${id}-${index}`, parts(turn, [Math.cos(angle), -Math.sin(angle)])]
    }),
  )

/** A scout, who stands still if there is no `move`. */
const rogue = (options, move = SCOUT_MOVES.idle, part = 0) => [
  "adventurers/Rogue",
  { ...options, pose: { clip: move.clip, part }, holds: move.holds },
]
const ON_FOOT = 0.4
/** On a horse that looks this way. 0 is to the right, and they go on towards the
 * viewer. */
const rider = (heading) => [
  ["horse_C", { scale: 1.1, turn: 90 - heading }],
  ["horse_saddle", { scale: 1.1, turn: 90 - heading }],
  rogue({ scale: 0.26, y: 0.24, turn: 90 - heading }, { clip: "animations/Rig_Medium_Simulation:Sit_Chair_Idle" }),
]

/** Many pictures in one, for what moves. `scoutFrame` in pictures.ts counts them
 * in the same order. */
export const sheets = {
  "sheet-scout": Object.values(SCOUT_MOVES).flatMap((move) =>
    Array.from({ length: move.headings * move.frames }, (_, index) => {
      const heading = move.from + (Math.floor(index / move.frames) * 360) / move.headings
      return [rogue({ scale: ON_FOOT, turn: 90 - heading }, move, (index % move.frames) / move.frames)]
    }),
  ),
}

export const sprites = {
  // One for each direction, like the bridge.
  "building-mountain_pass-0": pass(0),
  "building-mountain_pass-1": pass(-60),
  "building-mountain_pass-2": pass(60),
  "scout-foot": [rogue({ scale: ON_FOOT, turn: 30 })],
  ...Object.fromEntries(
    Array.from({ length: SCOUT_HEADINGS }, (_, heading) => [`scout-${heading}`, rider((heading * 360) / SCOUT_HEADINGS)]),
  ),
  "base-plains": [grass],
  "base-fields": [grass],
  "base-forest": [grass],
  "base-hills": [grass],
  "base-forested_hills": [grass],
  "base-mountain": [grass],
  "base-rich_mountain": [grass],
  "base-ruins": [grass],
  "base-river": [water],
  "base-ocean": [water],
  "base-shallows": [water],
  ...Object.fromEntries(RIVER_BANKS.map((shore) => [`bank-river-${shore}`, riverBank(shore)])),
  ...Object.fromEntries(BEACHES.map((shore) => [`bank-ocean-${shore}`, beach(shore)])),

  "ground-plains": [
    ["shadow"],
    ["tree_single_B", { at: [-0.5, -0.35], scale: 0.7 }],
    ["rock_single_B", { at: [0.45, 0.3] }],
  ],
  "ground-fields": [
    ["shadow"], ["building_grain", { scale: 0.98 }]],
  "ground-forest": [
    ["shadow"], ["trees_A_large", { scale: 0.92 }]],
  "ground-hills": [
    ["shadow"], ["hills_A", { scale: 1.05 }]],
  "ground-forested_hills": [
    ["shadow"], ["hills_C_trees", { scale: 1.05 }]],
  // Large enough to touch the next one, so that a row of them is a wall.
  "ground-mountain": [
    ["shadow"], ["mountain_A", { scale: 1.12 }]],
  "ground-rich_mountain": [
    ["shadow"],
    ["mountain_B", {}],
    gold(-0.45, 0.42, 0.42, 0.13),
    gold(0.32, 0.5, 0.5, 0.15),
    gold(-0.62, 0.1, 0.62, 0.12),
    gold(0.1, 0.12, 0.92, 0.12),
    gold(0.72, 0.12, 0.55, 0.13),
  ],
  "ground-ruins": [["shadow"], ["building_destroyed", { scale: 1.25 }]],
  "ground-river": [["shadow"]],
  "ground-ocean": [["shadow"]],
  "ground-shallows": [
    ["waterlily_A", { at: [-0.4, -0.2], scale: 3 }],
    ["waterlily_B", { at: [0.35, 0.3], scale: 3 }],
    ["waterplant_A", { at: [0.5, -0.4], scale: 2.6 }],
    ["waterplant_B", { at: [-0.55, 0.4], scale: 2.6 }],
  ],
  "site-shallows": [
    ["waterplant_A", { at: [0.65, -0.35], scale: 1.3 }],
    ["waterplant_B", { at: [-0.7, 0.3], scale: 1.3 }],
  ],

  "site-plains": [
    ["shadow"],],
  "site-fields": [
    ["shadow"],
    ["building_grain", { at: [-0.58, -0.38], scale: 0.4 }],
    ["building_grain", { at: [0.58, -0.38], scale: 0.4 }],
    ["building_grain", { at: [0, -0.7], scale: 0.4 }],
  ],
  "site-forest": [
    ["shadow"],
    ["tree_single_A", { at: [-0.72, -0.3] }],
    ["tree_single_A", { at: [-0.4, -0.65], scale: 1.1 }],
    ["tree_single_A", { at: [0, -0.85], scale: 0.9 }],
    ["tree_single_A", { at: [0.42, -0.65], scale: 1.1 }],
    ["tree_single_A", { at: [0.74, -0.25], scale: 0.9 }],
  ],
  "site-hills": [
    ["shadow"],
    ["hill_single_B", { at: [-0.5, -0.5], scale: 0.8 }],
    ["hill_single_A", { at: [0.5, -0.5], scale: 0.9 }],
  ],
  "site-forested_hills": [
    ["shadow"],
    ["hill_single_B", { at: [-0.5, -0.5], scale: 0.8 }],
    ["tree_single_A", { at: [0.25, -0.75] }],
    ["tree_single_A", { at: [0.65, -0.4] }],
  ],
  // A pass stands here, with mountains of its own.
  "site-mountain": [["shadow"]],
  "site-rich_mountain": [
    ["shadow"],
    ["mountain_A", { at: [-0.45, -0.5], scale: 0.42 }],
    ["mountain_B", { at: [0.45, -0.5], scale: 0.42 }],
    gold(-0.5, 0.12, -0.05, 0.1),
    gold(0.62, 0.1, 0.0, 0.12),
  ],

  // One for each level of the castle, from a small keep to a castle with walls.
  "building-core-1": [
    ["shadow"],
    ["building_tower_base_blue", { scale: 0.85, at: [0.1, -0.05] }],
    ["building_home_A_blue", { scale: 0.75, at: [-0.52, 0.25], turn: 20 }],
    ["flag_blue", { scale: 2, at: [0.1, -0.05], y: 0.93 }],
  ],
  "building-core-2": [
    ["shadow"],
    ["building_tower_B_blue", { scale: 0.95, at: [0.12, -0.1] }],
    ["building_home_A_blue", { scale: 0.75, at: [-0.55, 0.2], turn: 20 }],
    ["building_home_B_blue", { scale: 0.7, at: [0.62, 0.35], turn: -25 }],
  ],
  "building-core-3": [["shadow"], ["building_barracks_blue", { scale: 0.95, at: [0, -0.02] }]],
  "building-core-4": [["shadow"], ["building_castle_blue", { scale: 0.66, at: [0, 0.03] }]],
  "building-core-5": [
    ["shadow"],
    ["building_castle_blue", { scale: 0.66, at: [0, -0.02] }],
    ...ringWall(0.8, 0.12),
  ],
  "building-lumberjack": [
    ["shadow"],
    ["building_home_A_blue", { scale: 1.25, at: [-0.15, 0] }],
    ["resource_lumber", { scale: 1.2, at: [0.5, 0.3], turn: 70 }],
    ["tree_single_A_cut", { scale: 1.3, at: [0.35, -0.2] }],
    ["tree_single_A_cut", { scale: 1.3, at: [0.05, 0.6] }],
  ],
  "building-lumber_mill": [["shadow"], ["building_lumbermill_blue", { scale: 1.2, at: [0, -0.1] }]],
  "building-quarry": [
    ["shadow"],
    ["building_stage_C", { scale: 1.2, at: [-0.15, 0] }],
    ["resource_stone", { scale: 1.6, at: [0.5, 0.3], turn: 20 }],
    ["resource_stone", { scale: 1.6, at: [0.15, 0.62] }],
    ["rock_single_E", { scale: 1.5, at: [0.55, -0.15] }],
  ],
  "building-mine": [["shadow"], ["building_mine_blue", { scale: 0.88, at: [0, 0] }]],
  // The house is on the bank, and its boats are in the water.
  ...onBank("harbour", (turn, [x, z]) => [
    sea,
    ["building_shipyard_blue", { scale: 0.75, at: [0.35 * x, 0.35 * z], turn: 120 + turn }],
  ]),
  // One for each direction, see `bridgeSide` in mapTiles.ts.
  "building-bridge-0": [sea, ["building_bridge_A", { turn: 60 }]],
  "building-bridge-1": [sea, ["building_bridge_A", {}]],
  "building-bridge-2": [sea, ["building_bridge_A", { turn: -60 }]],
  "building-farm": [
    ["shadow"],
    ["building_grain", { scale: 0.72, at: [0.2, 0.25] }],
    ["building_home_A_blue", { scale: 1, at: [-0.4, -0.25] }],
  ],
  "building-windmill": [["shadow"], ["building_windmill_blue", { scale: WINDMILL.scale }]],
  // The same in parts, so that the sails can turn. The hub sticks out towards
  // the viewer, so it would look bent if it turned with the flat sails.
  "part-windmill": [["shadow"], ["building_windmill_blue", { scale: WINDMILL.scale, fan: "none" }]],
  "part-windmill-sails": [
    ["building_windmill_blue", { scale: WINDMILL.scale, y: -WINDMILL.hub.y * WINDMILL.scale, fan: "sails" }],
  ],
  "part-windmill-hub": [["building_windmill_blue", { scale: WINDMILL.scale, fan: "hub" }]],
  // The ship that sails around, looking all ways.
  ...Object.fromEntries(
    Array.from({ length: HEADINGS }, (_, heading) => [
      `ship-${heading}`,
      [["ship", { scale: 0.55, turn: 90 - (heading * 360) / HEADINGS }]],
    ]),
  ),
  // The wheel is on the other side of the house than the bank.
  ...onBank("watermill", (turn) => [sea, ["building_watermill_blue", { scale: 1.05, turn: 180 + turn }]]),
  "building-market": [["shadow"], ["building_market_blue", { scale: 1.1 }]],
  "building-smelter": [["shadow"], ["building_blacksmith_blue", { scale: 1.2 }]],
  "building-masons_yard": [["shadow"], ["building_workshop_blue", { scale: 1.05, at: [-0.1, -0.1] }], ["resources/Stone_Brick", { scale: 0.9, at: [0.55, 0.55], turn: 20 }]],
  "building-tavern": [["shadow"], ["building_tavern_blue", { scale: 1.1 }]],
  "building-town_hall": [["shadow"], ["building_townhall_blue", { scale: 1 }]],
  "building-watchtower": [["shadow"], ["building_watchtower_blue", { scale: 1.05 }]],
  "building-church": [["shadow"], ["building_church_blue", { scale: 1.15, at: [0, -0.05] }]],

  // For the panels, not the map.
  "icon-ship": [["hex_water"], ["ship", { scale: 0.75 }]],
  "icon-faith": [cross([0, 0.85], 2)],
  "icon-shrine": [grass, ["shadow"], ["building_shrine_blue", { scale: 1.2 }]],

  // The middle of the shrine, which grows with what you own there.
  "shrine-1": [["hex_grass", { scale: 0.62 }], ["building_shrine_blue", { scale: 0.85 }]],
  "shrine-2": [...shrineTile, ...island.woods, ...island.rocks],
  "shrine-3": [...shrineTile, ...island.woods, ...island.rocks, ...island.field, ...island.camp],
  "shrine-4": [...shrineTile, ...island.woods, ...island.rocks, ...island.mill, ...island.camp, ...island.forge, ...island.homes],
  "shrine-5": [...island.castle, ...island.woods, ...island.mine, ...island.mill, ...island.market, ...island.tower, ...island.church],
  // One large, faint symbol behind each section of the shrine: what it gives.
  "scene-wood": [["resources/Wood_Planks_Stack_Medium", { scale: 1.1 }]],
  "scene-stone": [["resources/Stone_Bricks_Stack_Medium", { scale: 1.1 }]],
  "scene-metal": [["resources/Iron_Bar", { scale: 3, turn: 30, tint: "#9cc4ff" }]],
  "scene-food": [["resources/Food_Apple_Red", { scale: 4.4 }]],
  "scene-storage": [["resources/Containers_Crate_Large", { scale: 1.1 }]],
  "scene-land": [["tools/map", { scale: 1.1 }]],
  "scene-scouts": [["tools/compass_base", { scale: 2.6, lean: 30, y: 0.2 }]],
  "scene-faith": [["tools/journal_open", { y: 0.4, scale: 1.8, lean: 40 }]],

  // One for each upgrade in upgrades.toml. They fill a small round space.
  "upgrade-wooded_slopes": [["hills_A", { scale: 0.8, at: [0, -0.1] }], ["tree_single_A", { at: [-0.2, 0.5], scale: 2 }], ["tools/axe", { at: [0.45, 0.6], y: 0.3, scale: 0.9, lean: 55, roll: 25 }]],
  "upgrade-forest_mill": [["trees_A_medium", { scale: 0.75, at: [-0.3, -0.3] }], ["building_lumbermill_blue", { scale: 0.95, at: [0.05, 0.2] }]],
  "upgrade-rich_quarry": [["mountain_C", { scale: 0.8, at: [0, -0.2] }], ["rock_single_E", { scale: 2.6, at: [0.35, 0.6] }]],
  "upgrade-forest_mine": [["trees_B_medium", { scale: 0.75, at: [-0.3, -0.3] }], ["building_mine_blue", { scale: 0.75, at: [0.1, 0.25] }]],
  "upgrade-hill_smelter": [["hills_A", { scale: 0.8, at: [0, -0.2] }], ["building_blacksmith_blue", { scale: 0.9, at: [0.05, 0.25] }]],
  "upgrade-field_windmill": [["building_grain", { scale: 0.75 }], ["building_windmill_blue", { scale: 0.8, at: [0.1, 0.15] }]],
  "upgrade-shallow_windmill": [["hex_water", { scale: 0.72 }], ["building_windmill_blue", { scale: 0.8, at: [0, 0.05] }]],
  "upgrade-field_warehouse": [["building_grain", { scale: 0.75 }], ["crate_A_big", { scale: 2, at: [0.35, 0.55] }]],
  "upgrade-field_market": [["building_grain", { scale: 0.75 }], ["building_market_blue", { scale: 0.85, at: [0.05, 0.2] }]],
  "upgrade-bridge": [["hex_water", {}], ["building_bridge_A", { turn: 60 }]],
  "upgrade-masons_yard": [["building_workshop_blue", { scale: 1.1 }]],
  "upgrade-tavern": [["building_tavern_blue", { scale: 1.1 }]],
  "upgrade-town_hall": [["building_townhall_blue", { scale: 1 }]],
  "upgrade-watchtower": [["building_watchtower_blue", { scale: 1.1 }]],
  "upgrade-lumber_mill": [["building_lumbermill_blue", { scale: 1.3 }]],
  "upgrade-more_timber": [["tools/axe", { at: [0.3, 0.45], scale: 1.45, lean: 55, roll: 25 }]],
  "upgrade-much_more_timber": [["trees_A_large", { scale: 0.85 }]],
  "upgrade-more_stone": [
    ["resources/Stone_Brick", { at: [0, 0.3], scale: 1.6, turn: 15 }],
    ["tools/chisel", { at: [-0.2, 0.3], y: 0.5, scale: 1.3, lean: 55, roll: 30 }],
  ],
  "upgrade-much_more_stone": [["resources/Stone_Bricks_Stack_Large", { scale: 0.9 }]],
  "upgrade-smelter": [["building_blacksmith_blue", { scale: 1.2 }]],
  "upgrade-more_metal": [["tools/pickaxe", { at: [0.15, 0.4], scale: 1.1, lean: 55, roll: 20 }]],
  "upgrade-much_more_metal": [["resources/Iron_Bars_Stack_Large", { scale: 0.9 }]],
  "upgrade-more_storage": [["resources/Containers_Crate_Medium_Wood", { scale: 0.95 }]],
  "upgrade-much_more_storage": [["resources/Containers_Pile_Large", { scale: 0.7 }]],
  "upgrade-supplies": [["resources/Wood_Planks_Stack_Medium", { scale: 0.85, at: [-0.36, -0.05] }], ["resources/Stone_Bricks_Stack_Small", { scale: 1.1, at: [0.45, 0.45] }]],
  "upgrade-free_claims": [["tools/map", { scale: 1 }]],
  "upgrade-longer_sight": [["building_tower_A_blue", { scale: 1 }]],
  "upgrade-cheaper_churches": [["building_church_blue", { scale: 1.1, at: [-0.15, -0.1] }], coin([0.45, 0.6])],
  "upgrade-more_relics": [["building_shrine_blue", { scale: 1.3 }]],

  "upgrade-cheap_lumberjacks": [["building_home_A_blue", { scale: 1.3, at: [-0.15, 0] }], coin([0.5, 0.6])],
  "upgrade-better_mills": [["tools/saw", { at: [0, 0.1], y: 0.35, scale: 1.2, lean: 55, roll: 20 }]],
  "upgrade-steady_timber": [["resources/Wood_Log_Stack", { scale: 0.75 }], ["tools/hammer", { at: [0.3, 0.5], y: 0.5, scale: 1, lean: 55, roll: 30 }]],
  "upgrade-cheap_quarries": [["building_stage_C", { scale: 1.2, at: [-0.15, 0] }], coin([0.5, 0.6])],
  "upgrade-steady_stone": [["resources/Stone_Bricks_Stack_Small", { scale: 1.3, at: [-0.1, 0] }], ["tools/mallet", { at: [0.35, 0.45], scale: 1, lean: 55, roll: -20 }]],
  "upgrade-cheap_mines": [["building_mine_blue", { scale: 0.85 }], coin([0.5, 0.6])],
  "upgrade-better_smelters": [["tools/anvil", { scale: 1.2 }]],
  "upgrade-steady_metal": [["tools/lantern", { at: [0, 0.6], scale: 1.9 }]],
  "upgrade-core_warehouse":[["building_castle_blue", { scale: 0.55, at: [0, -0.1] }], ["barrel", { scale: 2, at: [0.5, 0.6] }], ["barrel", { scale: 2, at: [0.1, 0.75] }]],
  "upgrade-cheap_warehouses": [["building_home_B_blue", { scale: 1.3, at: [-0.15, -0.1] }], coin([0.5, 0.6])],
  "upgrade-steady_storage": [["resources/Containers_Box_Large", { scale: 1.7, at: [0, 0.2] }]],
  "upgrade-mountain_warehouse": [["mountain_C", { scale: 0.8, at: [0, -0.2] }], ["crate_A_big", { scale: 2, at: [0.2, 0.6] }]],
  "upgrade-cheap_claims": [["tools/drafting_compass", { at: [0, 0], y: 0.4, scale: 2.2, lean: 55 }]],
  "upgrade-big_supplies": [["ship", { scale: 0.75 }]],
  "upgrade-sea_chart": [["hex_water"], ["hills_A", { scale: 0.5, at: [0.4, -0.45] }], ["tree_single_A", { at: [0.4, -0.35], y: 0.1, scale: 1.4 }], ["ship", { scale: 0.6, at: [-0.2, 0.25], turn: 30 }]],
  "upgrade-slope_mill": [["hills_A", { scale: 0.8 }], ["tools/saw", { at: [0.1, 0.5], y: 0.3, scale: 1.1, lean: 50 }]],
  "upgrade-forest_quarry": [["trees_A_medium", { scale: 0.75, at: [-0.2, -0.2] }], ["rock_single_E", { scale: 2.6, at: [0.35, 0.5] }]],
  "upgrade-forest_warehouse": [["trees_B_medium", { scale: 0.75, at: [-0.2, -0.2] }], ["crate_A_big", { scale: 2, at: [0.35, 0.55] }]],
  "upgrade-mountain_church": [["mountain_C", { scale: 0.75, at: [-0.15, -0.3] }], ["building_church_blue", { scale: 0.8, at: [0.1, 0.35] }]],
  "upgrade-master_mills": [["tools/saw", { at: [-0.2, 0.1], y: 0.3, scale: 1.2, lean: 50 }], ["tools/saw", { at: [0.3, 0.6], y: 0.3, scale: 1.2, lean: 50 }]],
  "upgrade-great_mills": [["building_lumbermill_blue", { scale: 0.95, at: [-0.1, -0.1] }], ["tools/saw", { at: [0.4, 0.7], y: 0.3, scale: 1, lean: 50 }]],
  "upgrade-lumber_guild": [["building_tavern_blue", { scale: 0.85, at: [-0.1, -0.1] }], ["resource_lumber", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-better_yards": [["tools/rope_bundle_A", { at: [-0.25, 0.05], scale: 1.1 }], ["resources/Stone_Brick", { scale: 1.3, at: [0.4, 0.5], turn: 20 }]],
  "upgrade-master_yards": [["building_stage_C", { scale: 1.1, at: [-0.15, -0.1] }], ["resources/Stone_Bricks_Stack_Small", { scale: 0.9, at: [0.4, 0.6] }]],
  "upgrade-great_yards": [["building_workshop_blue", { scale: 0.95, at: [-0.1, -0.1] }], ["tools/mallet", { at: [0.4, 0.65], y: 0.3, scale: 1, lean: 50 }]],
  "upgrade-stone_guild": [["building_tavern_blue", { scale: 0.85, at: [-0.1, -0.1] }], ["resource_stone", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-metal_guild": [["building_tavern_blue", { scale: 0.85, at: [-0.1, -0.1] }], ["resources/Iron_Bars", { scale: 1, at: [0.45, 0.65] }]],
  "upgrade-master_smelters": [["tools/anvil", { scale: 0.9, at: [-0.3, -0.1] }], ["tools/anvil", { scale: 0.9, at: [0.35, 0.5] }]],
  "upgrade-great_smelters": [["building_blacksmith_blue", { scale: 1, at: [-0.1, -0.1] }], ["resources/Iron_Bars_Stack_Large", { scale: 0.6, at: [0.45, 0.7] }]],
  "upgrade-core_vaults": [["building_castle_blue", { scale: 0.55, at: [-0.1, -0.2] }], ["dungeon/chest_gold", { scale: 0.6, at: [0.4, 0.7] }]],
  "upgrade-grand_vaults": [["building_castle_blue", { scale: 0.55, at: [0, -0.3] }], ["dungeon/chest_gold", { scale: 0.5, at: [-0.5, 0.5] }], ["dungeon/chest_gold", { scale: 0.5, at: [0.5, 0.85] }]],
  "upgrade-abbeys": [["building_church_blue", { scale: 1, at: [-0.2, -0.15] }], cross([0.45, 0.8], 1.6)],
  "upgrade-more_food": [["building_grain", { scale: 0.75, at: [0, 0] }], ["tools/shovel", { at: [0.4, 0.5], scale: 0.9, lean: 55, roll: -15 }]],
  "upgrade-windmill": [["building_windmill_blue", { scale: 1 }]],
  "upgrade-better_windmills": [["building_windmill_blue", { scale: 0.85, at: [-0.2, -0.2] }], ["sack", { scale: 2.2, at: [0.45, 0.6] }]],
  "upgrade-cheap_farms": [["building_grain", { scale: 0.75, at: [0, -0.1] }], coin([0.5, 0.6])],
  "upgrade-forest_farm": [["haybale", { scale: 4.2, at: [0, 0.3] }]],
  "upgrade-steady_food": [["resources/Food_Crate_Large_Apples", { scale: 1.1, at: [-0.1, 0.1] }]],
  "upgrade-watermill": [["building_watermill_blue", { scale: 1 }]],
  "upgrade-better_watermills": [["building_watermill_blue", { scale: 0.8, at: [-0.2, -0.2] }], ["bucket_water", { scale: 2.4, at: [0.45, 0.6] }]],
  "upgrade-river_watermill": [["hex_water", { scale: 0.72 }], ["building_watermill_blue", { scale: 0.8, at: [0, 0.05] }]],
  "upgrade-much_more_food": [["resources/Food_Pile_Large", { scale: 0.9, at: [0, 0.1] }]],
  "upgrade-great_windmills": [["building_windmill_blue", { scale: 0.75, at: [-0.4, -0.2] }], ["building_windmill_blue", { scale: 0.75, at: [0.4, 0.3] }]],
  "upgrade-food_guild": [["building_tavern_blue", { scale: 0.85, at: [-0.1, -0.1] }], ["haybale", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-market": [["building_market_blue", { scale: 1.05 }]],
  "upgrade-better_markets": [["dungeon/coin_stack_small", { scale: 1.8, at: [0, 0.2] }]],
  "upgrade-cheap_core": [["tools/blueprint", { scale: 1 }]],
  "upgrade-more_faith": [cross([-0.35, 0.3], 1.7), ["tools/journal_open", { at: [0.25, 0.6], y: 0.35, scale: 1.1, lean: 40 }]],
  "upgrade-hymns": [cross([-0.28, 0.3], 1.7), ["halloween/candle_triple", { scale: 1.7, at: [0.5, 0.65] }]],
  "upgrade-field_church":[["building_grain", { scale: 0.7 }], ["building_church_blue", { scale: 0.95, at: [0, 0.1] }]],
  "upgrade-much_more_faith": [["building_tower_B_blue", { scale: 0.95, at: [-0.25, -0.1] }], cross([0.45, 0.8], 1.6)],
  "upgrade-cathedrals": [["building_church_blue", { scale: 1.1, at: [-0.1, -0.2] }], coin([0.05, 0.75], 2.4), coin([0.6, 0.5], 2.4)],
  "upgrade-wood_villages": [...village, ["resource_lumber", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-stone_villages": [...village, ["resource_stone", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-metal_villages": [...village, ["resources/Iron_Bars", { scale: 0.7, at: [0.45, 0.6] }]],
  "upgrade-food_villages": [...village, ["haybale", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-storage_yards": [["resources/Containers_Crate_Medium_Wood", { scale: 0.65, at: [-0.4, -0.2] }], ["resources/Containers_Box_Large", { scale: 0.65, at: [0.45, 0] }], ["barrel", { scale: 2, at: [0, 0.65] }]],
  "upgrade-parishes": [["building_church_blue", { scale: 0.75, at: [-0.4, -0.25] }], ["building_church_blue", { scale: 0.75, at: [0.4, 0.25] }]],
  "upgrade-old_maps": [["tools/map", { scale: 0.8, at: [-0.1, -0.15] }], coin([0.5, 0.6])],
  "upgrade-standard_plans": [["tools/blueprint", { scale: 0.8, at: [-0.1, -0.15] }], ["tools/hammer", { at: [0.35, 0.5], y: 0.5, scale: 1, lean: 55, roll: 30 }]],

  // Next to amounts, so they must be clear when small.
  "icon-timber": [["resources/Wood_Planks_Stack_Medium", { scale: 1.1 }]],
  "icon-stone": [["resources/Stone_Bricks_Stack_Small", { scale: 1.5 }]],
  "icon-metal": [["resources/Iron_Bar", { scale: 3, turn: 30, tint: "#9cc4ff" }]],
  "icon-scout": [rogue({ scale: 1.2, at: [0, 0.55], turn: 25 })],

  // The way over the mountains, and scouts.
  "upgrade-mountain_pass": [["mountain_C", { scale: 0.62, at: [-0.45, -0.25] }], ["mountain_B", { scale: 0.55, at: [0.5, 0] }],["flag_blue", { at: [0, 0.55], scale: 4 }]],
  "upgrade-scouts": [rogue({ scale: 0.95, at: [0, 0.4], turn: 25 })],
  "upgrade-good_boots": [["hex_road_A", { scale: 0.72 }], rogue({ scale: 0.6, at: [0.1, 0.1], turn: 25 }, SCOUT_MOVES.walk)],
  "upgrade-sharp_spades": [["building_dirt", { scale: 0.7 }], ["tools/shovel", { at: [0.15, 0.4], y: 0.3, scale: 1.2, lean: 55, roll: -20 }]],
  "upgrade-spyglass": [["tools/magnifying_glass", { at: [0, 0.4], y: 0.3, scale: 2, lean: 40, roll: 25 }]],
  "upgrade-swimming": [["hex_water", { scale: 0.72 }], rogue({ scale: 0.8, at: [0, 0.25], y: -0.3, turn: 25 })],
  "upgrade-second_scout": [rogue({ scale: 0.72, at: [-0.35, 0.1], turn: 25 }), rogue({ scale: 0.72, at: [0.35, 0.5], turn: 25 })],
  "upgrade-large_packs": [["sack", { scale: 7, at: [-0.35, 0.1] }], ["sack", { scale: 7, at: [0.35, 0.5], turn: 30 }]],
  "upgrade-rumours": [["tools/map_rolled", { scale: 1.2, at: [-0.15, 0.1], turn: 35 }], ["building_destroyed", { scale: 0.5, at: [0.4, 0.5] }]],
  "upgrade-trails": [["hex_road_A", { scale: 0.72, turn: 60 }], ["flag_blue", { scale: 3.4, at: [0.25, 0.3] }]],
  "upgrade-climbing_gear": [["mountain_C", { scale: 0.7, at: [0, -0.25] }], ["tools/rope_bundle_B", { scale: 0.9, at: [0.2, 0.65], y: 0.1 }]],
  "upgrade-third_scout": [[-0.45, 0.45], [0, -0.05], [0.45, 0.45]].map((at) => rogue({ scale: 0.64, at, turn: 25 })),
  "upgrade-deep_digging": [["building_destroyed", { scale: 0.8, at: [0, -0.1] }], ["tools/lantern", { scale: 0.9, at: [0.45, 0.65] }]],
  "upgrade-swift_horses": [["horse_C", { scale: 3.2, turn: 55, at: [0, 0.25] }], ["horse_saddle", { scale: 3.2, turn: 55, at: [0, 0.25] }]],
  "icon-gold": [["dungeon/coin", { at: [0, 0.1], y: 0.4, scale: 5, lean: -45 }]],
  "icon-food": [["resources/Food_Apple_Red", { scale: 5 }]],
  "icon-relics": [["resources/Gem_Large", { y: 0.35, scale: 2.7, lean: 40 }]],

  "building-warehouse": [
    ["shadow"],
    ["building_home_B_blue", { scale: 1.35, at: [-0.15, -0.1] }],
    ["crate_A_big", { scale: 1.6, at: [0.5, 0.05] }],
    ["crate_A_big", { scale: 1.4, at: [0.5, 0.05], y: 0.32, turn: 25 }],
    ["crate_B_big", { scale: 1.6, at: [0.42, 0.45], turn: 15 }],
    ["barrel", { scale: 1.6, at: [-0.45, 0.6] }],
    ["barrel", { scale: 1.6, at: [-0.2, 0.68] }],
  ],
}
