//! The quick calls for searching must do exactly what the real ones do.

use std::path::Path;

use std::time::Duration;

use hex_core::{Action, Cheat, Game};
use hex_sim::bots::{HOUR, Taste, quick_plan};
use hex_sim::search::{Effort, Found, Rules, discover, follow, prove, search, simple_plan, start};

/// Who discovers the land plays a real run, always the same one, and starts
/// with fog also when it isn't the first.
#[test]
fn a_discovered_run_is_real_and_starts_in_the_fog() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&folder).unwrap();
    let later = start(&data, "first", &[("blessing", 1), ("lumber_mill", 1)], 1);
    for begin in [first_run(), later] {
        assert!(begin.tiles().len() < 60, "{}", begin.tiles().len());
        let rules = Rules {
            shortest: HOUR,
            longest: HOUR + 1200,
            ..Rules::ALWAYS
        };
        let ideas = [quick_plan(&data, &begin, 0.02, Taste::SHARP, HOUR)];
        let found = discover(&data, &begin, &ideas, rules, 20, 1);
        let again = discover(&data, &begin, &ideas, rules, 20, 1);
        assert_eq!(found.bought, again.bought);
        assert!(found.relics > 0);
        let mut game = begin;
        for (tick, action) in found.bought {
            game.advance(u32::try_from(tick - game.tick()).unwrap());
            game.dispatch(action).unwrap();
        }
        let left = found.game.tick() - game.tick();
        game.advance(u32::try_from(left).unwrap());
        assert_eq!(game.worth(), found.relics);
        assert!(game.tick() >= HOUR && game.tick() <= HOUR + 1200);
    }
}

fn first_run() -> Game {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&folder).unwrap();
    let seed = data.maps["first"].seed;
    Game::new(data, "first", seed).unwrap()
}

#[test]
fn a_followed_plan_is_a_real_run() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&folder).unwrap();
    let start = first_run();
    let plan = simple_plan(&data, &start, 0.02, Taste::SHARP, 3 * HOUR);
    for look in [1, 600] {
        let rules = Rules {
            look,
            ..Rules::ALWAYS
        };
        let (score, plan) = follow(&data, &start, &plan, rules, None);
        assert!(score.relics >= 3, "{score:?}");
        let found = Found {
            score,
            plan,
            tried: 1,
        };
        prove(&data, &start, &found, rules).unwrap();
    }
}

#[test]
fn quick_purchases_at_the_shrine_cost_the_same() {
    let mut real = first_run();
    let relics = Cheat::SetRelics { relics: 9 };
    for cheat in [relics, Cheat::SetSail] {
        real.dispatch(Action::Cheat { cheat }).unwrap();
    }
    let mut quick = real.clone();
    for upgrade in ["blessing", "supplies", "supplies", "smelter"] {
        let action = Action::BuyUpgrade {
            upgrade: upgrade.to_owned(),
        };
        real.dispatch(action.clone()).unwrap();
        quick.dispatch_quickly(&action).unwrap();
        assert_eq!(real.shrine(), quick.shrine());
        assert_eq!(real.view().relics, quick.view().relics);
    }
}

#[test]
fn replacing_a_building_and_a_least_length_are_real_too() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&folder).unwrap();
    let start = first_run();
    let mut plan = simple_plan(&data, &start, 0.02, Taste::SHARP, 4 * HOUR);
    // The first building goes up again near the end of the shortest run, after
    // something else stood there.
    let built = |action: &&Action| matches!(action, Action::Build { .. });
    let Some(Action::Build { tile, building }) = plan.iter().find(built).cloned() else {
        panic!("the bot builds something");
    };
    plan.insert(30, Action::Destroy { tile });
    plan.insert(31, Action::Build { tile, building });
    let rules = Rules {
        shortest: HOUR,
        ..Rules::ALWAYS
    };
    let (score, plan) = follow(&data, &start, &plan, rules, None);
    assert!(plan.contains(&Action::Destroy { tile }));
    assert!(score.ticks >= HOUR, "{score:?}");
    prove(
        &data,
        &start,
        &Found {
            score,
            plan: plan.clone(),
            tried: 1,
        },
        rules,
    )
    .unwrap();

    // Many small changes after each other, and still allowed.
    for seed in 0..4 {
        let effort = Effort {
            time: Duration::from_millis(500),
            threads: 2,
            heat: 0.3,
            seed,
        };
        let found = search(&data, &start, std::slice::from_ref(&plan), rules, effort);
        prove(&data, &start, &found, rules).unwrap();
    }
}

#[test]
fn a_run_with_a_goal_ends_when_it_is_there() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&folder).unwrap();
    let start = first_run();
    let ideas = [quick_plan(&data, &start, 0.02, Taste::SHARP, 5 * HOUR)];
    let rules = Rules {
        goal: 4,
        ..Rules::ALWAYS
    };
    let (score, _) = follow(&data, &start, &ideas[0], rules, None);
    assert!(score.relics >= 4, "{score:?}");
    let found = discover(&data, &start, &ideas, rules, 20, 1);
    assert!(found.sails && found.relics >= 4);
    assert!(found.game.tick() <= score.ticks);
}

#[test]
fn a_run_may_end_as_soon_as_it_is_long_enough() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&folder).unwrap();
    let start = first_run();
    let plan = simple_plan(&data, &start, 0.02, Taste::SHARP, 5 * HOUR);
    let (free, _) = follow(&data, &start, &plan, Rules::ALWAYS, None);
    let shortest = free.ticks + 600;
    let rules = Rules {
        shortest,
        ..Rules::ALWAYS
    };
    let (score, _) = follow(&data, &start, &plan, rules, None);
    // At worst the same relics, a minute later.
    let rate = f64::from(free.relics) * HOUR as f64 / shortest as f64;
    assert!(score.rate >= rate * 0.999, "{score:?} after {free:?}");
}
