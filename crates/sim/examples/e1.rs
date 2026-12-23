//! The native half of evaluation E1. Writes the input for the browser half to
//! a folder, and prints the results that don't need a browser.
//!
//! `cargo run --release -p hex-sim --example e1 -- <folder>`

use std::fmt::Write;
use std::path::Path;
use std::time::Instant;

use hex_core::{Action, Amount, Game, GameData, Hex, Reason, TICKS_PER_SECOND};
use hex_sim::{load_data, play_randomly, possible_actions};

const REPLAYS: u32 = 1000;
const TICKS_PER_DAY: u32 = 24 * 60 * 60 * 10;
/// A placeholder, until the game design says how long a run is.
const DAYS: u32 = 2;

fn main() {
    let folder = std::env::args().nth(1).expect("give an output folder");
    let folder = Path::new(&folder);
    let data = load_data(Path::new("data")).unwrap();

    replays(&data, folder);
    println!("\nbuys the first thing it can, never destroys:");
    let new_game = || Game::new(data.clone(), "first", data.maps["first"].seed).unwrap();
    let stuck = greedy(&data, new_game(), |_| true);
    println!("\nthe same, but the tutorial made it build one warehouse first:");
    let mut taught = new_game();
    let tile = Hex { q: 1, r: 0 };
    let building = "warehouse".to_owned();
    // Every run starts with this tile.
    let action = Action::Build { tile, building };
    while let Err(reason) = taught.check(&action) {
        assert!(matches!(reason, Reason::CannotAfford { .. }), "{reason:?}");
        taught.advance(10);
    }
    taught.dispatch(action).unwrap();
    greedy(&data, taught, |_| true);
    println!("\nthe same, but leaves out lumber mills and smelters:");
    let full = greedy(&data, new_game(), |building| {
        data.buildings[building].boosts.is_none()
    });
    println!();
    std::fs::write(folder.join("full.json"), full.save()).unwrap();
    integers(&data, &[("full map", &full), ("stuck bot", &stuck)]);

    let mut game = full;
    for _ in 0..3 {
        let start = Instant::now();
        game.advance(DAYS * TICKS_PER_DAY);
        println!(
            "native, {DAYS} days: {:.1} ms",
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}

/// Random runs of different lengths, on both maps and many layouts.
fn replays(data: &GameData, folder: &Path) {
    let mut lines = String::new();
    let (mut actions, mut ticks) = (0, 0);
    for index in 0..REPLAYS {
        let map = if index % 4 == 0 { "test" } else { "first" };
        let count = 20 + index % 180;
        let game = play_randomly(data, map, index, u64::from(index) + 1, count).unwrap();
        let replay = game.replay();
        actions += replay.steps.len();
        ticks += replay.ticks;
        writeln!(lines, "{}", replay.to_json()).unwrap();
    }
    std::fs::write(folder.join("replays.jsonl"), lines).unwrap();
    println!("{REPLAYS} replays: {actions} actions, {ticks} ticks");
}

/// Buys everything it can, every 10 minutes.
fn greedy(data: &GameData, mut game: Game, wants: impl Fn(&str) -> bool) -> Game {
    for day in 1..=DAYS {
        for _ in 0..24 * 6 {
            game.advance(TICKS_PER_DAY / 24 / 6);
            loop {
                let mut possible = possible_actions(&game, data, false);
                possible.retain(|action| match action {
                    Action::Destroy { .. } | Action::Surrender { .. } => false,
                    Action::Build { building, .. } => wants(building),
                    _ => true,
                });
                if possible.is_empty() {
                    break;
                }
                for action in possible {
                    // An earlier one may have used up the resources.
                    let _ = game.dispatch(action);
                }
            }
        }
        let view = game.view();
        let built = view.tiles.values().filter(|t| t.building.is_some());
        let total = game.total_produced();
        println!(
            "day {day}: {} buildings, timber cap {}, timber produced {}, income {}/s",
            built.count(),
            view.cap.timber,
            total.timber,
            view.income_per_second.timber
        );
    }
    game
}

/// Compares the integer simulation with one in double precision, which is
/// far more exact than the 0.1% that matters here.
fn integers(data: &GameData, idle: &[(&str, &Game)]) {
    let mut worst: f64 = 0.0;
    for choices in 0..20 {
        let replay = play_randomly(data, "first", choices, u64::from(choices) + 5000, 300)
            .unwrap()
            .replay();
        let mut game = Game::new(data.clone(), "first", choices).unwrap();
        let mut reference = Reference::new(&game);
        for step in replay.steps {
            reference.advance(&mut game, data, step.tick);
            let before = game.stock().clone();
            game.dispatch(step.action).unwrap();
            // Prices are the same in both.
            let after = game.stock();
            reference.stock[0] -= units(before.timber) - units(after.timber);
            reference.stock[1] -= units(before.stone) - units(after.stone);
            reference.stock[2] -= units(before.metal) - units(after.metal);
        }
        reference.advance(&mut game, data, replay.ticks);
        worst = worst.max(reference.error(&game));
    }
    println!(
        "integers, 20 random runs: worst error {:.7}%",
        worst * 100.0
    );

    // Idling at a full store, where the income rounds the most.
    for (name, start) in idle {
        let mut game = Game::load(data.clone(), &start.save()).unwrap();
        let mut reference = Reference::new(&game);
        let end = game.tick() + u64::from(DAYS * TICKS_PER_DAY);
        reference.advance(&mut game, data, end);
        println!(
            "integers, {DAYS} idle days, {name}: worst error {:.7}%",
            reference.error(&game) * 100.0
        );
        let (total, cap) = (game.total_produced(), game.view().cap);
        let caps = [cap.timber, cap.stone, cap.metal].map(units);
        let totals = [total.timber, total.stone, total.metal].map(units);
        for (((total, start), exact), cap) in totals
            .into_iter()
            .zip(reference.start)
            .zip(reference.produced)
            .zip(caps)
        {
            println!(
                "  gained {:.6}, exactly {exact:.6}, cap {cap}",
                total - start
            );
        }
    }
}

struct Reference {
    stock: [f64; 3],
    /// Total produced before the comparison.
    start: [f64; 3],
    produced: [f64; 3],
}

impl Reference {
    fn new(game: &Game) -> Reference {
        let list = |r: &hex_core::PerResource<Amount>| [r.timber, r.stone, r.metal].map(units);
        Reference {
            stock: list(game.stock()),
            start: list(game.total_produced()),
            produced: [0.0; 3],
        }
    }

    /// Advances both to `tick`.
    fn advance(&mut self, game: &mut Game, data: &GameData, tick: u64) {
        let view = game.view();
        let caps = [view.cap.timber, view.cap.stone, view.cap.metal].map(units);
        let core = &data.economy.core_income_per_second;
        let mut income = [core.timber, core.stone, core.metal].map(units);
        for placed in view.tiles.values().filter_map(|t| t.building.as_ref()) {
            if let Some(rate) = &data.buildings[&placed.building].produces_per_second {
                let factor = f64::from(placed.level) * (1.0 + f64::from(placed.boost) / 100.0);
                for (sum, rate) in income.iter_mut().zip([rate.timber, rate.stone, rate.metal]) {
                    *sum += units(rate) * factor;
                }
            }
        }
        let level = &data.economy.core_levels[usize::from(view.core.level) - 1];
        let income = income.map(|sum| sum * (1.0 + f64::from(level.income) / 100.0));
        let ticks = tick - game.tick();
        for _ in 0..ticks {
            let totals = self.stock.iter_mut().zip(&mut self.produced);
            for (((stock, produced), income), cap) in totals.zip(income).zip(caps) {
                let room = ((3.0 * cap - *stock) / (2.0 * cap)).clamp(0.0, 1.0);
                let received = income * room * room / TICKS_PER_SECOND as f64;
                *stock += received;
                *produced += received;
            }
        }
        game.advance(u32::try_from(ticks).unwrap());
    }

    /// Largest relative difference in what was produced since the start.
    fn error(&self, game: &Game) -> f64 {
        let total = game.total_produced();
        let totals = [total.timber, total.stone, total.metal].map(units);
        let gained = totals.into_iter().zip(self.start).map(|(t, s)| t - s);
        let pairs = gained.zip(self.produced);
        pairs
            .filter(|&(_, exact)| exact > 0.0)
            .map(|(actual, exact)| (actual / exact - 1.0).abs())
            .fold(0.0, f64::max)
    }
}

fn units(amount: Amount) -> f64 {
    amount.micros() as f64 / Amount::UNIT as f64
}
