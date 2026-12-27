//! Invalid data must give an error that names the file and the field.

use hex_core::{Amount, DataError, DataFiles, GameData, PerResource};

const ECONOMY: &str = include_str!("golden/data/economy.toml");
const BUILDINGS: &str = include_str!("golden/data/buildings.toml");
const TERRAIN: &str = include_str!("golden/data/terrain.toml");
const MAPS: &str = include_str!("golden/data/maps.toml");
const UPGRADES: &str = include_str!("golden/data/upgrades.toml");
const COSTS: &str = include_str!("golden/data/costs.toml");
const TABLES: &str = include_str!("golden/data/tables.toml");

const CAPACITY: &str = r#"capacity = { timber = "80", stone = "80", metal = "80" }"#;

/// Loads the real data with one replacement made in one file.
fn load_with(file: &str, from: &str, to: &str) -> Result<GameData, DataError> {
    let edit = |name: &str, text: &str| {
        if name != file {
            return text.to_owned();
        }
        assert!(text.contains(from), "`{from}` is not in {file}");
        text.replacen(from, to, 1)
    };
    GameData::parse(DataFiles {
        economy: &edit(DataFiles::ECONOMY, ECONOMY),
        buildings: &edit(DataFiles::BUILDINGS, BUILDINGS),
        terrain: &edit(DataFiles::TERRAIN, TERRAIN),
        maps: &edit(DataFiles::MAPS, MAPS),
        upgrades: &edit(DataFiles::UPGRADES, UPGRADES),
        costs: &edit(DataFiles::COSTS, COSTS),
        tables: &edit(DataFiles::TABLES, TABLES),
    })
}

#[track_caller]
fn assert_error(file: &str, from: &str, to: &str, field: &str, problem: &str) {
    let error = load_with(file, from, to).expect_err("the data should be rejected");
    assert_eq!(error.file, file);
    assert_eq!(error.field, field, "{error}");
    assert!(error.problem.contains(problem), "{error}");
}

fn units(timber: &str, stone: &str) -> PerResource<Amount> {
    PerResource {
        timber: Amount::parse(timber).unwrap(),
        stone: Amount::parse(stone).unwrap(),
        ..PerResource::default()
    }
}

/// The values in `DESIGN.md` section 5.
#[test]
fn reads_every_value() {
    let data = load_with("", "", "").unwrap();
    assert_eq!(data.economy.starting_stock, units("30", "15"));
    assert_eq!(data.economy.core_income_per_second, units("1", "0.5"));
    assert_eq!(data.economy.base_cap, Amount::parse("100").unwrap());

    assert_eq!(data.buildings.len(), 7);
    let church = data.buildings["church"].faith_per_second;
    assert_eq!(church, Some(Amount::parse("0.02").unwrap()));
    let camp = &data.buildings["lumberjack"];
    assert_eq!(camp.cost, units("15", "5"));
    assert_eq!(camp.produces_per_second, Some(units("1", "0")));
    let quarry = &data.buildings["quarry"];
    assert_eq!(quarry.cost, units("10", "12"));
    assert_eq!(quarry.produces_per_second, Some(units("0", "0.7")));
    let mine = data.buildings["mine"].produces_per_second.as_ref();
    assert_eq!(mine.unwrap().metal, Amount::parse("0.4").unwrap());
    let mill = data.buildings["lumber_mill"].boosts.as_ref().unwrap();
    assert_eq!(
        (mill.buildings.join(" "), mill.percent),
        ("lumberjack".to_owned(), 25)
    );
    let warehouse = &data.buildings["warehouse"];
    assert_eq!(warehouse.cost, units("18", "12"));
    let capacity = warehouse.capacity.as_ref().unwrap();
    assert_eq!(capacity.metal, Amount::parse("80").unwrap());

    let tables = &data.tables;
    assert_eq!(
        tables.claim.timber[..3],
        [40_000_000, 50_400_000, 63_504_000]
    );
    assert_eq!(
        tables.claim.stone[..3],
        [20_000_000, 25_200_000, 31_752_000]
    );
    let table = &tables.buildings["warehouse"];
    assert_eq!(
        table.upgrade.timber[..3],
        [18_000_000, 26_100_000, 37_845_000]
    );
    assert_eq!(
        table.build.timber[..3],
        [18_000_000, 20_700_000, 23_805_000]
    );
    assert_eq!(
        table.capacity.as_ref().unwrap().stone[..3],
        [80_000_000, 116_000_000, 168_200_000]
    );
}

