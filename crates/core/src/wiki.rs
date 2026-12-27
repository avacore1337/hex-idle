//! Every price and number of the game in one place, for the wiki page. Without
//! upgrades from the shrine.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::data::{
    Boost, Building, BuildingTable, Economy, PerResource, SourceData, Tables, Terrains, TownHall,
    Trades, Watchtower,
};
use crate::{Amount, DataError, DataFiles, Effect, GameData, Hex, ScoutRules, Upgrade};

/// Higher levels exist, but no run gets there.
const LEVELS: u16 = 15;
/// Of the same building, and of claims.
const COPIES: usize = 12;
const CLAIMS: usize = 60;
const FAITH: usize = 20;

/// Only the resources that it is about.
type Listed = BTreeMap<&'static str, Amount>;

#[derive(Serialize)]
pub struct Wiki {
    starting_stock: Listed,
    base_cap: Amount,
    castle_income: Listed,
    castle: Vec<CastleLevel>,
    growth: Growth,
    /// What the first claim costs, the second, and so on.
    claims: Vec<Price>,
    /// The faith for each relic of a run.
    faith: Vec<Amount>,
    /// Those that a map really has, from near to far.
    ruins: Vec<Ruins>,
    /// How much better a building on claimed ones is, in percent.
    ruins_bonus: u32,
    scouts: ScoutRules,
    buildings: BTreeMap<String, WikiBuilding>,
    upgrades: BTreeMap<String, WikiUpgrade>,
    /// Name by id.
    terrain: BTreeMap<String, String>,
    /// How much more a building there makes, in percent, by terrain id.
    terrain_income: BTreeMap<String, PerResource<u32>>,
}

/// How many times as much the next one is.
#[derive(Serialize)]
struct Growth {
    claim: Amount,
    room: Amount,
    /// On top of that, from level 1 to level 2.
    first_room: Amount,
    faith: Amount,
}

#[derive(Serialize)]
struct Price {
    cost: Listed,
}

