//! Every price and number of the game in one place, for the wiki page. Without
//! upgrades from the shrine.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::data::{
    Boost, Building, BuildingTable, Economy, PerResource, SourceData, Tables, Terrains, TownHall,
    Trades, Watchtower,
};
use crate::{Amount, DataError, DataFiles, Effect, GameData, Upgrade};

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
    /// For those next to the castle, two tiles away, and so on.
    ruins: Vec<Ruins>,
    buildings: BTreeMap<String, WikiBuilding>,
    upgrades: BTreeMap<String, WikiUpgrade>,
    /// Name by id.
    terrain: BTreeMap<String, String>,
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
    /// How many seconds it takes to make all of it, one resource after the
    /// other, each with one building at level 1. That makes prices comparable,
    /// also between versions of the game.
    work: Amount,
}

#[derive(Serialize)]
struct CastleLevel {
    #[serde(flatten)]
    price: Price,
    claim_distance: u32,
    /// Added to all income, in percent.
    income: u32,
    relics: u32,
}

#[derive(Serialize)]
struct Ruins {
    #[serde(flatten)]
    price: Price,
    relics: u32,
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
    /// Of all levels up to this one.
    total: Price,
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
    /// How many seconds until what the level adds has made as much as it cost,
    /// both in `work`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pays_back: Option<Amount>,
    /// The `work` for each percent that one neighbour gets from this level.
    #[serde(skip_serializing_if = "Option::is_none")]
    each_percent: Option<Amount>,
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
    spend_first: u32,
}

/// What one building at level 1 makes per second. Where several make the same,
/// the slowest, because that is the one everybody has.
struct Rates(PerResource<Amount>);

impl Rates {
    fn new(source: &SourceData) -> Rates {
        let mut rates = PerResource::<Amount>::default();
        let makers = source.buildings.values();
        for makes in makers.filter_map(|b| b.produces_per_second.as_ref()) {
            rates = rates.zip(makes, |known, new| match (known, new) {
                (Amount::ZERO, one) | (one, Amount::ZERO) => one,
                (known, new) => known.min(new),
            });
        }
        Rates(rates)
    }

    /// In seconds. What no building makes counts for nothing.
    fn work(&self, amounts: &PerResource<Amount>) -> Amount {
        let seconds = amounts.zip(&self.0, |amount, rate| {
            divide(amount, rate).unwrap_or(Amount::ZERO)
        });
        let each = seconds.each().into_iter();
        each.fold(Amount::ZERO, |sum, (_, part)| sum.saturating_add(*part))
    }

    fn price(&self, cost: &PerResource<Amount>) -> Price {
        Price {
            cost: only_some(cost),
            work: self.work(cost),
        }
    }
}

/// `None` when dividing by zero.
fn divide(amount: Amount, by: Amount) -> Option<Amount> {
    let product = i128::from(amount.micros()) * i128::from(Amount::UNIT);
    let result = product.checked_div(by.micros().into())?;
    let micros = i64::try_from(result).unwrap_or(i64::MAX);
    Some(Amount::from_micros(micros).unwrap_or(Amount::MAX))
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
        let rates = Rates::new(&source);
        let economy = &source.economy;
        let costs = &source.costs;
        let claims = (0..CLAIMS).map_while(|index| tables.claim.entry(index));
        let ruins = source.terrain.values().filter_map(|t| t.ruins.as_ref());
        let castle = economy.core_levels.iter().map(|level| CastleLevel {
            price: rates.price(&level.cost),
            claim_distance: level.claim_distance,
            income: level.income,
            relics: level.relics,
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
            claims: claims.map(|cost| rates.price(&cost)).collect(),
            faith: faith.filter_map(|m| Amount::from_micros(*m)).collect(),
            ruins: ruins
                .flat_map(|ruins| &ruins.by_distance)
                .map(|prize| Ruins {
                    price: rates.price(&prize.cost),
                    relics: prize.relics,
                })
                .collect(),
            buildings: buildings(&source, &tables, &rates),
            upgrades: source
                .upgrades
                .iter()
                .map(|(id, u)| (id.clone(), upgrade(u)))
                .collect(),
            terrain: names(&source.terrain),
        })
    }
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
        spend_first: upgrade.spend_first,
    }
}

fn buildings(
    source: &SourceData,
    tables: &Tables,
    rates: &Rates,
) -> BTreeMap<String, WikiBuilding> {
    let one = |id: &String, building: &Building| {
        let table = &tables.buildings[id];
        let own = building.growth.as_ref();
        let costs = &source.costs;
        let unique = building.is_unique();
        let has_levels = building.has_levels();
        let copies = (0..if unique { 1 } else { COPIES })
            .map_while(|index| table.build.entry(index))
            .map(|cost| rates.price(&cost));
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
            levels: levels(building, table, &source.economy, rates),
        }
    };
    let each = source.buildings.iter();
    each.map(|(id, building)| (id.clone(), one(id, building)))
        .collect()
}

fn levels(
    building: &Building,
    table: &BuildingTable,
    economy: &Economy,
    rates: &Rates,
) -> Vec<Level> {
    let highest = if building.has_levels() { LEVELS } else { 1 };
    let none = PerResource::<Amount>::default();
    let makes = building.produces_per_second.as_ref().unwrap_or(&none);
    let mut total = none.clone();
    let mut room = none.clone();
    let mut before = none.clone();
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
        total = total.plus(&cost);
        let now = makes.map(|rate| times(rate, economy.worth_of(level)));
        let price = rates.price(&cost);
        let boost = building.boosts.as_ref().map(|b| b.percent);
        let percent = boost.or(building.town_hall.as_ref().map(|hall| hall.percent));
        levels.push(Level {
            total: rates.price(&total),
            makes: only_some(&now),
            faith: building.faith_per_second.map(|rate| times(rate, level)),
            room: only_some(&room.map(Amount::whole_units)),
            percent: percent.map(|percent| u32::from(percent) * u32::from(level)),
            each_percent: boost.and_then(|percent| {
                let percent = Amount::from_micros(i64::from(percent) * Amount::UNIT)?;
                divide(price.work, percent)
            }),
            pays_back: divide(price.work, rates.work(&now.minus(&before))),
            price,
        });
        before = now;
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{TEST_FILES, test_data};

    fn amount(text: &str) -> Amount {
        Amount::parse(text).unwrap()
    }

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
            let both = table
                .build
                .entry(0)
                .unwrap()
                .plus(&table.upgrade.entry(1).unwrap());
            assert_eq!(building.levels[1].total.cost, only_some(&both));
        }
        assert_eq!(
            wiki.claims[0].cost,
            only_some(&data.tables.claim.entry(0).unwrap())
        );
    }

    #[test]
    fn work_and_pay_back_by_hand() {
        let of = |timber: &str, stone: &str| PerResource {
            timber: amount(timber),
            stone: amount(stone),
            ..PerResource::default()
        };
        let rates = Rates(of("0.5", "2"));
        assert_eq!(rates.work(&of("10", "10")), amount("25"));
        assert_eq!(
            rates.work(&PerResource {
                metal: amount("9"),
                ..of("0", "0")
            }),
            Amount::ZERO
        );
        assert_eq!(divide(amount("30"), amount("1.5")), Some(amount("20")));
        assert_eq!(divide(amount("30"), Amount::ZERO), None);
    }
}
