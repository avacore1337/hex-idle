// Which models make up each picture, by terrain and building id from `data/`.
// Each part is [model, { at: [x, z], y, scale, turn, lean, roll, tint }]. x goes
// right, z towards the viewer, and a tile is 2 units wide. page.js explains the
// angles.
//
// `base-*` is the bare tile. On top of it goes either `ground-*`, or `site-*`,
// which leaves room for a building, and then `building-*`. They are separate so
// that the ring around the selected tile can lie on the ground, behind things.

import { HEADINGS, SCOUT_HEADINGS, WINDMILL } from "./frame.mjs"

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

const grass = ["hex_grass", { tint: "#a9d683" }]
const soil = ["hex_grass", { tint: "#c9b070" }]
const rock = ["hex_grass", { tint: "#9aa58c" }]
const green = { tint: "#a9d683" }

const gold = (x, y, z, scale = 0.1) => ["nugget", { at: [x, z], y, scale, turn: x * 9 }]

// Several houses, with room for what they make.
const village = [
  ["building_home_A_blue", { scale: 0.85, at: [-0.5, -0.05] }],
  ["building_home_B_blue", { scale: 0.85, at: [0.35, -0.35] }],
  ["building_home_A_blue", { scale: 0.85, at: [-0.15, 0.55] }],
]

// The shrine's island is made of seven small tiles.
const SMALL = 0.36
const tile = ([x, z], ground, ...things) => [
  [ground[0], { ...ground[1], at: [x, z], scale: SMALL }],
  ...things.map(([name, { at = [0, 0], y = 0, scale = 1, ...rest } = {}]) => [
    name,
    { ...rest, at: [x + at[0] * SMALL, z + at[1] * SMALL], y: y * SMALL, scale: scale * SMALL },
  ]),
]
const [EAST, WEST] = [[2 * SMALL, 0], [-2 * SMALL, 0]]
const [NORTH_WEST, NORTH_EAST] = [[-SMALL, -SMALL * Math.sqrt(3)], [SMALL, -SMALL * Math.sqrt(3)]]
const [SOUTH_WEST, SOUTH_EAST] = [[-SMALL, SMALL * Math.sqrt(3)], [SMALL, SMALL * Math.sqrt(3)]]
const MIDDLE = [0, 0]
const shrineTile = tile(MIDDLE, grass, ["building_shrine_blue", { scale: 1.45 }])
const island = {
  woods: tile(WEST, grass, ["trees_A_medium", { scale: 0.9 }]),
  rocks: tile(EAST, rock, ["mountain_C", { scale: 0.85 }]),
  field: tile(SOUTH_EAST, soil, ["building_grain", { scale: 0.9 }]),
  camp: tile(SOUTH_WEST, grass, ["building_tent_blue", { scale: 1.3 }]),
  forge: tile(NORTH_EAST, rock, ["building_blacksmith_blue", { scale: 1.2 }]),
  homes: tile(NORTH_WEST, grass, ["building_home_A_blue", { scale: 1.3 }]),
  mill: tile(SOUTH_EAST, soil, ["building_windmill_blue", { scale: 1.1 }]),
  market: tile(SOUTH_WEST, grass, ["building_market_blue", { scale: 1.1 }]),
  church: tile(NORTH_WEST, grass, ["building_church_blue", { scale: 1.3 }]),
  tower: tile(NORTH_EAST, rock, ["building_tower_A_blue", { scale: 1.3 }]),
  mine: tile(EAST, rock, ["building_mine_blue", { scale: 0.9 }]),
  castle: tile(MIDDLE, grass, ["building_castle_blue", { scale: 0.75, at: [0, -0.25] }], ["building_shrine_blue", { scale: 0.9, at: [0, 0.7] }]),
}

const snow = { tint: "#e9f1fb" }

/** A road between two peaks. `turn` is 0 for a way from west to east, and goes
 * counterclockwise. */