#[derive(Serialize)]
struct CastleLevel {
    #[serde(flatten)]
    price: Price,
    claim_distance: u32,
    /// Added to all income, in percent.
    income: u32,
    relics: u32,
    /// Once an upgrade makes it one.
    warehouse_level: Option<u16>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Ruins {
    /// The id of the terrain.
    kind: String,
    /// The terrain that cuts them off from the castle, if any.
    behind: Option<String>,
    /// Steps from the castle.
    distance: u32,
    cost: Listed,
    relics: u32,
    /// What scouts find there.
    loose: u32,
}

#[derive(Serialize)]
struct WikiBuilding {
    name: String,
    /// By id. Upgrades add more.
    terrain: Vec<String>,
    core_level: u16,
    /// The upgrade that it needs.
    needs: Option<String>,
    boosts: Option<Boost>,
    trades: Option<Trades>,
    town_hall: Option<TownHall>,
    watchtower: Option<Watchtower>,
    bridge: bool,
    harbour: bool,
    /// How many times as much one more of the same costs. `None` if there can
    /// only be one.
    copy_growth: Option<Amount>,
    /// How many times as much the next level costs. `None` without levels.
    level_growth: Option<Amount>,
    /// On top of that, from level 1 to level 2.
    first_level: Option<Amount>,
    /// The price of the first one, the second, and so on, at level 1.
    copies: Vec<Price>,
    levels: Vec<Level>,
}

/// Everything but the price is what the building does at this level, with all
/// levels below it.
#[derive(Serialize)]
struct Level {
    /// Of going to it from the level before.
    #[serde(flatten)]
    price: Price,
    /// Per second.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    makes: Listed,
    #[serde(skip_serializing_if = "Option::is_none")]
    faith: Option<Amount>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    room: Listed,
    /// What it adds to each neighbour that it helps.
    #[serde(skip_serializing_if = "Option::is_none")]
    percent: Option<u32>,
}

#[derive(Serialize)]
struct WikiUpgrade {
    name: String,
    section: String,
    requires: Vec<String>,
    /// Of each level, in relics.
    costs: Vec<u32>,
    gold: Vec<Amount>,
    effect: Effect,
    /// What the levels after the first add instead.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    later: Vec<Effect>,
    spend_first: u32,
}

fn price(cost: &PerResource<Amount>) -> Price {
    Price {
        cost: only_some(cost),
    }
}

fn times(amount: Amount, factor: u16) -> Amount {
    let micros = amount.micros().saturating_mul(factor.into());
    Amount::from_micros(micros).unwrap_or(Amount::MAX)
}

fn only_some(amounts: &PerResource<Amount>) -> Listed {
    let each = amounts.each().into_iter();
    each.filter(|(_, amount)| !amount.is_zero())
        .map(|(name, amount)| (name, *amount))
        .collect()
}

impl Wiki {
    pub fn new(files: DataFiles) -> Result<Wiki, DataError> {
        let source = SourceData::parse(files)?;
        let tables = GameData::parse(files)?.tables;
        let economy = &source.economy;
        let costs = &source.costs;
        let claims = (0..CLAIMS).map_while(|index| tables.claim.entry(index));
        let castle = economy.core_levels.iter().map(|level| CastleLevel {
            price: price(&level.cost),
            claim_distance: level.claim_distance,
            income: level.income,
            relics: level.relics,
            warehouse_level: level.warehouse_level,
        });
        let faith = tables.faith.iter().take(FAITH);
        Ok(Wiki {
            starting_stock: only_some(&economy.starting_stock),
            base_cap: economy.base_cap,
            castle_income: only_some(&economy.core_income_per_second),
            castle: castle.collect(),
            growth: Growth {
                claim: costs.claim.growth,
                room: costs.capacity.growth,
                first_room: costs.capacity.first,
                faith: costs.faith.growth,
            },
            claims: claims.map(|cost| price(&cost)).collect(),
            faith: faith.filter_map(|m| Amount::from_micros(*m)).collect(),
            ruins: ruins(&source),
            ruins_bonus: economy.ruins_bonus,
            scouts: economy.scouts.clone(),
            buildings: buildings(&source, &tables),
            upgrades: source
                .upgrades
                .iter()
                .map(|(id, u)| (id.clone(), upgrade(u)))
                .collect(),
            terrain: names(&source.terrain),
            terrain_income: crate::data::terrain_income(&source.terrain),
        })
    }
}

/// The prices also have entries for distances that no map uses.
fn ruins(source: &SourceData) -> Vec<Ruins> {
    let playable = source.maps.values().filter(|spec| spec.name.is_some());
    let mut found = BTreeMap::new();
    for spec in playable {
        let walls = crate::island::behind(spec);
        for (tile, terrain) in crate::map::generate(spec, spec.seed) {
            let Some(ruins) = &source.terrain[&terrain].ruins else {
                continue;
            };
            let distance = tile.distance(Hex::CENTRE);
            let prize = ruins.prize(distance);
            let key = (distance, terrain.clone());
            found.entry(key).or_insert_with(|| Ruins {
                kind: terrain.clone(),
                behind: walls.get(&tile).copied().flatten().map(str::to_owned),
                distance,
                cost: only_some(&prize.cost),
                relics: prize.relics,
                loose: prize.loose,
            });
        }
    }
    found.into_values().collect()
}

fn names(terrain: &Terrains) -> BTreeMap<String, String> {
    let each = terrain.iter();
    each.map(|(id, terrain)| (id.clone(), terrain.name.clone()))
        .collect()
}

fn upgrade(upgrade: &Upgrade) -> WikiUpgrade {
    WikiUpgrade {
        name: upgrade.name.clone(),
        section: upgrade.section.clone(),
        requires: upgrade.requires.clone(),
        costs: upgrade.costs.clone(),
        gold: upgrade.gold.clone(),
        effect: upgrade.effect.clone(),
        later: upgrade
            .later_stock
            .iter()
            .cloned()
            .map(Effect::StartingStock)
            .collect(),
        spend_first: upgrade.spend_first,
    }
}

fn buildings(source: &SourceData, tables: &Tables) -> BTreeMap<String, WikiBuilding> {
    let one = |id: &String, building: &Building| {
        let table = &tables.buildings[id];
        let own = building.growth.as_ref();
        let costs = &source.costs;
        let unique = building.is_unique();
        let has_levels = building.has_levels();
        let copies = (0..if unique { 1 } else { COPIES })
            .map_while(|index| table.build.entry(index))
            .map(|cost| price(&cost));
        let unlocks = Effect::Unlock(id.clone());
        let mut upgrades = source.upgrades.iter();
        WikiBuilding {
            name: building.name.clone(),
            terrain: building.terrain.clone(),
            core_level: building.core_level,
            needs: upgrades
                .find(|(_, upgrade)| upgrade.effect == unlocks)
                .map(|(id, _)| id.clone()),
            boosts: building.boosts.clone(),
            trades: building.trades.clone(),
            town_hall: building.town_hall.clone(),
            watchtower: building.watchtower.clone(),
            bridge: building.bridge,
            harbour: building.harbour,
            copy_growth: (!unique).then(|| own.map_or(costs.copies.growth, |g| g.copies)),
            level_growth: has_levels.then(|| own.map_or(costs.upgrade.growth, |g| g.upgrade)),
            first_level: (has_levels && own.is_none()).then_some(costs.upgrade.first),
            copies: copies.collect(),
            levels: levels(building, table, &source.economy),
        }
    };
    let each = source.buildings.iter();
    each.map(|(id, building)| (id.clone(), one(id, building)))
        .collect()
}

fn levels(building: &Building, table: &BuildingTable, economy: &Economy) -> Vec<Level> {
    let highest = if building.has_levels() { LEVELS } else { 1 };
    let none = PerResource::<Amount>::default();
    let makes = building.produces_per_second.as_ref().unwrap_or(&none);
    let mut room = none.clone();
    let mut levels = Vec::new();
    for level in 1..=highest {
        let index = usize::from(level) - 1;
        // Entry 0 of both is the price of the building itself.
        let Some(cost) = table.upgrade.entry(index) else {
            break;
        };
        if let Some(added) = table.capacity.as_ref().and_then(|t| t.entry(index)) {
            room = room.plus(&added);
        }
        let boost = building.boosts.as_ref().map(|b| b.percent);
        let percent = boost.or(building.town_hall.as_ref().map(|hall| hall.percent));
        levels.push(Level {
            price: price(&cost),
            makes: only_some(&makes.map(|rate| times(rate, economy.worth_of(level)))),
            faith: building.faith_per_second.map(|rate| times(rate, level)),
            room: only_some(&room.map(Amount::whole_units)),
            percent: percent.map(|percent| u32::from(percent) * u32::from(level)),
        });
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{TEST_FILES, test_data};

    #[test]
    fn shows_what_the_game_uses() {
        let data = test_data();
        let wiki = Wiki::new(TEST_FILES).unwrap();
        assert_eq!(wiki.buildings.len(), data.buildings.len());
        for (id, building) in &wiki.buildings {
            let table = &data.tables.buildings[id];
            assert_eq!(
                building.levels[1].price.cost,
                only_some(&table.upgrade.entry(1).unwrap())
            );
            assert_eq!(
                building.copies[1].cost,
                only_some(&table.build.entry(1).unwrap())
            );
        }
        assert_eq!(
            wiki.claims[0].cost,
            only_some(&data.tables.claim.entry(0).unwrap())
        );
    }

    #[test]
    fn shows_only_ruins_that_are_on_a_map() {
        let spec = |name: Option<&str>, places: &[i32]| {
            let mut spec = test_data().maps["first"].clone();
            spec.name = name.map(str::to_owned);
            spec.river = None;
            let ruins = |q: &i32| (Hex { q: *q, r: 0 }, "ruins".to_owned());
            spec.fixed = places.iter().map(ruins).collect();
            spec
        };
        let mut source = SourceData::parse(TEST_FILES).unwrap();
        source.maps = BTreeMap::from([
            ("one".to_owned(), spec(Some("One"), &[3, 2])),
            ("two".to_owned(), spec(Some("Two"), &[3])),
            ("hidden".to_owned(), spec(None, &[1])),
        ]);
        let found = ruins(&source);
        let distances: Vec<u32> = found.iter().map(|ruins| ruins.distance).collect();
        assert_eq!(distances, [2, 3]);
        let prizes = source.terrain["ruins"].ruins.as_ref().unwrap();
        assert_eq!(found[1].relics, prizes.prize(3).relics);
        assert_eq!(found[1].cost, only_some(&prizes.prize(3).cost));
    }
}
