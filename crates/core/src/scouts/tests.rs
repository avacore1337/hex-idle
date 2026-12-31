use std::sync::Arc;

use super::*;
use crate::game::Meta;
use crate::game::tests::test_data;
use crate::{Action, DataFiles, Effect, GameData, Map, RuinsPrize, Upgrade, generate};

/// What each level of the upgrades in these tests gives. Their ids are the
/// names of the fields.
fn one_level() -> [(&'static str, Scouting); 11] {
    let none = Scouting::default;
    [
        ("crew", Scouting { crew: 1, ..none() }),
        (
            "ordered",
            Scouting {
                ordered: 100,
                ..none()
            },
        ),
        (
            "walking",
            Scouting {
                walking: 100,
                ..none()
            },
        ),
        (
            "digging",
            Scouting {
                digging: 100,
                ..none()
            },
        ),
        ("sight", Scouting { sight: 1, ..none() }),
        ("bag", Scouting { bag: 1, ..none() }),
        (
            "rumours",
            Scouting {
                rumours: 1,
                ..none()
            },
        ),
        (
            "trails",
            Scouting {
                trails: 1,
                ..none()
            },
        ),
        (
            "climbing",
            Scouting {
                climbing: 1,
                ..none()
            },
        ),
        (
            "swimming",
            Scouting {
                swimming: 1,
                ..none()
            },
        ),
        (
            "far_relics",
            Scouting {
                far_relics: 1,
                ..none()
            },
        ),
    ]
}

/// 10 ticks for a step and 100 for the first relic. Ruins have one loose relic,
/// `rich` ones have two, and setting sail is always possible.
fn data() -> GameData {
    let mut data = test_data();
    data.economy.sight = 1;
    data.economy.core_levels[0].claim_distance = 2;
    let mut second = data.economy.core_levels[0].clone();
    second.claim_distance = 3;
    data.economy.core_levels.truncate(1);
    data.economy.core_levels.push(second);
    data.economy.sail = crate::SailMinimum::default();
    data.economy.scouts = ScoutRules {
        step_ticks: 10,
        dig_ticks: 100,
        ..ScoutRules::default()
    };
    let mut river = data.terrain["water"].clone();
    river.scouts_swim = true;
    let mut shallows = data.terrain["plains"].clone();
    shallows.scouts_swim = true;
    let mut bridge = data.buildings["lumber_mill"].clone();
    (bridge.boosts, bridge.bridge) = (None, true);
    data.buildings.insert("bridge".to_owned(), bridge);
    let table = data.tables.buildings["lumber_mill"].clone();
    data.tables.buildings.insert("bridge".to_owned(), table);
    let mut peaks = data.terrain["water"].clone();
    peaks.scouts_climb = true;
    let mut ruins = data.terrain["ruins"].clone();
    let mut rich = ruins.clone();
    let prize = |loose| RuinsPrize {
        relics: 1,
        loose,
        cost: crate::PerResource::default(),
    };
    ruins.ruins.as_mut().unwrap().by_distance = vec![prize(1)];
    rich.ruins.as_mut().unwrap().by_distance = vec![prize(2)];
    for (id, terrain) in [
        ("river", river),
        ("shallows", shallows),
        ("peaks", peaks),
        ("ruins", ruins),
        ("rich", rich),
    ] {
        data.terrain.insert(id.to_owned(), terrain);
    }
    data.upgrades = one_level()
        .into_iter()
        .map(|(id, scouts)| {
            let upgrade = Upgrade {
                name: id.to_owned(),
                at: Hex::CENTRE,
                section: String::new(),
                requires: Vec::new(),
                shown_with: None,
                costs: vec![1; 5],
                gold: Vec::new(),
                effect: Effect::Scouts(scouts),
                later_stock: Vec::new(),
                spend_first: 0,
                recommended: false,
            };
            (id.to_owned(), upgrade)
        })
        .collect();
    data
}

fn east(steps: i32) -> Hex {
    Hex { q: steps, r: 0 }
}

/// Without paying for it or owning the river.
fn build_bridge(game: &mut Game, tile: Hex) {
    let placed = crate::game::Placed {
        building: "bridge".to_owned(),
        level: 1,
    };
    game.state_mut().run.buildings.insert(tile, placed);
    game.wake_scouts(game.state().run.tick);
}

/// A strip of land with the core on `c`. `.` is land, `~` river, `-` shallow
/// water, `^` peaks, `R` and `T` are ruins with one and two loose relics.
fn strip(land: &str, upgrades: &[(&str, u16)]) -> Game {
    strip_of(data(), land, upgrades)
}

/// A step onto a tile takes 10 ticks, and 10 more for each step from your land.
fn slow_strip(land: &str, upgrades: &[(&str, u16)]) -> Game {
    let mut data = data();
    data.economy.scouts.farther = 100;
    strip_of(data, land, upgrades)
}

fn strip_of(data: GameData, land: &str, upgrades: &[(&str, u16)]) -> Game {
    let core = i32::try_from(land.find('c').unwrap()).unwrap();
    let map: Map = (0..)
        .zip(land.chars())
        .map(|(at, tile)| {
            let terrain = match tile {
                '~' => "river",
                '-' => "shallows",
                '^' => "peaks",
                'R' => "ruins",
                'T' => "rich",
                _ => "plains",
            };
            (east(at - core), terrain.to_owned())
        })
        .collect();
    let data = Arc::new(data);
    let mut meta = Meta::new(&data);
    for (id, level) in upgrades {
        meta.upgrades.insert((*id).to_owned(), *level);
    }
    Game::on_map(data, "test", 1, map, BTreeSet::new(), meta)
}

const ONE: &[(&str, u16)] = &[("crew", 1)];

fn view(game: &Game) -> ScoutsView {
    game.scouts_view().unwrap()
}

fn doing(game: &Game) -> Vec<Doing> {
    view(game).crew.iter().map(|scout| scout.doing).collect()
}

fn order(game: &mut Game, tile: Hex) -> Result<(), Reason> {
    game.dispatch(Action::OrderScout { tile }).map(|_| ())
}

fn move_to(game: &mut Game, scout: u32, tile: Hex) -> Result<(), Reason> {
    game.dispatch(Action::MoveScout { scout, tile }).map(|_| ())
}

#[test]
fn a_chosen_scout_goes_where_it_is_sent() {
    // The first one is nearer, but the second one is asked.
    let mut game = strip("R.....c......", &[("crew", 2), ("sight", 9)]);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    move_to(&mut game, 0, east(2)).unwrap();
    game.advance(1000);
    move_to(&mut game, 1, east(4)).unwrap();
    game.advance(1000);
    let at = |game: &Game| view(game).crew.iter().map(|scout| scout.at.q).collect();
    let places: Vec<i32> = at(&game);
    assert_eq!(places, [2, 4]);

    // A new goal takes the place of the old one, also on the way.
    move_to(&mut game, 1, east(-6)).unwrap();
    game.advance(15);
    assert_eq!(move_to(&mut game, 1, east(-6)), Err(Reason::AlreadyOrdered));
    move_to(&mut game, 1, east(5)).unwrap();
    game.advance(1000);
    let places: Vec<i32> = at(&game);
    assert_eq!(places, [2, 5]);
    assert_eq!(view(&game).home, 0);
    assert_eq!(move_to(&mut game, 2, east(1)), Err(Reason::NoScouts));
    assert_eq!(move_to(&mut game, 0, east(9)), Err(Reason::Hidden));

    // It takes over an order that waits, and brings home what it carries.
    move_to(&mut game, 0, east(-6)).unwrap();
    while view(&game).in_bags == 0 {
        game.advance(1);
    }
    move_to(&mut game, 0, east(3)).unwrap();
    game.advance(1000);
    let places: Vec<i32> = at(&game);
    assert_eq!((view(&game).home, places), (1, vec![3, 5]));
}

#[test]
fn a_scout_turns_around_between_two_tiles_if_that_is_quicker() {
    let mut game = strip("......c......", &[("crew", 1), ("sight", 9)]);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    // Right at the start of a run, so it would have left before that.
    move_to(&mut game, 0, east(-3)).unwrap();
    game.advance(3);
    move_to(&mut game, 0, east(2)).unwrap();
    let scout = view(&game).crew.remove(0);
    let path = vec![Hex::CENTRE, east(1), east(2)];
    assert_eq!((scout.at, scout.path), (east(-1), path));
    // Still 3 of 10 away from the middle, so that it doesn't jump on the map.
    assert_eq!((scout.next_in_ticks, scout.step_ticks), (Some(3), Some(10)));
    assert_eq!(scout.done_in_ticks, Some(23));
    // It can change its mind again.
    move_to(&mut game, 0, east(-2)).unwrap();
    let scout = view(&game).crew.remove(0);
    assert_eq!(
        (scout.at, scout.path),
        (Hex::CENTRE, vec![east(-1), east(-2)])
    );
    assert_eq!((scout.next_in_ticks, scout.step_ticks), (Some(7), Some(10)));
    // An order for whoever is nearest does the same.
    game.dispatch(Action::CancelOrder { tile: east(-2) })
        .unwrap();
    order(&mut game, east(4)).unwrap();
    assert_eq!(view(&game).crew[0].done_in_ticks, Some(43));
    game.advance(43);
    assert_eq!(view(&game).crew[0].at, east(4));

    // Not if going on is as quick, but also with something in the bag.
    let mut game = strip("R.....c......", &[("crew", 1), ("sight", 9)]);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    move_to(&mut game, 0, east(2)).unwrap();
    game.advance(8);
    move_to(&mut game, 0, east(1)).unwrap();
    assert_eq!(view(&game).crew[0].done_in_ticks, Some(2));
    move_to(&mut game, 0, east(-6)).unwrap();
    while view(&game).in_bags == 0 {
        game.advance(1);
    }
    game.advance(3);
    move_to(&mut game, 0, east(-6)).unwrap();
    assert_eq!(doing(&game), [Doing::Go]);
    assert_eq!(view(&game).crew[0].done_in_ticks, Some(3));
}

#[test]
fn a_moved_scout_brings_home_what_it_carries_after_that() {
    let start = |bag| {
        let upgrades: &[(&str, u16)] = &[("crew", 1), ("bag", bag), ("sight", 9)];
        let mut game = strip("c..T...R..", upgrades);
        game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
        move_to(&mut game, 0, east(3)).unwrap();
        while view(&game).in_bags == 0 {
            game.advance(1);
        }
        game
    };
    // Away from home, and back.
    let mut game = start(0);
    game.advance(5);
    assert_eq!(doing(&game), [Doing::Carry]);
    move_to(&mut game, 0, east(6)).unwrap();
    // It turns around, and the relic is home after the way back.
    let crew = view(&game).crew;
    assert_eq!(
        (crew[0].doing, crew[0].done_in_ticks),
        (Doing::Go, Some(35))
    );
    assert_eq!(view(&game).home_in_ticks, Some(35 + 60));
    game.advance(35);
    assert_eq!((view(&game).crew[0].at, view(&game).home), (east(6), 0));
    game.advance(59);
    assert_eq!(view(&game).home, 0);
    game.advance(1);
    assert_eq!(view(&game).home, 1);

    // To ruins with a full bag: it comes back for what is there.
    let mut game = start(0);
    move_to(&mut game, 0, east(7)).unwrap();
    game.advance(40);
    let scout = &view(&game).crew[0];
    assert_eq!((scout.at, scout.doing), (east(7), Doing::Carry));
    assert_eq!(scout.order, Some(east(7)));
    game.advance(1000);
    assert_eq!((view(&game).home, view(&game).crew[0].order), (2, None));

    // With room, it digs there first.
    let mut game = start(1);
    move_to(&mut game, 0, east(7)).unwrap();
    game.advance(40);
    assert_eq!(doing(&game), [Doing::Dig]);
    game.advance(100);
    assert_eq!(view(&game).in_bags, 2);

    // Without the order, it goes home right away.
    let mut game = start(0);
    move_to(&mut game, 0, east(6)).unwrap();
    let tile = east(6);
    game.dispatch(Action::CancelOrder { tile }).unwrap();
    assert_eq!(doing(&game), [Doing::Carry]);
}

#[test]
fn a_moved_scout_unloads_on_your_land_on_the_way() {
    let mut game = strip("R..c..R", &[("crew", 1), ("sight", 9)]);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    move_to(&mut game, 0, east(3)).unwrap();
    while view(&game).in_bags == 0 {
        game.advance(1);
    }
    move_to(&mut game, 0, east(-3)).unwrap();
    assert_eq!(view(&game).home_in_ticks, Some(30));
    game.advance(30);
    assert_eq!((view(&game).home, doing(&game)), (1, vec![Doing::Fetch]));
    game.advance(30);
    assert_eq!(doing(&game), [Doing::Dig]);
}

#[test]
fn a_moved_scout_unloads_before_it_digs_on_your_land() {
    for bag in [0, 1] {
        let mut game = strip(
            "c..R...R",
            &[("crew", 1), ("bag", bag), ("ordered", 0), ("sight", 9)],
        );
        game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
        move_to(&mut game, 0, east(3)).unwrap();
        while view(&game).in_bags == 0 {
            game.advance(1);
        }
        game.state_mut().run.owned.insert(east(7));
        move_to(&mut game, 0, east(7)).unwrap();
        let home = u32::try_from(view(&game).home_in_ticks.unwrap()).unwrap();
        game.advance(home - 1);
        assert_eq!(view(&game).home, 0, "{bag}");
        game.advance(1);
        assert_eq!((view(&game).home, doing(&game)), (1, vec![Doing::Dig]));
    }
}

#[test]
fn a_moved_scout_that_goes_home_fetches_first_again() {
    let mut game = strip("c..R...", &[("crew", 1), ("sight", 9)]);
    while view(&game).in_bags == 0 {
        game.advance(1);
    }
    move_to(&mut game, 0, east(6)).unwrap();
    while doing(&game) != [Doing::Carry] {
        game.advance(1);
    }
    assert!(!game.scouts().crew[0].roams);
}

#[test]
fn a_moved_scout_stops_digging() {
    let mut game = strip("c.R...", &[("crew", 1), ("sight", 9)]);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    move_to(&mut game, 0, east(2)).unwrap();
    game.advance(50);
    assert_eq!(doing(&game), [Doing::Dig]);
    move_to(&mut game, 0, east(5)).unwrap();
    assert_eq!(doing(&game), [Doing::Go]);
    game.advance(30);
    assert_eq!(view(&game).crew[0].at, east(5));
    // The relic is still there.
    assert_eq!(game.loose(east(2)), Some(Loose { left: 1, all: 1 }));
    // Being sent to where it digs doesn't start that again.
    game.dispatch(Action::SetAutoScouts { on: true }).unwrap();
    while doing(&game) != [Doing::Dig] {
        game.advance(1);
    }
    game.advance(40);
    let left = view(&game).crew[0].done_in_ticks;
    move_to(&mut game, 0, east(2)).unwrap();
    assert_eq!(view(&game).crew[0].done_in_ticks, left);
}

#[test]
fn two_scouts_never_dig_out_the_same_relic() {
    let mut game = strip("c.R....", &[("crew", 2), ("sight", 9)]);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    move_to(&mut game, 0, east(2)).unwrap();
    game.advance(60);
    assert_eq!(doing(&game), [Doing::Dig, Doing::Idle]);
    move_to(&mut game, 1, east(2)).unwrap();
    game.advance(1000);
    assert_eq!((view(&game).home, view(&game).in_bags), (1, 0));
    assert_eq!(doing(&game), [Doing::Idle; 2]);
}

#[test]
fn a_moved_scout_digs_nothing_else_on_the_way() {
    // With room for more relics. The first ruin has another one.
    for auto in [true, false] {
        let mut game = strip("c.T.R...", &[("crew", 1), ("bag", 2), ("sight", 9)]);
        game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
        move_to(&mut game, 0, east(2)).unwrap();
        game.advance(60);
        game.dispatch(Action::SetAutoScouts { on: auto }).unwrap();
        move_to(&mut game, 0, east(7)).unwrap();
        // Right to the new place, past the other ruin.
        game.advance(50 - 1);
        let scout = &view(&game).crew[0];
        assert_eq!((view(&game).in_bags, scout.at), (0, east(6)), "{auto}");
    }
    // The same if it is on the way to more, with a relic in its bag.
    let mut game = strip("c.R..R...", &[("crew", 1), ("bag", 2), ("sight", 9)]);
    while view(&game).in_bags == 0 {
        game.advance(1);
    }
    assert_eq!(doing(&game), [Doing::Fetch]);
    move_to(&mut game, 0, east(8)).unwrap();
    assert_eq!(doing(&game), [Doing::Go]);
    game.advance(60);
    let scout = &view(&game).crew[0];
    assert_eq!((scout.at, scout.bag), (east(8), 1));
}

#[test]
fn a_moved_scout_takes_over_the_order_of_another() {
    let mut game = strip("c......", &[("crew", 2), ("sight", 9)]);
    move_to(&mut game, 0, east(6)).unwrap();
    game.advance(5);
    move_to(&mut game, 1, east(6)).unwrap();
    let orders: Vec<_> = view(&game).crew.iter().map(|scout| scout.order).collect();
    assert_eq!(orders, [None, Some(east(6))]);
    game.dispatch(Action::CancelOrder { tile: east(6) })
        .unwrap();
    assert_eq!(
        game.check(&Action::CancelOrder { tile: east(6) }).err(),
        Some(Reason::NotOrdered)
    );
}

#[test]
fn a_chosen_scout_needs_a_way() {
    let mut game = strip("c.~.R", ONE);
    move_to(&mut game, 0, east(1)).unwrap();
    game.advance(1000);
    assert_eq!(move_to(&mut game, 0, east(2)), Err(Reason::NoWay));
}

#[test]
fn a_chosen_scout_takes_an_order_that_waits() {
    let mut game = strip("R.c.....", &[("crew", 1), ("sight", 9)]);
    move_to(&mut game, 0, east(4)).unwrap();
    order(&mut game, east(-2)).unwrap();
    assert_eq!(view(&game).orders, [east(-2)]);
    move_to(&mut game, 0, east(-2)).unwrap();
    assert!(view(&game).orders.is_empty());
    assert_eq!(doing(&game), [Doing::Fetch]);
}

#[test]
fn without_the_upgrade_there_are_none() {
    let mut game = strip("c..R..", &[]);
    game.advance(10_000);
    assert_eq!(game.scouts_view(), None);
    assert!(game.scouts().is_none());
    assert_eq!(game.loose(east(3)), None);
    assert_eq!(order(&mut game, east(1)), Err(Reason::NoScouts));
    assert_eq!(
        game.dispatch(Action::OrderRuins).err(),
        Some(Reason::NoScouts)
    );
}

#[test]
fn a_scout_walks_to_the_nearest_dark_place_until_there_is_none() {
    let mut game = strip("c......", ONE);
    assert_eq!(doing(&game), [Doing::Explore]);
    game.advance(9);
    assert!(!game.is_revealed(east(2)));
    let diff = game.advance(1);
    assert!(diff.tiles.contains_key(&east(2)));
    game.advance(39);
    assert!(!game.is_revealed(east(6)));
    game.advance(1);
    assert!(game.is_revealed(east(6)));
    assert_eq!(doing(&game), [Doing::Idle]);
}

#[test]
fn loose_relics_count_when_they_are_home() {
    let mut game = strip("c.R", ONE);
    // Seen from the first tile, dug after 20 to 120, home after 140.
    game.advance(119);
    assert_eq!(doing(&game), [Doing::Dig]);
    game.advance(20);
    assert_eq!((view(&game).in_bags, view(&game).home), (1, 0));
    assert_eq!(view(&game).home_in_ticks, Some(1));
    assert_eq!(game.relics().from_scouts, 0);
    game.advance(1);
    assert_eq!((view(&game).in_bags, view(&game).home), (0, 1));
    assert_eq!(game.relics().from_scouts, 1);
    assert_eq!(game.loose(east(2)), Some(Loose { left: 0, all: 1 }));
    assert_eq!(doing(&game), [Doing::Idle]);
}

#[test]
fn the_second_relic_of_a_ruin_takes_twice_as_long() {
    let mut game = strip("c.T", ONE);
    game.advance(140);
    assert_eq!(view(&game).home, 1);
    // Two steps, 200 ticks and two steps.
    game.advance(239);
    assert_eq!(view(&game).home, 1);
    game.advance(1);
    assert_eq!(view(&game).home, 2);
}

#[test]
fn a_larger_bag_takes_both_at_once() {
    let mut game = strip("c.T", &[("crew", 1), ("bag", 1)]);
    game.advance(20 + 100 + 200 + 19);
    assert_eq!((view(&game).in_bags, view(&game).home), (2, 0));
    game.advance(1);
    assert_eq!(view(&game).home, 2);
    // From two ruins that are close to each other.
    let mut game = strip("c.RR", &[("crew", 1), ("bag", 1)]);
    game.advance(20 + 100 + 10 + 100 + 30);
    assert_eq!(view(&game).home, 2);
}

#[test]
fn speed_makes_both_parts_of_a_trip_shorter() {
    let mut game = strip("c.R", &[("crew", 1), ("walking", 1), ("digging", 1)]);
    game.advance(5 + 5 + 50 + 9);
    assert_eq!(view(&game).home, 0);
    game.advance(1);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn a_scout_explores_before_it_fetches_from_far_away() {
    // Ruins at 7 and the end at 12, which it sees from 11.
    let mut game = strip("c......R.....", ONE);
    game.advance(120);
    assert!(game.is_revealed(east(12)));
    assert_eq!((view(&game).in_bags, view(&game).home), (0, 0));
    game.advance(10_000);
    assert_eq!((view(&game).home, doing(&game)), (1, vec![Doing::Idle]));
    // For ruins that are a step nearer it is the other way round.
    let mut game = strip("c.....R......", ONE);
    game.advance(240);
    assert!(!game.is_revealed(east(12)));
    assert_eq!(view(&game).home, 1);
    game.advance(10_000);
    assert!(game.is_revealed(east(12)));
}

#[test]
fn without_auto_mode_scouts_only_follow_orders() {
    let auto = |game: &mut Game, on| game.dispatch(Action::SetAutoScouts { on }).unwrap();
    let mut game = strip("c....T..R", ONE);
    game.advance(15);
    auto(&mut game, false);
    assert!(!view(&game).auto);
    // To the end of its step, and no farther.
    game.advance(10_000);
    assert_eq!(
        (view(&game).crew[0].at, doing(&game)),
        (east(2), vec![Doing::Idle])
    );

    // It takes all of the ruins that it was sent to, and then waits at home.
    game.reveal_within(Hex::CENTRE, 20);
    order(&mut game, east(5)).unwrap();
    game.advance(10_000);
    assert_eq!((view(&game).home, doing(&game)), (2, vec![Doing::Idle]));
    // The choice stays in the save.
    let game = Game::load(game.data().clone(), &game.save());
    let mut game = game.unwrap();
    auto(&mut game, true);
    game.advance(10_000);
    assert_eq!(view(&game).home, 3);

    // Whoever digs already brings that home, and nothing more.
    let mut game = strip("c.T", &[("crew", 1), ("bag", 1)]);
    game.advance(50);
    assert_eq!(doing(&game), [Doing::Dig]);
    auto(&mut game, false);
    game.advance(10_000);
    assert_eq!((view(&game).home, doing(&game)), (1, vec![Doing::Idle]));
}

#[test]
fn far_ruins_can_have_more() {
    let upgrades = [("crew", 1), ("far_relics", 2)];
    let game = strip("c.....RR", &upgrades);
    assert_eq!(game.loose(east(6)), Some(Loose { left: 1, all: 1 }));
    assert_eq!(game.loose(east(7)), Some(Loose { left: 3, all: 3 }));
}

#[test]
fn an_order_into_the_fog_decides_where_to_explore() {
    for side in [-1, 1] {
        let mut game = strip("......c......", ONE);
        order(&mut game, east(side)).unwrap();
        // At most one step back first, and then it stays on that side.
        game.advance(80);
        assert!(game.is_revealed(east(6 * side)));
        assert!(!game.is_revealed(east(-4 * side)));
    }
}

#[test]
fn water_needs_a_bridge() {
    for land in ["c.~.R", "c.-.R"] {
        let mut game = strip(land, &[("crew", 1), ("climbing", 1)]);
        game.advance(1000);
        assert_eq!(view(&game).home, 0, "{land}");
        order(&mut game, east(1)).unwrap();
        game.advance(1000);
        assert_eq!(view(&game).crew[0].at, east(1), "{land}");
        assert_eq!(order(&mut game, east(2)), Err(Reason::NoWay), "{land}");
    }
    let mut game = strip("c.~.R", ONE);
    build_bridge(&mut game, east(2));
    game.advance(1000);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn a_scout_in_the_water_only_goes_home() {
    let mut game = strip("c.~....R", ONE);
    build_bridge(&mut game, east(2));
    game.advance(45);
    game.state_mut().run.buildings.clear();
    while view(&game).crew[0].at != east(2) {
        game.advance(1);
    }
    assert!(game.is_revealed(east(3)));
    assert_eq!(order(&mut game, east(3)), Err(Reason::NoWay));
    for on in [false, true] {
        game.dispatch(Action::SetAutoScouts { on }).unwrap();
    }
    game.advance(1000);
    assert_eq!(view(&game).home, 0);
    assert!(view(&game).crew[0].at.q < 2);
}

#[test]
fn it_is_known_when_a_scout_without_its_bridge_is_home() {
    let mut game = strip("c.~....T", &[("crew", 1), ("bag", 1)]);
    build_bridge(&mut game, east(2));
    while view(&game).in_bags == 0 {
        game.advance(1);
    }
    game.state_mut().run.buildings.clear();
    let ticks = view(&game).home_in_ticks.unwrap();
    game.advance(u32::try_from(ticks).unwrap() - 1);
    assert_eq!(view(&game).home, 0);
    game.advance(1);
    assert_eq!(view(&game).home, 2);
}

#[test]
fn a_bridge_can_begin_in_shallow_water_that_you_own() {
    let mut game = strip("c-~.R", ONE);
    build_bridge(&mut game, east(2));
    game.advance(1000);
    assert_eq!(view(&game).home, 0);
    game.state_mut().run.owned.insert(east(1));
    game.wake_scouts(1000);
    game.advance(1000);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn some_scouts_can_swim() {
    let swims = &[("crew", 1), ("swimming", 1)];
    for land in ["c.~.R", "c.-.R"] {
        let mut game = strip(land, swims);
        game.advance(1000);
        assert_eq!(view(&game).home, 1, "{land}");
    }
    // That doesn't get them over a mountain.
    let mut game = strip("c.^.R", swims);
    game.advance(1000);
    assert_eq!(view(&game).home, 0);
}

#[test]
fn scouts_swim_only_when_nothing_is_left_on_their_side() {
    // Ruins that they see from the start, but beyond where they go first, and a
    // lot to explore across the river.
    let land = format!("R.......c~{}", ".".repeat(40));
    let mut game = strip_of(deep(), &land, &[("crew", 1), ("swimming", 1), ("sight", 9)]);
    // There, digging, and back.
    game.advance(80 + 100 + 80);
    assert_eq!(view(&game).home, 1);
    assert!(!game.is_revealed(east(40)));
    game.advance(1000);
    assert!(game.is_revealed(east(40)));
}

#[test]
fn a_scout_with_room_left_does_not_swim_for_more() {
    // The nearest other ruins are across the river, and more are on this side.
    let upgrades = &[("crew", 1), ("swimming", 1), ("sight", 9), ("bag", 1)];
    let mut game = strip_of(deep(), "R.....cR~R", upgrades);
    // Digs next to the core, and goes home with one relic.
    game.advance(10 + 100 + 10);
    assert_eq!(view(&game).home, 1);
    // Then to the other end of its own side, and only then across.
    game.advance(60 + 100 + 60);
    assert_eq!(view(&game).home, 2);
    game.advance(1000);
    assert_eq!(view(&game).home, 3);
}

/// Swimming takes three times as long.
fn deep() -> GameData {
    let mut data = data();
    data.economy.scouts.swimming = 200;
    data
}

#[test]
fn swimming_is_slow_but_a_bridge_is_not() {
    let swims = &[("crew", 1), ("swimming", 1), ("sight", 9)];
    let trip = |game: &Game| game.trip(east(4)).unwrap().ticks;
    for land in ["c.~.R", "c.-.R"] {
        let mut game = strip_of(deep(), land, swims);
        // The way there and back, with one tile to swim each time.
        assert_eq!(trip(&game), 2 * 60 + 100, "{land}");
        if land.contains('~') {
            build_bridge(&mut game, east(2));
        } else {
            // It wades where the shallow water is yours.
            game.state_mut().run.owned.insert(east(2));
        }
        // Your land is nearer in the second case.
        let back = if land.contains('~') { 40 } else { 20 };
        assert_eq!(trip(&game), 40 + 100 + back, "{land}");
    }
}

#[test]
fn each_tile_says_how_long_it_takes() {
    let mut game = strip_of(
        deep(),
        "c~.^.",
        &[("crew", 1), ("swimming", 1), ("sight", 9)],
    );
    let times: Vec<_> = game.step_times(0).into_iter().collect();
    let time = |ticks, swims| StepTime {
        ticks,
        swims,
        dig_ticks: None,
    };
    // Not behind the mountain, where it can't go.
    assert_eq!(
        times,
        [
            (Hex::CENTRE, time(10, false)),
            (east(1), time(30, true)),
            (east(2), time(10, false))
        ]
    );
    assert!(game.step_times(1).is_empty());

    // In ruins also the next relic, until there is none left.
    let mut ruins = strip("cR", &[("crew", 1), ("sight", 9)]);
    let dig = |game: &Game| game.step_times(0)[&east(1)].dig_ticks;
    assert_eq!(dig(&ruins), Some(100));
    ruins.advance(1000);
    assert_eq!(dig(&ruins), None);

    // Into the water, out of it, and on land again.
    let swims = |game: &Game| view(game).crew[0].swims;
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    move_to(&mut game, 0, east(2)).unwrap();
    assert_eq!(swims(&game), (false, true));
    game.advance(30);
    assert_eq!(swims(&game), (true, false));
    game.advance(10);
    assert_eq!(swims(&game), (false, false));
}

#[test]
fn a_scout_walks_around_water_if_that_is_quicker() {
    let swims = &[("crew", 1), ("swimming", 1), ("sight", 9)];
    let mut game = strip_of(deep(), "c~.", swims);
    // Two steps through the water, or three over land.
    for tile in [Hex { q: 0, r: 1 }, Hex { q: 1, r: 1 }] {
        let plains = "plains".to_owned();
        game.state_mut().run.map.insert(tile, plains);
    }
    assert_eq!(
        game.ways(Hex::CENTRE).path(east(2)),
        [Hex { q: 0, r: 1 }, Hex { q: 1, r: 1 }, east(2)]
    );
    build_bridge(&mut game, east(1));
    assert_eq!(game.ways(Hex::CENTRE).path(east(2)), [east(1), east(2)]);
}

#[test]
fn a_scout_with_an_order_is_faster_until_it_is_home() {
    let quick = &[("crew", 1), ("ordered", 1), ("sight", 9)];
    let mut game = strip("c...T", quick);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    game.advance(1000);
    // It may have started to walk by itself, and is home again now.
    move_to(&mut game, 0, Hex::CENTRE).unwrap();
    game.advance(1000);
    assert_eq!(game.step_times(0)[&east(1)].ticks, 5);
    order(&mut game, east(4)).unwrap();
    // The two relics take two trips, and the second one longer to dig out.
    game.advance(20 + 100 + 20 + 20 + 200 + 19);
    assert_eq!(view(&game).home, 1);
    game.advance(1);
    assert_eq!(view(&game).home, 2);

    // By itself it takes twice as long.
    let mut game = strip("c...R", quick);
    game.advance(40 + 100 + 39);
    assert_eq!(view(&game).home, 0);
    game.advance(1);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn an_order_that_is_taken_back_makes_nobody_faster() {
    let mut game = strip("c...R", &[("crew", 1), ("ordered", 1), ("sight", 9)]);
    game.advance(40 + 100 + 5);
    assert_eq!(doing(&game), [Doing::Carry]);
    move_to(&mut game, 0, east(1)).unwrap();
    assert!(game.scouts().crew[0].hurries);
    let tile = east(1);
    game.dispatch(Action::CancelOrder { tile }).unwrap();
    game.advance(34);
    assert_eq!(view(&game).home, 0);
    game.advance(1);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn a_scout_without_its_bridge_stays_out_of_the_ocean() {
    let mut data = deep();
    let mut ocean = data.terrain["river"].clone();
    (ocean.water, ocean.scouts_swim) = (true, false);
    data.terrain.insert("ocean".to_owned(), ocean);
    let mut game = strip_of(data, "c.~.", ONE);
    for tile in [Hex { q: 2, r: -1 }, Hex { q: 3, r: -1 }] {
        let ocean = "ocean".to_owned();
        game.state_mut().run.map.insert(tile, ocean);
    }
    let home = game.way_back(east(3)).unwrap();
    assert_eq!(home.first(), Some(&east(2)));
}

#[test]
fn a_scout_comes_home_without_its_bridge() {
    for bag in [0, 1] {
        let mut game = strip("c.~....R", ONE);
        build_bridge(&mut game, east(2));
        // On the way to the ruins, or on the way back.
        game.advance(if bag == 0 { 45 } else { 185 });
        let scout = &view(&game).crew[0];
        assert!(scout.bag == bag && scout.at.q > 3, "{scout:?}");
        game.state_mut().run.buildings.clear();
        game.advance(1000);
        assert_eq!(view(&game).home, bag);
        assert_eq!(doing(&game), [Doing::Idle]);
        assert!(view(&game).crew[0].at.q < 2);
    }
}

#[test]
fn peaks_need_gear() {
    let mut game = strip("c.^.R", ONE);
    game.advance(1000);
    assert_eq!(view(&game).home, 0);
    assert!(!game.is_revealed(east(3)));
    assert_eq!(order(&mut game, east(2)), Err(Reason::NoWay));
    assert_eq!(game.trip(east(2)), None);
    let mut game = strip("c.^.R", &[("crew", 1), ("climbing", 1)]);
    game.advance(1000);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn two_scouts_never_do_the_same_thing() {
    let mut game = strip("R.c.R", &[("crew", 2)]);
    game.advance(140);
    assert_eq!(view(&game).home, 2);
    // Only one goes for the last ruin.
    let mut game = strip("c.R", &[("crew", 2)]);
    game.advance(60);
    assert_eq!(doing(&game), [Doing::Dig, Doing::Idle]);
}

#[test]
fn orders_wait_for_a_free_scout_and_can_be_taken_back() {
    let mut game = strip("c.R......", ONE);
    game.advance(50);
    assert_eq!(doing(&game), [Doing::Dig]);
    for steps in [0, 1, 3] {
        order(&mut game, east(steps)).unwrap();
    }
    assert_eq!(view(&game).orders, [east(0), east(1), east(3)]);
    assert_eq!(order(&mut game, east(1)), Err(Reason::AlreadyOrdered));
    assert_eq!(
        order(&mut game, east(2)),
        Err(Reason::TooManyOrders { most: 3 })
    );
    assert_eq!(order(&mut game, east(7)), Err(Reason::Hidden));

    let cancel = |tile| Action::CancelOrder { tile };
    game.dispatch(cancel(east(1))).unwrap();
    assert_eq!(
        game.dispatch(cancel(east(1))).err(),
        Some(Reason::NotOrdered)
    );
    assert_eq!(view(&game).orders, [east(0), east(3)]);
    // Home at 140, where the first order is done at once.
    game.advance(90);
    assert_eq!(view(&game).crew[0].order, Some(east(3)));
    game.dispatch(cancel(east(3))).unwrap();
    assert_eq!(view(&game).crew[0].order, None);
    game.advance(1000);
    assert_eq!((view(&game).home, doing(&game)), (1, vec![Doing::Idle]));
}

#[test]
fn a_scout_that_is_cut_off_leaves_orders_to_the_others() {
    let mut game = strip("R..c^..", &[("crew", 2)]);
    game.advance(50);
    // The first one is behind the peaks, and the second one digs.
    let crew = &mut game.state_mut().run.scouts.crew;
    crew[0] = Scout::new();
    crew[0].at = east(3);
    crew[1].task = Task::Dig { until: 1000 };
    order(&mut game, east(-1)).unwrap();
    game.advance(10);
    assert_eq!(view(&game).orders, [east(-1)]);
    assert_eq!(view(&game).crew[0].order, None);
}

#[test]
fn an_order_that_no_scout_can_reach_any_more_is_forgotten() {
    let mut game = strip("R..c^..", &[("crew", 2)]);
    game.advance(50);
    let crew = &mut game.state_mut().run.scouts.crew;
    crew[1].task = Task::Dig { until: 1000 };
    crew[0].task = Task::Dig { until: 1000 };
    order(&mut game, east(-1)).unwrap();
    // The way back is lost while they are behind the peaks.
    for scout in &mut game.state_mut().run.scouts.crew {
        *scout = Scout::new();
        scout.at = east(3);
    }
    game.advance(10);
    assert!(view(&game).orders.is_empty());
    assert!(view(&game).crew.iter().all(|scout| scout.order.is_none()));
}

#[test]
fn an_order_for_ruins_lasts_until_nothing_loose_is_left() {
    let mut game = strip("T......c.", &[("crew", 1), ("sight", 6)]);
    game.advance(10);
    game.dispatch(Action::OrderRuins).unwrap();
    assert_eq!(
        game.dispatch(Action::OrderRuins).err(),
        Some(Reason::NothingLoose)
    );
    game.advance(300);
    assert_eq!(view(&game).home, 1);
    assert_eq!(view(&game).crew[0].order, Some(east(-7)));
    game.advance(1000);
    assert_eq!(view(&game).home, 2);
    assert_eq!(view(&game).crew[0].order, None);
}

#[test]
fn the_estimate_for_a_trip_is_right() {
    let mut game = strip("cR", ONE);
    let trip = game.trip(east(1)).unwrap();
    // The step that the scout is on counts, too.
    assert_eq!((trip.ticks, trip.relics), (120, 1));
    game.advance(119);
    assert_eq!(view(&game).home, 0);
    game.advance(1);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn an_order_goes_to_the_one_that_is_there_first_after_turning_around() {
    let mut game = strip("......c......", &[("crew", 2), ("sight", 9)]);
    game.dispatch(Action::SetAutoScouts { on: false }).unwrap();
    move_to(&mut game, 0, east(-3)).unwrap();
    move_to(&mut game, 1, Hex::CENTRE).unwrap();
    game.advance(100);
    move_to(&mut game, 1, east(3)).unwrap();
    // Without an order, it only goes on to the next tile, and is free.
    let tile = east(3);
    game.dispatch(Action::CancelOrder { tile }).unwrap();
    game.advance(1);
    assert_eq!(game.trip(east(-1)).unwrap().ticks, 11);
    order(&mut game, east(-1)).unwrap();
    let crew = view(&game).crew;
    assert_eq!((crew[0].order, crew[1].order), (None, Some(east(-1))));
    assert_eq!(crew[1].done_in_ticks, Some(11));
}

#[test]
fn walking_takes_longer_far_from_your_land() {
    // 20 + 30 + 40 there, and 30 + 20 + 10 back.
    let mut game = slow_strip("c..R", &[("crew", 1), ("sight", 2)]);
    let trip = game.trip(east(3)).unwrap();
    assert_eq!((trip.ticks, trip.relics), (90 + 100 + 60, 1));
    let scout = &view(&game).crew[0];
    assert_eq!(
        (scout.next_in_ticks, scout.step_ticks),
        (Some(20), Some(20))
    );
    assert_eq!(scout.done_in_ticks, Some(90));
    game.advance(249);
    assert_eq!((view(&game).home, view(&game).home_in_ticks), (0, Some(1)));
    game.advance(1);
    assert_eq!(view(&game).home, 1);
}

#[test]
fn more_land_makes_scouts_quicker() {
    let mut game = slow_strip("c..R", &[("crew", 1), ("sight", 2)]);
    game.advance(5);
    game.state_mut().run.owned.insert(east(1));
    // The step that it is on takes as long as before.
    let scout = &view(&game).crew[0];
    assert_eq!(
        (scout.next_in_ticks, scout.step_ticks),
        (Some(15), Some(20))
    );
    assert_eq!(scout.done_in_ticks, Some(15 + 20 + 30));
    // Home is nearer, too.
    let trip = game.trip(east(3)).unwrap();
    assert_eq!(trip.ticks, 15 + 20 + 30 + 100 + 20 + 10);
}

#[test]
fn a_scout_explores_near_your_land_first() {
    let mut game = slow_strip("......c......", ONE);
    let walked = |game: &Game, steps| game.scouts().walked.contains(&east(steps));
    while !walked(&game, 3) && !walked(&game, -3) {
        game.advance(10);
    }
    assert!(walked(&game, 2) && walked(&game, -2));
    game.advance(1000);
    assert!(walked(&game, 5) && walked(&game, -5));
}

#[test]
fn a_scout_looks_for_other_land_if_its_goal_is_given_up() {
    let mut game = strip("c..R", ONE);
    game.state_mut().run.owned.insert(east(1));
    game.advance(30 + 100 + 10);
    assert_eq!(view(&game).crew[0].path, [east(1)]);
    game.state_mut().run.owned.remove(&east(1));
    game.advance(10);
    assert_eq!((view(&game).in_bags, view(&game).home), (1, 0));
    game.advance(10);
    assert_eq!((view(&game).in_bags, view(&game).home), (0, 1));
}

#[test]
fn what_is_in_the_bag_is_lost_when_setting_sail() {
    let mut game = strip("c.RR", ONE);
    game.advance(140 + 30 + 100);
    assert_eq!((view(&game).in_bags, view(&game).home), (1, 1));
    assert_eq!(game.state().meta.relics, 0);
    game.dispatch(Action::SetSail).unwrap();
    assert_eq!(game.state().meta.relics, 1);
    // Nobody walks between runs.
    let scouts = game.scouts().clone();
    game.advance(1000);
    assert_eq!(*game.scouts(), scouts);
}

#[test]
fn ruins_stay_until_both_parts_are_gone() {
    let mut game = strip("c.R", ONE);
    game.state_mut().run.claimed_ruins.insert(east(2));
    game.advance(119);
    assert_eq!(game.terrain(east(2)), "ruins");
    let diff = game.advance(1);
    assert_eq!(diff.tiles[&east(2)].terrain, "plains");
}

#[test]
fn rumours_show_the_nearest_ruins_from_the_start() {
    let game = strip("R....c...R.R", &[("crew", 1), ("rumours", 2)]);
    assert!(game.is_revealed(east(4)));
    assert!(game.is_revealed(east(-5)));
    assert!(!game.is_revealed(east(6)));
}

#[test]
fn land_on_a_trail_counts_as_nearer() {
    let steps = |upgrades| {
        let mut game = strip("c.....", upgrades);
        game.advance(1000);
        // The scout has never been on the last one.
        [4, 5].map(|tile| game.steps_beyond(east(tile)))
    };
    let [near, far] = steps(&[("crew", 1)]);
    assert_eq!(steps(&[("crew", 1), ("trails", 1)]), [near - 1, far]);
}

#[test]
fn a_castle_level_makes_nothing_cheaper_that_a_trail_already_did() {
    let reached = |upgrades| {
        let mut game = strip("c......", upgrades);
        game.advance(1000);
        game.next_level_reaches()
    };
    assert_eq!(reached(&[("crew", 1)]), [east(3)]);
    // The trail already gives the normal price to the third one.
    assert_eq!(reached(&[("crew", 1), ("trails", 1)]), [east(4)]);
}

/// The data of the game as it is now. What is tested with it holds for any
/// numbers.
fn shipped() -> GameData {
    GameData::parse(DataFiles {
        economy: include_str!("../../../../data/economy.toml"),
        terrain: include_str!("../../../../data/terrain.toml"),
        buildings: include_str!("../../../../data/buildings.toml"),
        maps: include_str!("../../../../data/maps.toml"),
        upgrades: include_str!("../../../../data/upgrades.toml"),
        costs: include_str!("../../../../data/costs.toml"),
        tables: include_str!("../../../../data/tables.toml"),
    })
    .unwrap()
}

/// With every upgrade for scouts.
fn on_island(data: &Arc<GameData>, seed: u32) -> Game {
    island_with(data, seed, |_, _| true)
}

/// With all levels of the upgrades for scouts that are wanted.
fn island_with(data: &Arc<GameData>, seed: u32, wanted: impl Fn(&str, &Scouting) -> bool) -> Game {
    let map = generate(&data.maps["first"], seed);
    let mut meta = Meta::new(data);
    for (id, upgrade) in &data.upgrades {
        if let Effect::Scouts(scouts) = &upgrade.effect
            && wanted(id, scouts)
        {
            let most = upgrade.costs.len().try_into().unwrap();
            meta.upgrades.insert(id.clone(), most);
        }
    }
    Game::on_map(data.clone(), "first", seed, map, BTreeSet::new(), meta)
}

#[test]
fn scouts_empty_the_whole_island_without_any_order() {
    let data = Arc::new(shipped());
    let first = &data.maps["first"];
    let seeds: Vec<u32> = first
        .later_seeds
        .iter()
        .copied()
        .chain([first.seed])
        .collect();
    std::thread::scope(|scope| {
        for seed in seeds {
            let data = &data;
            scope.spawn(move || {
                for (climbs, swims) in [(false, false), (true, false), (false, true)] {
                    one_scout_empties(data, seed, climbs, swims);
                }
            });
        }
    });
}

/// Within two weeks.
#[track_caller]
fn one_scout_empties(data: &Arc<GameData>, seed: u32, climbs: bool, swims: bool) {
    let mut game = island_with(data, seed, |id, scouts| {
        id == "scouts" || (climbs && scouts.climbing > 0) || (swims && scouts.swimming > 0)
    });
    assert_eq!(view(&game).crew.len(), 1);
    // A scout with nothing left to do never starts again by itself.
    for _ in 0..28 {
        game.advance(A_WEEK / 14);
        if doing(&game) == [Doing::Idle] {
            break;
        }
    }
    let ways = game.ways(Hex::CENTRE);
    let mut brought = 0;
    for (tile, terrain) in game.state().run.map.iter() {
        let Some(loose) = game.loose(*tile) else {
            continue;
        };
        // Without a bridge or swimming, the river is in the way, without the gear
        // the mountains are, and nothing else is.
        let in_reach = match terrain.as_str() {
            "ruins_across_river" => swims,
            "ruins_behind_peaks" => climbs,
            _ => true,
        };
        assert_eq!(ways.steps(*tile).is_some(), in_reach, "island {seed}");
        if in_reach {
            assert_eq!(loose.left, 0, "{tile:?} on island {seed}");
            brought += loose.all;
        }
    }
    assert_eq!(view(&game).home, brought);
    assert_eq!(doing(&game), [Doing::Idle]);
}

const A_WEEK: u32 = 7 * 24 * 60 * 60 * 10;

#[test]
fn everything_is_found_and_fetched_in_the_end() {
    let data = Arc::new(shipped());
    let first = &data.maps["first"];
    for seed in first
        .later_seeds
        .iter()
        .take(4)
        .copied()
        .chain([first.seed])
    {
        let mut game = on_island(&data, seed);
        assert_eq!(view(&game).crew.len(), 3);
        // The nearest part of the river.
        build_bridge(&mut game, Hex { q: -1, r: 3 });
        for _ in 0..20 {
            game.advance(A_WEEK / 20);
            let _ = game.dispatch(Action::OrderRuins);
        }
        let map = game.state().run.map.clone();
        let mut all = 0;
        for (tile, terrain) in map.iter() {
            if !data.terrain[terrain].blocked {
                assert!(game.is_revealed(*tile), "{tile:?} on island {seed}");
            }
            if let Some(loose) = game.loose(*tile) {
                assert_eq!(loose.left, 0, "{tile:?} on island {seed}");
                all += loose.all;
            }
        }
        assert_eq!(view(&game).home, all);
        assert_eq!(doing(&game), [Doing::Idle; 3]);
    }
}

#[test]
fn it_does_not_matter_in_how_many_pieces_time_passes() {
    let data = Arc::new(shipped());
    let orders = |game: &mut Game| {
        let _ = game.dispatch(Action::OrderRuins);
        // Any tile that is visible, a different one each time.
        let tick = usize::try_from(game.state().run.tick).unwrap();
        let tiles: Vec<Hex> = game.tiles().into_keys().collect();
        let _ = order(game, tiles[tick % tiles.len()]);
    };
    let mut random: u32 = 1;
    let mut next = |below: u32| {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random % below
    };
    for round in 0..12 {
        let seed = data.maps["first"].later_seeds[round];
        let mut whole = on_island(&data, seed);
        let mut split = on_island(&data, seed);
        for _ in 0..6 {
            let ticks = 1 + next(40_000);
            whole.advance(ticks);
            let mut left = ticks;
            while left > 0 {
                // Mostly large pieces, and some of a single tick.
                let most = if next(3) == 0 { 2 } else { 9000 };
                let piece = next(most).min(left - 1) + 1;
                split.advance(piece);
                left -= piece;
            }
            assert_eq!(whole.scouts(), split.scouts());
            orders(&mut whole);
            orders(&mut split);
        }
        assert_eq!(whole.save(), split.save());
        // On the way, in the middle of something.
        let loaded = Game::load(data.clone(), &whole.save()).unwrap();
        assert_eq!(loaded.scouts(), whole.scouts());
        let replayed = whole.replay().play(data.clone()).unwrap();
        assert_eq!(replayed.state_hash(), whole.state_hash());
    }
}

#[cfg(feature = "dev")]
#[test]
fn hurrying_brings_one_thing_home_without_time_passing() {
    let hurry = || Action::Cheat {
        cheat: crate::Cheat::HurryScouts,
    };
    let mut game = strip("c.T", ONE);
    game.advance(7);
    for home in [1, 2] {
        game.dispatch(hurry()).unwrap();
        assert_eq!((view(&game).home, game.state().run.tick), (home, 7));
    }
    // Nothing is left to do.
    game.dispatch(hurry()).unwrap();
    assert_eq!((view(&game).home, doing(&game)), (2, vec![Doing::Idle]));
    assert_eq!(
        strip("c.", &[]).dispatch(hurry()).err(),
        Some(Reason::NoScouts)
    );
}

#[test]
fn damaged_scouts_are_noticed() {
    let data = Arc::new(shipped());
    let mut game = on_island(&data, data.maps["first"].seed);
    game.advance(5000);
    assert_eq!(Game::scouts_problem(&data, &game.state().run), None);
    let good = game.scouts().clone();
    let damage: [fn(&mut Scouts); 4] = [
        |scouts| scouts.crew[0].at = east(99),
        |scouts| scouts.orders.push(east(99)),
        |scouts| {
            scouts.crew[0].task = Task::Walk {
                why: Why::Go,
                path: Vec::new(),
                since: 0,
                next: 9999,
            };
        },
        |scouts| {
            scouts.dug.insert(Hex::CENTRE, 1);
        },
    ];
    for change in damage {
        let mut scouts = good.clone();
        change(&mut scouts);
        *game.scouts_mut() = scouts;
        assert!(Game::load(data.clone(), &game.save()).is_err());
    }
}