#[test]
fn rejects_bad_syntax_and_wrong_shapes() {
    let file = DataFiles::BUILDINGS;
    assert_error(file, "[quarry]", "[quarry", "", "line");
    assert_error(
        file,
        "timber = \"15\"",
        "timber = 15",
        "lumberjack.cost.timber",
        "expected a quoted decimal",
    );
    assert_error(
        file,
        "timber = \"15\"",
        "timber = \"-15\"",
        "lumberjack.cost.timber",
        "not a plain decimal",
    );
    assert_error(
        file,
        "name = \"Quarry\"",
        "",
        "quarry",
        "missing field `name`",
    );
    assert_error(
        file,
        "capacity =",
        "capacty =",
        "warehouse.capacty",
        "unknown field",
    );
}

#[test]
fn rejects_bad_values() {
    let economy = DataFiles::ECONOMY;
    assert_error(
        economy,
        "base_cap = \"100\"",
        "base_cap = \"0.9\"",
        "base_cap",
        "at least 1",
    );
    assert_error(
        economy,
        "stone = \"0.5\"",
        "stone = \"0.500001\"",
        "core_income_per_second.stone",
        "per tick",
    );

    let buildings = DataFiles::BUILDINGS;
    assert_error(
        buildings,
        "timber = \"15\", stone = \"5\"",
        "timber = \"0\", stone = \"0\"",
        "lumberjack.cost",
        "free",
    );
    assert_error(
        buildings,
        "{ timber = \"1.0\" }",
        "{}",
        "lumberjack.produces_per_second",
        "must produce",
    );
    assert_error(buildings, CAPACITY, "", "warehouse", "needs either");
    assert_error(
        buildings,
        "boosts = {",
        "capacity = { stone = \"1\" }\nboosts = {",
        "lumber_mill",
        "needs either",
    );
    assert_error(
        buildings,
        CAPACITY,
        "capacity = {}",
        "warehouse.capacity",
        "must store",
    );

    let mill = "building = \"lumberjack\"";
    let field = "lumber_mill.boosts.building";
    assert_error(
        buildings,
        mill,
        "building = \"warehouse\"",
        field,
        "produce",
    );
    assert_error(buildings, mill, "building = \"casino\"", field, "produce");
    assert_error(
        buildings,
        "percent = 25",
        "percent = 0",
        "lumber_mill.boosts.percent",
        "above 0",
    );

    let later = "from_level = 3";
    let field = "warehouse.later_upgrades.from_level";
    assert_error(buildings, later, "from_level = 1", field, "at least 2");

    let costs = DataFiles::COSTS;
    assert_error(
        costs,
        "growth = \"1.26\"",
        "growth = \"0.9\"",
        "claim.growth",
        "at least 1",
    );
    assert_error(
        costs,
        "max_claims = 100",
        "max_claims = 0",
        "claim.max_claims",
        "above 0",
    );
}

#[test]
fn rejects_bad_maps_and_terrain() {
    let maps = DataFiles::MAPS;
    assert_error(maps, "tiles = 61", "tiles = 1", "first.tiles", "at least 2");
    assert_error(
        maps,
        "tiles = 61",
        "tiles = 101",
        "first.tiles",
        "max_claims",
    );
    assert!(load_with(maps, "tiles = 61", "tiles = 100").is_ok());
    assert_error(maps, "seed = 1", "seed = -1", "first.seed", "invalid value");
    assert_error(
        maps,
        "\"plains\"",
        "\"lava\"",
        "first.core_terrain",
        "`lava`",
    );
    assert_error(maps, "water = 10", "lava = 10", "first.mix", "`lava`");
    let test_mix = "{ plains = 7, forest = 6, rich_mountain = 3, mountain = 2, water = 1 }";
    assert_error(maps, test_mix, "{ plains = 0 }", "test.mix", "above 0");
    assert_error(maps, "[\"plains\", ", "[", "first.rings[0]", "expected 6");
    assert_error(
        maps,
        "[\"plains\", ",
        "[\"lava\", ",
        "first.rings[0]",
        "`lava`",
    );
    assert_error(maps, "tiles = 61", "tiles = 18", "first.rings", "more than");
    assert!(load_with(maps, "tiles = 61", "tiles = 19").is_ok());

    let buildings = DataFiles::BUILDINGS;
    let field = "lumberjack.terrain";
    assert_error(
        buildings,
        "[\"forest\", \"forested_hills\"]",
        "[\"lava\"]",
        field,
        "`lava`",
    );
    assert_error(
        buildings,
        "[\"forest\", \"forested_hills\"]",
        "[]",
        field,
        "empty",
    );
}

