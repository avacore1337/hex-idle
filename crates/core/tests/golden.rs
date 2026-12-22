#[path = "golden/mod.rs"]
mod golden;

#[test]
fn golden_replays_end_in_the_same_state() {
    golden::check_replays();
}