const pass = (turn) => {
  const out = (way, far) => {
    const angle = ((turn + way) * Math.PI) / 180
    return [Math.cos(angle) * far, -Math.sin(angle) * far]
  }
  return [
    ["shadow"],
    ["hex_road_A", { y: 0.01, turn, tint: "#b4bdc8" }],
    ["mountain_B", { at: out(90, 0.58), scale: 0.5, ...snow }],
    ["mountain_C", { at: out(-90, 0.6), scale: 0.45, ...snow }],
    ["flag_blue", { at: out(35, 0.32), scale: 2.4 }],
  ]
}

/** On foot, or on a horse that looks this way. 0 is to the right, and they go on
 * towards the viewer. */
const person = [["unit_blue_full", { scale: 2.1 }], ["sack", { at: [-0.16, -0.05], scale: 1.6 }]]
const rider = (heading) => [
  ["horse_C", { scale: 1.1, turn: 90 - heading }],
  ["horse_saddle", { scale: 1.1, turn: 90 - heading }],
  ["unit_blue_full", { scale: 1.5, y: 0.22 }],
]

export const sprites = {
  "base-high_peaks": [["hex_grass", { tint: "#b4bdc8" }]],
  "ground-high_peaks": [
    ["shadow"],
    ["mountain_A", { scale: 1.05, at: [0, 0.02], ...snow }],
    ["mountain_C", { scale: 0.7, at: [0.05, -0.05], y: 0.75, ...snow }],
    ["cloud_big", { scale: 0.55, at: [0.3, 0.35], y: 1.05 }],
    ["cloud_small", { scale: 0.6, at: [-0.5, 0.2], y: 0.95 }],
  ],
  // A pass stands here, with peaks of its own.
  "site-high_peaks": [["shadow"]],
  // One for each direction, like the bridge.
  "building-mountain_pass-0": pass(0),
  "building-mountain_pass-1": pass(-60),
  "building-mountain_pass-2": pass(60),
  "base-small_ruins": [grass],
  "ground-small_ruins": [
    ["shadow"],
    ["building_destroyed", { scale: 0.75, at: [-0.1, -0.1] }],
    ["rock_single_E", { scale: 1.4, at: [0.6, 0.35] }],
    ["tree_single_A", { at: [-0.65, 0.25], scale: 1.1 }],
  ],
  "base-old_town": [grass],
  "ground-old_town": [
    ["shadow"],
    ["building_destroyed", { scale: 0.75, at: [-0.4, -0.3] }],
    ["building_destroyed", { scale: 0.7, at: [0.42, -0.2], turn: 130 }],
    ["building_destroyed", { scale: 0.65, at: [0.05, 0.5], turn: 240 }],
  ],
  "base-temple": [rock],
  "ground-temple": [
    ["shadow"],
    ["building_shrine_yellow", { scale: 1.35, at: [0, -0.05] }],
    ["tools/torch_burnt", { at: [-0.62, 0.3], scale: 0.7 }],
    ["tools/torch_burnt", { at: [0.62, 0.3], scale: 0.7 }],
  ],
  "scout-foot": person,
  ...Object.fromEntries(
    Array.from({ length: SCOUT_HEADINGS }, (_, heading) => [`scout-${heading}`, rider((heading * 360) / SCOUT_HEADINGS)]),
  ),
  "base-plains": [grass],
  "base-fields": [soil],
  "base-forest": [grass],
  "base-hills": [soil],
  "base-forested_hills": [grass],
  "base-mountain": [rock],
  "base-rich_mountain": [rock],
  "base-ruins": [grass],
  "base-river": [["hex_water", {}]],
  "base-ocean": [["hex_water", { tint: "#8fb4e8" }]],
  "base-shallows": [["hex_water", { tint: "#d8fff0" }]],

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
    ["shadow"], ["hills_A", { scale: 1.05, tint: "#e8c890" }]],
  "ground-forested_hills": [
    ["shadow"], ["hills_C_trees", { scale: 1.05, ...green }]],
  "ground-mountain": [
    ["shadow"], ["mountain_A", {}]],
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
    ["hill_single_B", { at: [-0.5, -0.5], scale: 0.8, tint: "#e8c890" }],
    ["hill_single_A", { at: [0.5, -0.5], scale: 0.9, tint: "#e8c890" }],
  ],
  "site-forested_hills": [
    ["shadow"],
    ["hill_single_B", { at: [-0.5, -0.5], scale: 0.8, ...green }],
    ["tree_single_A", { at: [0.25, -0.75] }],
    ["tree_single_A", { at: [0.65, -0.4] }],
  ],
  "site-mountain": [
    ["shadow"],
    ["mountain_A", { at: [-0.45, -0.5], scale: 0.42 }],
    ["mountain_B", { at: [0.45, -0.5], scale: 0.42 }],
  ],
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
  "building-harbour": [["building_shipyard_blue", { scale: 0.95, at: [-0.1, -0.1] }], ["boat", { at: [0.6, 0.55], scale: 1.4, turn: 60 }]],
  // One for each direction, see `bridgeSide` in mapTiles.ts.
  "building-bridge-0": [["building_bridge_A", { turn: 60 }]],
  "building-bridge-1": [["building_bridge_A", {}]],
  "building-bridge-2": [["building_bridge_A", { turn: -60 }]],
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
  "building-watermill": [["building_watermill_blue", { scale: 1.05 }]],
  "building-market": [["shadow"], ["building_market_blue", { scale: 1.1 }]],
  "building-smelter": [["shadow"], ["building_blacksmith_blue", { scale: 1.2 }]],
  "building-masons_yard": [["shadow"], ["building_workshop_blue", { scale: 1.05, at: [-0.1, -0.1] }], ["resources/Stone_Brick", { scale: 0.9, at: [0.55, 0.55], turn: 20 }]],
  "building-tavern": [["shadow"], ["building_tavern_blue", { scale: 1.1 }]],
  "building-town_hall": [["shadow"], ["building_townhall_blue", { scale: 1 }]],
  "building-watchtower": [["shadow"], ["building_watchtower_blue", { scale: 1.05 }]],
  "building-church": [["shadow"], ["building_church_blue", { scale: 1.15, at: [0, -0.05] }]],

  // For the panels, not the map.
  "icon-ship": [["hex_water"], ["ship", { scale: 0.75 }]],
  "icon-faith": [["building_church_blue", { scale: 1.5, at: [0, 0.1] }]],
  "icon-shrine": [["hex_grass", green], ["shadow"], ["building_shrine_blue", { scale: 1.2 }]],

  // The middle of the shrine, which grows with what you own there.
  "shrine-1": [["hex_grass", { ...green, scale: 0.62 }], ["building_shrine_blue", { scale: 0.85 }]],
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
  "upgrade-field_mill": [["building_grain", { scale: 0.75 }], ["building_lumbermill_blue", { scale: 0.95, at: [0.05, 0.2] }]],
  "upgrade-rich_quarry": [["mountain_C", { scale: 0.8, at: [0, -0.2] }], ["rock_single_E", { scale: 2.6, at: [0.35, 0.6] }]],
  "upgrade-forest_mine": [["trees_B_medium", { scale: 0.75, at: [-0.3, -0.3] }], ["building_mine_blue", { scale: 0.75, at: [0.1, 0.25] }]],
  "upgrade-hill_smelter": [["hills_A", { scale: 0.8, at: [0, -0.2] }], ["building_blacksmith_blue", { scale: 0.9, at: [0.05, 0.25] }]],
  "upgrade-field_windmill": [["building_grain", { scale: 0.75 }], ["building_windmill_blue", { scale: 0.8, at: [0.1, 0.15] }]],
  "upgrade-hill_windmill": [["hills_B", { scale: 0.8, at: [0, -0.1] }], ["building_windmill_blue", { scale: 0.8, at: [0.1, 0.15] }]],
  "upgrade-field_warehouse": [["building_grain", { scale: 0.75 }], ["crate_A_big", { scale: 2, at: [0.35, 0.55] }]],
  "upgrade-mountain_warehouse": [["mountain_A", { scale: 0.75, at: [0, -0.2] }], ["crate_A_big", { scale: 2, at: [0.35, 0.65] }]],
  "upgrade-field_market": [["building_grain", { scale: 0.75 }], ["building_market_blue", { scale: 0.85, at: [0.05, 0.2] }]],
  "upgrade-bridge": [["hex_water", {}], ["building_bridge_A", { turn: 60 }]],
  "upgrade-masons_yard": [["building_workshop_blue", { scale: 1.1 }]],
  "upgrade-tavern": [["building_tavern_blue", { scale: 1.1 }]],
  "upgrade-town_hall": [["building_townhall_blue", { scale: 1 }]],
  "upgrade-watchtower": [["building_watchtower_blue", { scale: 1.1 }]],
  "upgrade-lumber_mill": [["building_lumbermill_blue", { scale: 1.3 }]],
  "upgrade-more_timber": [["tools/axe", { at: [0.3, 0.45], scale: 1.45, lean: 55, roll: 25 }]],
  "upgrade-tree_planting": [
    ["tree_single_A", { at: [-0.35, 0.1], scale: 1.8 }],
    ["tools/shovel", { at: [0.4, 0.1], scale: 0.9, lean: 55, roll: -15 }],
  ],
  "upgrade-much_more_timber": [["trees_A_large", { scale: 0.85 }]],
  "upgrade-more_stone": [
    ["resources/Stone_Brick", { at: [0, 0.3], scale: 1.6, turn: 15 }],
    ["tools/chisel", { at: [-0.2, 0.3], y: 0.5, scale: 1.3, lean: 55, roll: 30 }],
  ],
  "upgrade-mountain_quarry": [["mountain_A", { scale: 0.85 }]],
  "upgrade-much_more_stone": [["resources/Stone_Bricks_Stack_Large", { scale: 0.9 }]],
  "upgrade-smelter": [["building_blacksmith_blue", { scale: 1.2 }]],
  "upgrade-more_metal": [["tools/pickaxe", { at: [0.15, 0.4], scale: 1.1, lean: 55, roll: 20 }]],
  "upgrade-much_more_metal": [["resources/Iron_Bars_Stack_Large", { scale: 0.9 }]],
  "upgrade-more_storage": [["resources/Containers_Crate_Medium_Wood", { scale: 0.95 }]],
  "upgrade-much_more_storage": [["resources/Containers_Pile_Large", { scale: 0.7 }]],
  "upgrade-supplies": [["resources/Food_Crate_Large_Apples", { scale: 1.4 }]],
  "upgrade-free_claims": [["tools/map", { scale: 1 }]],
  "upgrade-longer_sight": [["building_tower_A_blue", { scale: 1 }]],
  "upgrade-cheaper_churches": [["building_church_blue", { scale: 1.2 }]],
  "upgrade-more_relics": [["building_shrine_blue", { scale: 1.3 }]],

  "upgrade-cheap_lumberjacks": [["building_home_A_blue", { scale: 1.3, at: [-0.15, 0] }], ["resources/Gold_Bars", { at: [0.5, 0.5], scale: 0.9 }]],
  "upgrade-better_mills": [["tools/saw", { at: [0, 0.1], y: 0.35, scale: 1.2, lean: 55, roll: 20 }]],
  "upgrade-hedgerows": [["building_grain", { scale: 0.7 }], ["tree_single_A", { at: [0, 0.2], scale: 1.5 }]],
  "upgrade-steady_timber": [["resources/Wood_Log_Stack", { scale: 0.75 }], ["tools/hammer", { at: [0.3, 0.5], y: 0.5, scale: 1, lean: 55, roll: 30 }]],
  "upgrade-cheap_quarries": [["building_stage_C", { scale: 1.2, at: [-0.15, 0] }], ["resources/Gold_Bars", { at: [0.5, 0.5], scale: 0.9 }]],
  "upgrade-steady_stone": [["resources/Stone_Bricks_Stack_Small", { scale: 1.3, at: [-0.1, 0] }], ["tools/mallet", { at: [0.35, 0.45], scale: 1, lean: 55, roll: -20 }]],
  "upgrade-field_quarry": [["building_grain", { scale: 0.7 }], ["resource_stone", { scale: 2.4, at: [0, 0.2] }]],
  "upgrade-gravel_pits": [["rock_single_B", { scale: 2.4, at: [-0.3, 0] }], ["rock_single_E", { scale: 2.6, at: [0.35, 0.3] }]],
  "upgrade-cheap_mines": [["building_mine_blue", { scale: 0.85 }], ["resources/Gold_Bars", { at: [0.5, 0.6], scale: 0.9 }]],
  "upgrade-better_smelters": [["tools/anvil", { scale: 1.2 }]],
  "upgrade-mountain_mine": [["mountain_B", { scale: 0.85 }]],
  "upgrade-steady_metal": [["tools/lantern", { at: [0, 0.4], scale: 1.2 }]],
  "upgrade-core_warehouse":[["building_castle_blue", { scale: 0.55, at: [0, -0.1] }], ["barrel", { scale: 2, at: [0.5, 0.6] }], ["barrel", { scale: 2, at: [0.1, 0.75] }]],
  "upgrade-cheap_warehouses": [["building_home_B_blue", { scale: 1.3, at: [-0.15, -0.1] }], ["resources/Gold_Bars", { at: [0.5, 0.5], scale: 0.9 }]],
  "upgrade-steady_storage": [["resources/Containers_Box_Large", { scale: 1 }]],
  "upgrade-hill_warehouse": [["hills_A", { scale: 0.8, tint: "#e8c890" }], ["crate_A_big", { scale: 2, at: [0.2, 0.6] }]],
  "upgrade-cheap_claims": [["tools/drafting_compass", { at: [0, 0], y: 0.4, scale: 2.2, lean: 55 }]],
  "upgrade-big_supplies": [["ship", { scale: 0.75 }]],
  "upgrade-sea_chart": [["hex_water"], ["hills_A", { scale: 0.5, at: [0.4, -0.45] }], ["tree_single_A", { at: [0.4, -0.35], y: 0.1, scale: 1.4 }], ["ship", { scale: 0.6, at: [-0.2, 0.25], turn: 30 }]],
  "upgrade-hill_mill": [["hills_A", { scale: 0.8 }], ["tools/saw", { at: [0.1, 0.5], y: 0.3, scale: 1.1, lean: 50 }]],
  "upgrade-forest_quarry": [["trees_A_medium", { scale: 0.75, at: [-0.2, -0.2] }], ["rock_single_E", { scale: 2.6, at: [0.35, 0.5] }]],
  "upgrade-mountain_smelter": [["mountain_C", { scale: 0.8, at: [0, -0.2] }], ["tools/anvil", { at: [0.3, 0.6], scale: 0.8 }]],
  "upgrade-forest_warehouse": [["trees_B_medium", { scale: 0.75, at: [-0.2, -0.2] }], ["crate_A_big", { scale: 2, at: [0.35, 0.55] }]],
  "upgrade-hill_church": [["hills_B", { scale: 0.8 }], ["building_church_blue", { scale: 0.85, at: [0, 0.1], y: 0.2 }]],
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
  "upgrade-core_vaults": [["resources/Gems_Chest", { scale: 1.5, at: [0, 0.2] }]],
  "upgrade-grand_vaults": [["building_castle_blue", { scale: 0.55, at: [-0.1, -0.2] }], ["resources/Gems_Chest", { scale: 1.1, at: [0.35, 0.7] }]],
  "upgrade-abbeys": [["building_church_blue", { scale: 0.85, at: [-0.2, -0.1] }], ["building_well_blue", { scale: 0.8, at: [0.5, 0.6] }]],
  "upgrade-more_food": [["building_grain", { scale: 0.75, at: [0, 0] }], ["tools/shovel", { at: [0.4, 0.5], scale: 0.9, lean: 55, roll: -15 }]],
  "upgrade-windmill": [["building_windmill_blue", { scale: 1 }]],
  "upgrade-better_windmills": [["building_windmill_blue", { scale: 0.85, at: [-0.2, -0.2] }], ["sack", { scale: 2.2, at: [0.45, 0.6] }]],
  "upgrade-cheap_farms": [["building_grain", { scale: 0.75, at: [0, -0.1] }], ["resources/Gold_Bars", { at: [0.5, 0.6], scale: 0.9 }]],
  "upgrade-plains_farm": [["haybale", { scale: 2.6, at: [0, 0.2] }]],
  "upgrade-steady_food": [["resources/Food_Crate_Large_Apples", { scale: 1.1, at: [-0.1, 0.1] }]],
  "upgrade-watermill": [["building_watermill_blue", { scale: 1 }]],
  "upgrade-better_watermills": [["building_watermill_blue", { scale: 0.8, at: [-0.2, -0.2] }], ["bucket_water", { scale: 2.4, at: [0.45, 0.6] }]],
  "upgrade-hill_farm": [["hills_A", { scale: 0.8 }], ["building_grain", { scale: 0.45, at: [0.2, 0.5] }]],
  "upgrade-much_more_food": [["resources/Food_Pile_Large", { scale: 0.9, at: [0, 0.1] }]],
  "upgrade-great_windmills": [["building_windmill_blue", { scale: 0.75, at: [-0.4, -0.2] }], ["building_windmill_blue", { scale: 0.75, at: [0.4, 0.3] }]],
  "upgrade-food_guild": [["building_tavern_blue", { scale: 0.85, at: [-0.1, -0.1] }], ["haybale", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-market": [["building_market_blue", { scale: 1.05 }]],
  "upgrade-better_markets": [["resources/Money_Coins_Stack_Medium", { scale: 2, at: [0, 0.2] }]],
  "upgrade-cheap_core": [["tools/blueprint", { scale: 1 }]],
  "upgrade-more_faith": [["tools/journal_open", { at: [0, 0], y: 0.4, scale: 1.4, lean: 40 }]],
  "upgrade-field_church": [["building_grain", { scale: 0.7 }], ["building_church_blue", { scale: 0.95, at: [0, 0.1] }]],
  "upgrade-much_more_faith": [["building_tower_B_blue", { scale: 1 }]],
  "upgrade-cathedrals": [["building_church_blue", { scale: 1.1, at: [0, -0.1] }], ["resources/Gem_Large", { at: [0.5, 0.6], scale: 1.4, lean: 40 }]],
  "upgrade-wood_villages": [...village, ["resource_lumber", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-stone_villages": [...village, ["resource_stone", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-metal_villages": [...village, ["resources/Iron_Bars", { scale: 0.7, at: [0.45, 0.6] }]],
  "upgrade-food_villages": [...village, ["haybale", { scale: 1.6, at: [0.45, 0.65] }]],
  "upgrade-storage_yards": [["resources/Containers_Crate_Medium_Wood", { scale: 0.65, at: [-0.4, -0.2] }], ["resources/Containers_Box_Large", { scale: 0.65, at: [0.45, 0] }], ["barrel", { scale: 2, at: [0, 0.65] }]],
  "upgrade-parishes": [["building_church_blue", { scale: 0.75, at: [-0.4, -0.25] }], ["building_church_blue", { scale: 0.75, at: [0.4, 0.25] }]],
  "upgrade-old_maps": [["tools/map", { scale: 0.8, at: [-0.1, -0.15] }], ["resources/Gold_Bars", { at: [0.5, 0.55], scale: 0.9 }]],
  "upgrade-standard_plans": [["tools/blueprint", { scale: 0.8, at: [-0.1, -0.15] }], ["tools/hammer", { at: [0.35, 0.5], y: 0.5, scale: 1, lean: 55, roll: 30 }]],

  // Next to amounts, so they must be clear when small.
  "icon-timber": [["resources/Wood_Planks_Stack_Medium", { scale: 1.1 }]],
  "icon-stone": [["resources/Stone_Bricks_Stack_Small", { scale: 1.5 }]],
  "icon-metal": [["resources/Iron_Bar", { scale: 3, turn: 30, tint: "#9cc4ff" }]],
  "icon-scout": [["unit_blue_full", { scale: 5.5, at: [0, 0.35] }]],

  // The way over the mountains, and scouts.
  "upgrade-mountain_pass": [["mountain_C", { scale: 0.62, at: [-0.45, -0.25], ...snow }], ["mountain_B", { scale: 0.55, at: [0.5, 0], ...snow }], ["flag_blue", { at: [0, 0.55], scale: 4 }]],
  "upgrade-scouts": [["unit_blue_full", { scale: 4.6, at: [0, 0.3] }]],
  "upgrade-good_boots": [["hex_road_A", { scale: 0.72 }], ["unit_blue_full", { scale: 2.8, at: [0.1, 0.1] }]],
  "upgrade-sharp_spades": [["building_dirt", { scale: 0.7 }], ["tools/shovel", { at: [0.15, 0.4], y: 0.3, scale: 1.2, lean: 55, roll: -20 }]],
  "upgrade-spyglass": [["tools/magnifying_glass", { at: [0, 0.4], y: 0.3, scale: 2, lean: 40, roll: 25 }]],
  "upgrade-own_judgement": [["tools/compass_base", { scale: 2.4, lean: 25, y: 0.2 }]],
  "upgrade-second_scout": [["unit_blue_full", { scale: 3.6, at: [-0.35, 0] }], ["unit_blue_full", { scale: 3.6, at: [0.35, 0.4] }]],
  "upgrade-large_packs": [["sack", { scale: 4.6, at: [-0.3, 0] }], ["sack", { scale: 4.6, at: [0.3, 0.35], turn: 30 }]],
  "upgrade-rumours": [["tools/map_rolled", { scale: 1.2, at: [-0.15, 0.1], turn: 35 }], ["building_destroyed", { scale: 0.5, at: [0.4, 0.5] }]],
  "upgrade-trails": [["hex_road_A", { scale: 0.72, turn: 60 }], ["flag_blue", { scale: 3.4, at: [0.25, 0.3] }]],
  "upgrade-climbing_gear": [["mountain_C", { scale: 0.7, at: [0, -0.25], ...snow }], ["tools/rope_bundle_B", { scale: 0.9, at: [0.2, 0.65], y: 0.1 }]],
  "upgrade-third_scout": [["unit_blue_full", { scale: 3.2, at: [-0.45, 0.35] }], ["unit_blue_full", { scale: 3.2, at: [0, -0.15] }], ["unit_blue_full", { scale: 3.2, at: [0.45, 0.35] }]],
  "upgrade-deep_digging": [["building_destroyed", { scale: 0.8, at: [0, -0.1] }], ["tools/lantern", { scale: 0.9, at: [0.45, 0.65] }]],
  "upgrade-swift_horses": [["horse_C", { scale: 3.2, turn: 55, at: [0, 0.25] }], ["horse_saddle", { scale: 3.2, turn: 55, at: [0, 0.25] }]],
  "icon-gold": [gold(-0.35, 0.3, 0.2, 0.42), gold(0.4, 0.25, 0.1, 0.36), gold(0.1, 0.2, 0.7, 0.34)],
  "icon-food": [["resources/Food_Apple_Red", { scale: 5 }]],
  "icon-relics": [["resources/Gems_Chest", { scale: 1.15, at: [0, 0.2] }]],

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