#[test]
fn rejects_tables_that_do_not_belong_to_the_data() {
    assert_error(
        DataFiles::TABLES,
        "[buildings.quarry]",
        "[buildings.casino]",
        "buildings.casino",
        "not in buildings.toml",
    );
    assert_error(
        DataFiles::TABLES,
        "50400000",
        "39000000",
        "claim.timber",
        "never decrease",
    );
    assert_error(
        DataFiles::TABLES,
        "50400000, ",
        "",
        "claim.timber",
        "expected 100",
    );
    assert_error(
        DataFiles::TABLES,
        "50400000",
        "9000000000000000000",
        "claim.timber",
        "1e12",
    );

    // Data changed, but nobody regenerated the tables.
    let error = load_with(DataFiles::BUILDINGS, "timber = \"15\"", "timber = \"16\"").unwrap_err();
    assert_eq!(error.file, DataFiles::TABLES);
    assert_eq!(error.field, "buildings.lumberjack.build.timber");
    assert!(error.problem.contains("cargo xtask tables"));
}

#[test]
fn rejects_core_levels_that_make_no_sense() {
    let level = "claim_distance = 10";
    for (to, field, problem) in [
        (
            "claim_distance = 0",
            "core_levels[0].claim_distance",
            "at least 1",
        ),
        (
            "claim_distance = 10\ncost = { timber = \"1\" }",
            "core_levels[0].cost",
            "left out",
        ),
        (
            "claim_distance = 10\n[[core_levels]]\nclaim_distance = 11",
            "core_levels[1].cost",
            "free",
        ),
        (
            "claim_distance = 10\n[[core_levels]]\nclaim_distance = 9\ncost = { timber = \"1\" }",
            "core_levels[1].claim_distance",
            "level before",
        ),
    ] {
        assert_error(DataFiles::ECONOMY, level, to, field, problem);
    }
    // The first map reaches 4 tiles away.
    let error = load_with(DataFiles::ECONOMY, level, "claim_distance = 3").unwrap_err();
    assert_eq!(error.field, "first.tiles", "{error}");
    assert!(error.problem.contains("4 tiles away"), "{error}");
}

/// After changing the room of warehouses or the price of the castle,
/// `warehouse_level` has to change, too.
#[test]
fn the_castle_as_a_warehouse_holds_about_what_its_level_costs() {
    let data = GameData::parse(DataFiles {
        economy: include_str!("../../../data/economy.toml"),
        buildings: include_str!("../../../data/buildings.toml"),
        terrain: include_str!("../../../data/terrain.toml"),
        maps: include_str!("../../../data/maps.toml"),
        upgrades: include_str!("../../../data/upgrades.toml"),
        costs: include_str!("../../../data/costs.toml"),
        tables: include_str!("../../../data/tables.toml"),
    })
    .unwrap();
    let table = data.tables.buildings["warehouse"]
        .capacity
        .as_ref()
        .unwrap();
    for level in &data.economy.core_levels[1..] {
        let levels = 0..usize::from(level.warehouse_level.unwrap());
        let added = levels.map(|index| table.entry(index).unwrap().timber.micros());
        let (room, cost) = (added.sum::<i64>(), level.cost.timber.micros());
        assert!(room * 3 >= cost * 2 && room * 2 <= cost * 3, "{level:?}");
    }
}

#[test]
fn rejects_ruins_that_make_no_sense() {
    let file = DataFiles::TERRAIN;
    for becomes in ["lava", "water", "ruins"] {
        let to = format!("becomes = \"{becomes}\"");
        let field = "ruins.ruins.becomes";
        assert_error(file, "becomes = \"plains\"", &to, field, "ordinary land");
    }
    let (from, to) = ("metal = \"200\"", "metal = \"0\"");
    assert_error(file, from, to, "ruins.ruins.by_distance[0].cost", "free");
}

