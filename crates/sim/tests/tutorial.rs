//! Someone who only does what the tutorial says must get through all of it.

use std::path::Path;

use hex_core::{Action, Cheat, Game, Hex};

const SECOND: u32 = 10;
const HOUR: u64 = 36_000;

fn start() -> Game {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&folder).unwrap();
    let seed = data.maps["first"].seed;
    Game::new(data, "first", seed).unwrap()
}

#[test]
fn following_the_tutorial_leads_to_the_second_run() {
    let mut game = start();
    let mut seen: Vec<(String, u64)> = Vec::new();
    while let Some(step) = game.tutorial().step {
        if seen.last().is_none_or(|(id, _)| *id != step.id) {
            seen.push((step.id.clone(), game.tick()));
        }
        assert!(game.tick() < 10 * HOUR, "stuck: {seen:?}");
        if step.number.is_none() {
            let step = step.id;
            game.dispatch(Action::DismissHint { step }).unwrap();
            continue;
        }
        let what = step.what.first().cloned().unwrap_or_default();
        let act = |tile: Hex| match step.action.unwrap() {
            "claim" => Action::Claim { tile },
            "claim_ruins" => Action::ClaimRuins { tile },
            "upgrade" => Action::Upgrade { tile },
            _ => Action::Build {
                tile,
                building: what.clone(),
            },
        };
        let mut actions: Vec<Action> = match step.action.unwrap() {
            "set_sail" => vec![Action::SetSail],
            "buy_upgrade" => vec![Action::BuyUpgrade {
                upgrade: what.clone(),
            }],
            "start_run" => vec![Action::StartRun {
                map: "first".to_owned(),
            }],
            _ => step.tiles.iter().copied().map(act).collect(),
        };
        // The tiles may be land to claim before building.
        actions.extend(step.tiles.iter().map(|&tile| Action::Claim { tile }));
        assert!(!actions.is_empty(), "{} doesn't say where", step.id);
        if !actions.into_iter().any(|a| game.dispatch(a).is_ok()) {
            game.advance(10 * SECOND);
        }
        if game.shrine().bonuses.income.timber > 0 && game.tick() == 0 {
            // The second run has begun.
            break;
        }
    }
    let order: Vec<&str> = seen.iter().map(|(id, _)| id.as_str()).collect();
    println!("{seen:?}");
    let expected = ["lumberjack", "quarry", "warehouse", "land", "level_3"];
    assert_eq!(order[..5], expected);
    assert_eq!(order.last(), Some(&"new_run"));
    assert_eq!(game.tick(), 0);
}

#[test]
fn the_way_to_ruins_never_leads_over_water_or_out_of_reach() {
    let mut game = start();
    let cheats = [
        Cheat::SetCoreLevel { level: 3 },
        Cheat::JumpInTutorial {
            step: "ruins".to_owned(),
        },
    ];
    for cheat in cheats {
        game.dispatch(Action::Cheat { cheat }).unwrap();
    }
    // Follows the outlined land, and looks at all of it on the way.
    for _ in 0..12 {
        let step = game.tutorial().step.unwrap();
        if step.id != "ruins" {
            break;
        }
        assert!(!step.tiles.is_empty());
        let view = game.view();
        for tile in &step.tiles {
            let terrain = view.tiles[tile].terrain.as_str();
            assert!(!["river", "ocean"].contains(&terrain), "{tile:?}");
            assert!(tile.distance(Hex::CENTRE) <= 4, "{tile:?}");
        }
        let tile = step.tiles[0];
        for action in [Action::Claim { tile }, Action::ClaimRuins { tile }] {
            let action = Box::new(action);
            let cheat = Cheat::Free { action };
            // Only one of them is possible.
            let _ = game.dispatch(Action::Cheat { cheat });
        }
    }
    assert_eq!(game.view().relics.ruins, 2);
}
