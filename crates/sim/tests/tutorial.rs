//! Someone who only does what the tutorial says must get through all of it.

use std::path::Path;

use hex_core::{Action, Game, Hex};

const SECOND: u32 = 10;
const HOUR: u64 = 36_000;

fn start() -> Game {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let text = std::fs::read_to_string(folder.join("tutorial.toml")).unwrap();
    let data = hex_sim::load_data(&folder).unwrap();
    let data = data.with_tutorial(&text).unwrap();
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
        let what = step.what.unwrap_or_default();
        let act = |tile: Hex| match step.action.unwrap() {
            "claim" => Action::Claim { tile },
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
