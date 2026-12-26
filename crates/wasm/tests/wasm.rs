//! Runs in Node with `wasm-pack test --node crates/wasm`.
#![cfg(target_arch = "wasm32")]

use hex_wasm::WasmGame;
use wasm_bindgen::JsError;
use wasm_bindgen_test::wasm_bindgen_test;

#[path = "../../core/tests/golden/mod.rs"]
mod golden;

#[wasm_bindgen_test]
fn golden_replays_end_in_the_same_state() {
    golden::check_replays();
}

#[wasm_bindgen_test]
fn the_wrapper_plays_saves_and_loads() -> Result<(), JsError> {
    let mut game = WasmGame::new("first", None)?;
    let claim = r#"{"type":"claim","tile":"-1,1"}"#;
    let refused = game.dispatch(r#"{"type":"upgrade","tile":"0,0"}"#)?;
    assert!(
        refused.starts_with(r#"{"Err":{"type":"cannot_afford""#),
        "{refused}"
    );

    let diff = game.advance(200)?;
    assert!(diff.contains(r#""tick":200"#), "{diff}");
    assert!(game.check(claim)?.starts_with(r#"{"Ok":"#));
    let done = game.dispatch(claim)?;
    assert!(
        done.contains(r#""-1,1":{"terrain":"forest","owned":true"#),
        "{done}"
    );

    let loaded = WasmGame::load(&game.save())?;
    assert_eq!(loaded.state_hash(), game.state_hash());
    let replayed = WasmGame::play_replay(&game.replay())?;
    assert_eq!(replayed.view()?, game.view()?);

    let imported = WasmGame::import_save(&game.export_save())?;
    assert_eq!(imported.state_hash(), game.state_hash());
    assert!(WasmGame::import_save("nonsense").is_err());
    let from_json = WasmGame::import_save(&game.save());
    assert_eq!(from_json.is_ok(), cfg!(feature = "dev"));

    let opened = WasmGame::open(&game.save(), None)?;
    assert_eq!(opened.rescued()?, "null");
    let cut = &game.save()[..100];
    let rescued = WasmGame::open(cut, Some(game.lifeline()))?;
    assert!(rescued.rescued()?.contains(r#""saved":"upgrades""#));
    let new = WasmGame::open(cut, None)?;
    assert!(new.rescued()?.contains(r#""saved":"nothing""#));
    assert!(WasmGame::import_save(&WasmGame::pack_save(cut)).is_err());
    let newer = game.save().replacen(r#""version":4"#, r#""version":5"#, 1);
    let imported = WasmGame::import_save(&WasmGame::pack_save(&newer))?;
    assert!(imported.rescued()?.contains(r#""saved":"upgrades""#));

    // The released game doesn't know what a cheat is.
    let cheat = r#"{"type":"cheat","cheat":{"type":"reveal_all"}}"#;
    assert_eq!(game.dispatch(cheat).is_ok(), cfg!(feature = "dev"));
    // But it goes on with a run in which a dev build has used one.
    let step = format!(r#""steps":[{{"tick":0,"action":{cheat}}},"#);
    let cheated = game.save().replacen(r#""steps":["#, &step, 1);
    assert_ne!(cheated, game.save());
    assert!(WasmGame::load(&cheated).is_ok());

    // The first run has to be worth 3 relics. Only the highest core level gives that many alone, with a cheat.
    let sail = r#"{"type":"set_sail"}"#;
    let start = r#"{"type":"start_run","map":"first"}"#;
    assert!(game.dispatch(sail)?.contains(r#""type":"too_few_relics""#));
    let not_ended = r#""problem":{"type":"run_not_ended"}"#;
    assert!(game.shrine()?.contains(not_ended));
    let cheat = r#"{"type":"cheat","cheat":{"type":"set_core_level","level":5}}"#;
    if cfg!(feature = "dev") {
        game.dispatch(cheat)?;
        assert!(game.dispatch(sail)?.contains(r#""type":"no_harbour""#));
        let place = r#"{"type":"place","tile":"3,-1","building":"harbour","level":1}"#;
        game.dispatch(&format!(r#"{{"type":"cheat","cheat":{place}}}"#))?;
        assert!(game.dispatch(sail)?.contains(r#""ended":true"#));
        assert!(game.shrine()?.contains(r#""affordable":true"#));
        assert!(game.dispatch(start)?.starts_with(r#"{"Ok":{"tick":0"#));
    } else {
        assert!(game.dispatch(start)?.contains(r#""type":"run_not_ended""#));
    }

    assert!(WasmGame::load("nonsense").is_err());
    assert!(WasmGame::new("nowhere", None).is_err());
    assert!(game.dispatch("nonsense").is_err());
    Ok(())
}
