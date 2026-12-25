//! Saves that versions of the game have really made, opened with today's data.
//! They may lose their run, but never relics or gold.
//!
//! Add one after each change to the format, and leave the old ones as they are.

use std::path::Path;

use hex_core::{Action, Amount, Cheat, Effect, Game, GameData, Saved};

/// From before anybody counted what was spent, so today's prices decide.
const BEFORE_THE_LIFELINE: &str = include_str!("../../core/tests/saves/format-4.json");

/// With all relics and gold that were ever earned.
const SAVES: [(&str, u32, &str); 1] = [(
    include_str!("../../core/tests/saves/format-4-spent.json"),
    9,
    "0",
)];

fn data() -> GameData {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    hex_sim::load_data(&dir).unwrap()
}

/// Without its upgrades, a game shows everything that was ever earned.
fn earned(save: &str) -> (u32, Amount) {
    let opened = Game::open(data(), save, None);
    let rescued = opened.rescued.map(|rescued| rescued.saved);
    assert_ne!(rescued, Some(Saved::Nothing));
    let refunded = opened.game.refund().rescued.unwrap();
    (refunded.relics, refunded.gold)
}

#[test]
fn old_saves_keep_their_relics() {
    for (save, relics, gold) in SAVES {
        assert_eq!(earned(save), (relics, Amount::parse(gold).unwrap()));
    }
    let (relics, _) = earned(BEFORE_THE_LIFELINE);
    assert!(relics > 0);
}

/// The owner's own game is one of these. When the format changes on purpose,
/// this may start over with a new run.
#[test]
fn games_from_before_the_lifeline_go_on() {
    // Whether relics were given back on purpose since is another question.
    let mut same_shrine = data();
    same_shrine.economy.refunds = 0;
    let opened = Game::open(same_shrine, BEFORE_THE_LIFELINE, None);
    assert_eq!(opened.rescued, None);
    assert!(opened.game.tick() > 0);
}

#[test]
fn a_big_change_to_the_shrine_gives_relics_back() {
    let opened = Game::open(data(), BEFORE_THE_LIFELINE, None);
    let rescued = opened.rescued.unwrap();
    assert_eq!(rescued.saved, Saved::Refund);
    let (relics, _) = earned(BEFORE_THE_LIFELINE);
    assert_eq!(rescued.relics, relics);
}

#[test]
fn a_map_that_is_locked_again_is_named() {
    let mut data = data();
    let mut coast = data.maps["first"].clone();
    coast.name = Some("The coast".to_owned());
    data.maps.insert("coast".to_owned(), coast);
    let chart = data.upgrades.get_mut("sea_chart").unwrap();
    chart.effect = Effect::Map("coast".to_owned());
    let game = Game::new(data.clone(), "coast", 36).unwrap();
    let mut game = Game::load(data.clone(), &game.save()).unwrap();
    let upgrade = "sea_chart".to_owned();
    let cheat = Cheat::SetUpgrade { upgrade, level: 1 };
    game.dispatch(Action::Cheat { cheat }).unwrap();
    game.advance(6000);
    let opened = Game::open(data, "broken", Some(&game.lifeline()));
    let rescued = opened.rescued.unwrap();
    let locked = rescued.locked.unwrap();
    assert_eq!((&*locked.map, &*locked.upgrade), ("The coast", "Sea chart"));

    // Until then, the run can go on elsewhere, with everything it had.
    let mut game = opened.game;
    game.advance(10);
    let map = "first".to_owned();
    game.dispatch(Action::StartRun { map }).unwrap();
    assert_eq!(game.map_id(), "first");
    assert_eq!(*game.total_produced(), rescued.stock);
}