#[test]
fn rejects_impossible_rivers() {
    let file = DataFiles::MAPS;
    for (river, field, problem) in [
        (
            "terrain = \"plains\", distance = 3",
            "first.river.terrain",
            "blocked",
        ),
        (
            "terrain = \"lava\", distance = 3",
            "first.river.terrain",
            "lava",
        ),
        // Farther away than the coast.
        (
            "terrain = \"water\", distance = 9",
            "first.river",
            "coast to coast",
        ),
        // Through the fixed rings.
        (
            "terrain = \"water\", distance = 0",
            "first.river",
            "coast to coast",
        ),
    ] {
        let to = format!(
            "[first]\nriver = {{ {river}, beyond = \"4,0\", shallows = \"plains\", shallow_banks = 1 }}"
        );
        assert_error(file, "[first]", &to, field, problem);
    }
    assert_error(
        file,
        "[first]",
        "[first]\nsea = \"lava\"",
        "first.sea",
        "lava",
    );
}

#[test]
fn a_harbour_needs_water() {
    let file = DataFiles::BUILDINGS;
    let harbour = "[pier]\nname = \"Pier\"\nterrain = [\"plains\"]\ncost = { timber = \"1\" }\nharbour = true\n\n[lumberjack]";
    assert_error(file, "[lumberjack]", harbour, "pier.terrain", "needs water");
}

#[test]
fn rejects_impossible_starting_land() {
    let file = DataFiles::MAPS;
    // Too far away, the core itself, and water.
    for start in [
        "\"2,0\"]",
        "\"0,0\"]",
        "\"1,0\"]\nfixed = { \"1,0\" = \"water\" }",
    ] {
        let to = format!("[first]\nstart = [{start}");
        assert_error(file, "[first]", &to, "first.start", "next to the core");
    }
    // On this map, the seed decides what is there.
    let to = "[test]\nstart = [\"1,0\"]";
    assert_error(file, "[test]", to, "test.start", "next to the core");
}

#[test]
fn rejects_costs_that_shrink() {
    let to = "[church]\ngrowth = { copies = \"2\", upgrade = \"0.9\" }";
    let field = "church.growth.upgrade";
    assert_error(DataFiles::BUILDINGS, "[church]", to, field, "at least 1");
}

#[test]
fn rejects_fixed_tiles_that_do_not_fit() {
    let file = DataFiles::MAPS;
    for (fixed, problem) in [
        ("{ \"0,0\" = \"ruins\" }", "around the core"),
        ("{ \"9,0\" = \"ruins\" }", "around the core"),
        ("{ \"3,0\" = \"lava\" }", "not in terrain.toml"),
    ] {
        let to = format!("[first]\nfixed = {fixed}");
        assert_error(file, "[first]", &to, "first.fixed", problem);
    }
}

#[test]
fn rejects_upgrades_that_make_no_sense() {
    let file = DataFiles::UPGRADES;
    for (from, to, field, problem) in [
        (
            "costs = [5]",
            "costs = []",
            "tree_planting.costs",
            "price above 0",
        ),
        (
            "costs = [5]",
            "costs = [0]",
            "tree_planting.costs",
            "price above 0",
        ),
        (
            "costs = [5]",
            "costs = [5, 6]",
            "tree_planting.effect",
            "one level",
        ),
        (
            "requires = \"more_stone\"",
            "requires = \"luck\"",
            "mountain_quarry.requires",
            "no upgrade `luck`",
        ),
        (
            "costs = [1]",
            "costs = [1]\nrequires = \"more_timber\"",
            "lumber_mill.requires",
            "circle",
        ),
        (
            "at = \"2,-1\"",
            "at = \"8,-1\"",
            "mountain_quarry.at",
            "within 5 steps",
        ),
        (
            "at = \"2,-1\"",
            "at = \"2,-2\"",
            "much_more_stone.at",
            "taken",
        ),
        (
            "unlock = \"lumber_mill\"",
            "unlock = \"casino\"",
            "lumber_mill.effect",
            "unknown building",
        ),
        (
            "unlock = \"lumber_mill\"",
            "core_warehouse = \"lumber_mill\"",
            "lumber_mill.effect",
            "without room",
        ),
        (
            "terrain = \"mountain\"",
            "terrain = \"lava\"",
            "mountain_quarry.effect",
            "unknown terrain",
        ),
        (
            "percent = 10",
            "percent = 100",
            "cheaper_churches.effect",
            "free",
        ),
        (
            "costs = [5]",
            "costs = [5]\nspend_first = 9999",
            "tree_planting.spend_first",
            "more than all others cost",
        ),
        // Three levels need two entries.
        (
            "effect = { starting_stock",
            "later_stock = [{ timber = \"50\" }]\neffect = { starting_stock",
            "supplies.later_stock",
            "one entry for each level",
        ),
    ] {
        assert_error(file, from, to, field, problem);
    }
}
