//! One page about how fast the game goes, measured with bots.

use std::fmt::Write;
use std::path::Path;
use std::thread;

use hex_core::{Amount, GameData, PerResource};

use crate::bots::{HOUR, Habits, Log, MINUTE, Plan, Presence, Sailing, Sample, Style, play, units};
use crate::parquet::{self, Column};

/// A first run is worth ending at this many relics.
const ENOUGH: u32 = 4;
/// What the best first run should give, for a player in a hurry and for one
/// who also claims the near ruins.
const FIRST_RELICS: std::ops::RangeInclusive<u32> = 3..=9;
const GOOD: &str = "good player";
const PRODUCTION: &str = "production-heavy";
const STORAGE: &str = "storage-heavy";
const CASUAL: &str = "casual";
const CARELESS: &str = "careless";
/// How much a planner values storage.
const STORAGE_LEVELS: [(&str, f64); 6] = [
    (PRODUCTION, 0.0),
    ("storage ×0.5", 0.25),
    (GOOD, 0.5),
    ("storage ×2", 1.0),
    ("storage ×4", 2.0),
    (STORAGE, 8.0),
];
const RUN_MINUTES: [u64; 9] = [30, 60, 120, 180, 240, 360, 480, 720, 1440];
const CARELESS_PLAYERS: u64 = 5;
/// Three players who play until they have won.
const ACTIVE_CAREER: &str = "wins, always there";
const IDLE_CAREER: &str = "wins, semi-idle";
const CASUAL_CAREER: &str = "wins, looks in";
/// The upgrade that wins the game.
const GOAL: &str = "sea_chart";
/// How many times as long as the others they play.
const CAREER: u64 = 4;

pub struct Report {
    pub text: String,
    logs: Vec<(String, Log)>,
}

/// Lets all bots play for `ticks`, and describes what happened.
///
/// # Panics
///
/// If the map doesn't exist.
pub fn write(data: &GameData, map: &str, ticks: u64) -> Report {
    let logs = play_all(data, map, ticks);
    let first_sail = data.economy.sail.first;
    let text = Page {
        logs: &logs,
        ticks,
        first_sail,
    }
    .write();
    Report { text, logs }
}

fn play_all(data: &GameData, map: &str, ticks: u64) -> Vec<(String, Log)> {
    let plan = |style| Plan {
        style,
        buys_levels: false,
        presence: Presence::Always,
        sailing: Sailing::Never,
        ticks,
    };
    let good = plan(Style::Planner { storage: 0.5 });
    let mut plans: Vec<(String, Plan)> = Vec::new();
    for (name, storage) in STORAGE_LEVELS {
        plans.push((name.to_owned(), plan(Style::Planner { storage })));
    }
    let presence = Presence::Sometimes(Habits::LOOKS_IN);
    plans.push((CASUAL.to_owned(), Plan { presence, ..good }));
    for choices in 1..=CARELESS_PLAYERS {
        let name = format!("{CARELESS} {choices}");
        plans.push((name, plan(Style::Careless { choices })));
    }
    for minutes in RUN_MINUTES {
        let sailing = Sailing::Every(minutes * MINUTE);
        let every = Plan { sailing, ..good };
        plans.push((interval(minutes), every));
    }
    for (name, presence) in [
        (ACTIVE_CAREER, Presence::Always),
        (IDLE_CAREER, Presence::Sometimes(Habits::SEMI_IDLE)),
        (CASUAL_CAREER, Presence::Sometimes(Habits::LOOKS_IN)),
    ] {
        let career = Plan {
            presence,
            sailing: Sailing::Towards(GOAL),
            ticks: ticks * CAREER,
            ..good
        };
        plans.push((name.to_owned(), career));
    }
    // In this order whichever finishes first, so the report is always the same.
    thread::scope(|scope| {
        let started: Vec<_> = plans
            .into_iter()
            .map(|(name, plan)| (name, scope.spawn(move || play(data, map, plan))))
            .collect();
        started
            .into_iter()
            .map(|(name, bot)| (name, bot.join().expect("a bot failed")))
            .collect()
    })
}

fn interval(minutes: u64) -> String {
    format!("sails every {}", time(minutes * MINUTE))
}

struct Page<'a> {
    logs: &'a [(String, Log)],
    ticks: u64,
    /// The relics that the first run needs before it can end.
    first_sail: u32,
}

/// Whether a target was met, or `None` if this length can't tell.
type Verdict = Option<bool>;

impl Page<'_> {
    fn log(&self, name: &str) -> &Log {
        let found = self.logs.iter().find(|(other, _)| other == name);
        &found.expect("every bot has played").1
    }

    fn careless(&self) -> impl Iterator<Item = &Log> {
        let careless = |(name, _): &&(String, Log)| name.starts_with(CARELESS);
        self.logs.iter().filter(careless).map(|(_, log)| log)
    }

    /// In the middle of all careless players. Those who never get there count
    /// as slower than all others.
    fn careless_time(&self) -> Option<u64> {
        let mut times: Vec<u64> = self
            .careless()
            .map(|log| log.time_to(ENOUGH).unwrap_or(u64::MAX))
            .collect();
        times.sort_unstable();
        times
            .get(times.len() / 2)
            .copied()
            .filter(|&t| t < u64::MAX)
    }

    fn best_first_run(&self) -> (&str, Option<u64>) {
        let planners = STORAGE_LEVELS.map(|(name, _)| (name, self.log(name).time_to(ENOUGH)));
        let best = planners
            .into_iter()
            .min_by_key(|(_, t)| t.unwrap_or(u64::MAX));
        best.expect("there are planners")
    }

    fn write(&self) -> String {
        let mut out = String::from("# Pacing report\n\n");
        let days = time(self.ticks);
        // Writing to a string can't fail.
        let _ = writeln!(
            out,
            "Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for {days} of game time each. They follow simple rules, so read this as direction, not proof.\n"
        );
        self.careers(&mut out);
        self.first_runs(&mut out);
        self.sources(&mut out);
        self.storage(&mut out);
        self.resets(&mut out);
        self.targets(&mut out);
        out
    }

    fn careers(&self, out: &mut String) {
        out.push_str("## From the first run to winning\n\nThese players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Two of them sleep from 23 to 7 and begin at 19. Both leave once nothing made a noticeable difference for a few minutes. The semi-idle one is back after an hour. The one who looks in also leaves after an hour of playing, and stays away for two hours or more, and longer each time as income grows less. The numbers are in `Habits` in `bots.rs`.\n\n| Player | Wins after | × always there | Runs | Present | Sessions a day | Longest break |\n|---|---|---|---|---|---|---|\n");
        let players = [
            (ACTIVE_CAREER, "always there"),
            (IDLE_CAREER, "semi-idle"),
            (CASUAL_CAREER, "looks in"),
        ];
        let fastest = self.log(ACTIVE_CAREER).finished;
        for (name, who) in players {
            let log = self.log(name);
            let times = log.finished.zip(fastest);
            let _ = writeln!(
                out,
                "| {who} | {} | {} | {} | {:.0}% | {} | {} |",
                maybe(log.finished),
                times.map_or("-".to_owned(), |(own, fastest)| {
                    format!("{:.1}", own as f64 / fastest as f64)
                }),
                log.sailed.len(),
                100.0 * log.share_present(),
                log.sessions_per_day()
                    .map_or("-".to_owned(), |count| format!("{count:.1}")),
                log.breaks().into_iter().max().map_or("-".to_owned(), time),
            );
        }
        out.push_str("\nEach run is its length and its relics.\n\n");
        for (name, who) in players {
            let runs = self.log(name).sailed.iter();
            let runs: Vec<String> = runs
                .map(|run| format!("{}: {}", time(run.ticks), run.relics))
                .collect();
            let _ = writeln!(out, "- **{who}:** {}", runs.join(", "));
        }
        out.push('\n');
    }

    fn first_runs(&self, out: &mut String) {
        out.push_str("## One long run, without sailing\n\n");
        let _ = writeln!(
            out,
            "| Bot | {ENOUGH} relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |\n|---|---|---|---|---|---|---|---|---|"
        );
        for (name, log) in self.logs {
            let other = ["sails", "storage ×", "goes to"];
            if other.iter().any(|start| name.starts_with(start)) {
                continue;
            }
            let last = log.samples.last().expect("every bot takes samples");
            let _ = write!(out, "| {name} | {} |", maybe(log.time_to(ENOUGH)));
            for hours in [1, 4, 12] {
                let _ = write!(
                    out,
                    " {} |",
                    self.at(log, hours * HOUR)
                        .map_or("-".to_owned(), |s| s.relics.to_string())
                );
            }
            let early = log.events.iter().filter(|e| e.tick <= HOUR).count();
            let _ = writeln!(
                out,
                " {} | {} | {} | {early} |",
                last.relics, last.tiles, last.core_level
            );
        }
        out.push_str(
            "\nThe good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one looks in now and then, as above. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.\n\n",
        );
    }

    fn at<'l>(&self, log: &'l Log, tick: u64) -> Option<&'l Sample> {
        let mut first = log.samples.iter().take_while(|s| s.run == 1);
        first.find(|s| s.tick == tick && tick <= self.ticks)
    }

    fn sources(&self, out: &mut String) {
        out.push_str("## Where the good player's relics come from\n\n| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |\n|---|---|---|---|---|---|---|---|\n");
        for hours in [1, 2, 4, 8, 12, 24, 48] {
            if let Some(s) = self.at(self.log(GOOD), hours * HOUR) {
                let churches = s.relics - s.from_core - s.from_ruins - s.from_scouts;
                let _ = writeln!(
                    out,
                    "| {hours}h | {} | {} | {churches} | {} | {} | {} | {} |",
                    s.from_core,
                    s.from_ruins,
                    short(s.income.timber),
                    short(s.income.stone),
                    short(s.income.metal),
                    short(s.income.food)
                );
            }
        }
        out.push('\n');
    }

    fn storage(&self, out: &mut String) {
        out.push_str("## Is storage worth it?\n\nThe same player, valuing storage more and more.\n\n| Bot | ");
        let _ = writeln!(
            out,
            "{ENOUGH} relics after | Relics at the end | Warehouses at the end |\n|---|---|---|---|"
        );
        for (name, _) in STORAGE_LEVELS {
            let log = self.log(name);
            let last = log.samples.last().map_or(0, |s| s.relics);
            let warehouses = log.buildings.get("warehouse").copied().unwrap_or(0);
            let _ = writeln!(
                out,
                "| {name} | {} | {last} | {warehouses} of {} tiles |",
                maybe(log.time_to(ENOUGH)),
                log.tiles
            );
        }
        out.push('\n');
    }

    fn resets(&self, out: &mut String) {
        let _ = writeln!(
            out,
            "## When to sail\n\nThe good player sails again and again, and buys the cheapest upgrades in between. Total over {}.\n\n| Planned run | Real average | Runs | Relics in all | First run | Last run |\n|---|---|---|---|---|---|",
            time(self.ticks)
        );
        for minutes in RUN_MINUTES {
            let log = self.log(&interval(minutes));
            let relics = |run: Option<&crate::bots::EndedRun>| {
                run.map_or("-".to_owned(), |run| run.relics.to_string())
            };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} |",
                time(minutes * MINUTE),
                maybe(average_run(log)),
                log.sailed.len(),
                log.collected(),
                relics(log.sailed.first()),
                relics(log.sailed.last())
            );
        }
        out.push('\n');
    }

    fn targets(&self, out: &mut String) {
        out.push_str("## Targets from `DESIGN.md`\n\n| Target | Measured | Met |\n|---|---|---|\n");
        for (target, measured, met) in self.verdicts() {
            let met = met.map_or("can't tell", |met| if met { "yes" } else { "**no**" });
            let _ = writeln!(out, "| {target} | {measured} | {met} |");
        }
    }

    fn verdicts(&self) -> Vec<(&'static str, String, Verdict)> {
        let good = self.log(GOOD);
        let first = good.samples.iter().take_while(|s| s.run == 1);
        let possible = first
            .into_iter()
            .find(|s| s.relics >= self.first_sail && s.harbour_allowed)
            .map(|s| s.tick);
        let (best_name, best) = self.best_first_run();
        let mut all = vec![
            self.extremes(),
            self.stuck(),
            (
                "A careless player gets 4 relics within 4× the best time",
                format!(
                    "{}, against {} for the best ({best_name})",
                    maybe(self.careless_time()),
                    maybe(best)
                ),
                best.and_then(|best| self.within(self.careless_time(), 0, 4 * best)),
            ),
            (
                "The first reset is possible after 60 to 120 minutes",
                format!("{} for the good player", maybe(possible)),
                self.within(possible, HOUR, 2 * HOUR),
            ),
        ];
        let career = self.log(CASUAL_CAREER);
        let day = 24 * HOUR;
        // Never is too late, but only if they played long enough to know.
        let latest = 7 * day;
        let judge = |met: &dyn Fn(u64) -> bool| match career.finished {
            Some(time) => Some(met(time)),
            None => (self.ticks * CAREER >= latest).then_some(false),
        };
        all.push((
            "A player who looks in now and then wins after 4 to 7 days",
            maybe(career.finished),
            judge(&|time| (4 * day..=latest).contains(&time)),
        ));
        all.push((
            "That takes 12 to 14 runs",
            format!("{} runs", career.sailed.len()),
            judge(&|_| (12..=14).contains(&career.sailed.len())),
        ));
        all.extend(self.best_reset());
        all.extend(self.waits());
        all.push(self.visits());
        all.push(self.variety());
        all.push(self.claims());
        let most = self.logs.iter().flat_map(|(_, log)| &log.samples);
        let most = most.map(|s| largest(&s.stock).max(largest(&s.cap))).max();
        let most = most.unwrap_or(Amount::ZERO);
        all.push((
            "No amount can exceed 1e12 units",
            format!("the most in store was {}", short(most)),
            Some(most < Amount::MAX),
        ));
        all
    }

    /// Never is too late, but only if the bots played long enough to know.
    fn within(&self, time: Option<u64>, from: u64, until: u64) -> Verdict {
        match time {
            Some(time) => Some((from..=until).contains(&time)),
            None => (self.ticks >= until).then_some(false),
        }
    }

    fn extremes(&self) -> (&'static str, String, Verdict) {
        let time_of = |name| self.log(name).time_to(ENOUGH);
        let good = time_of(GOOD);
        let slower = |name| {
            let (good, other) = (good? as f64, time_of(name)? as f64);
            Some((other / good - 1.0) * 100.0)
        };
        let describe = |name| match slower(name) {
            Some(percent) => format!("{name} takes {percent:+.0}% time"),
            None => format!("{name} never gets there"),
        };
        let met = |name| slower(name).is_none_or(|percent| percent >= 15.0);
        (
            "Mixed play is at least 15% faster than production-heavy and storage-heavy play",
            format!("{}, {}", describe(PRODUCTION), describe(STORAGE)),
            good.map(|_| met(PRODUCTION) && met(STORAGE)),
        )
    }

    fn stuck(&self) -> (&'static str, String, Verdict) {
        let stuck: Vec<String> = [PRODUCTION, STORAGE]
            .into_iter()
            .filter_map(|name| {
                let (_, tick) = self.log(name).stuck?;
                Some(format!("{name} after {}", time(tick)))
            })
            .collect();
        let measured = if stuck.is_empty() {
            "neither did".to_owned()
        } else {
            stuck.join(", ")
        };
        (
            "Neither extreme gets stuck",
            measured,
            Some(stuck.is_empty()),
        )
    }

    /// The moment in the first run with the most relics per hour, and what
    /// missing it costs.
    fn best_reset(&self) -> Vec<(&'static str, String, Verdict)> {
        let logs = RUN_MINUTES.map(|minutes| self.log(&interval(minutes)));
        // The longest of equally good ones. A run can last longer than planned,
        // because nobody sails without a relic.
        let best = logs.into_iter().max_by_key(|log| log.collected());
        let length = best.and_then(average_run);

        let samples = &self.log(GOOD).samples;
        let rate = |s: &Sample| f64::from(s.relics) / s.tick.max(1) as f64;
        let possible = samples.iter().filter(|s| s.harbour_allowed);
        let peak = possible.max_by(|a, b| rate(a).total_cmp(&rate(b)));
        let peak = peak.filter(|s| s.relics > 0);
        let loss = |factor: f64| {
            let peak = peak?;
            let wanted = (peak.tick as f64 * factor) as u64;
            let sample = samples.iter().rfind(|s| s.tick <= wanted)?;
            // Without a harbour nobody can leave, so all of it is lost.
            let kept = if sample.harbour_allowed {
                rate(sample) / rate(peak)
            } else {
                0.0
            };
            (wanted <= self.ticks).then_some((1.0 - kept) * 100.0)
        };
        let percent = |loss: Option<f64>| loss.map_or("unknown".to_owned(), |l| format!("{l:.0}%"));
        let (early, late) = (loss(0.8), loss(1.2));
        vec![
            (
                "The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics",
                format!(
                    "most relics per hour at {}, with {} relics",
                    maybe(peak.map(|sample| sample.tick)),
                    peak.map_or(0, |sample| sample.relics)
                ),
                self.within(peak.map(|s| s.tick), HOUR, 2 * HOUR)
                    .map(|in_time| {
                        in_time && peak.is_some_and(|s| FIRST_RELICS.contains(&s.relics))
                    }),
            ),
            (
                "Missing the best reset time by 20% costs less than 10%",
                format!("{} when early, {} when late", percent(early), percent(late)),
                early.zip(late).map(|(e, l)| e < 10.0 && l < 10.0),
            ),
            (
                "Over many runs, the best reset time stays above 1 hour",
                format!("runs of {} on average", maybe(length)),
                length.map(|length| length > HOUR),
            ),
        ]
    }

    /// The longest time without a purchase, from the start of the first run.
    fn longest_wait(&self, until: u64) -> u64 {
        let mut ticks = vec![0];
        let events = self.log(GOOD).events.iter().map(|event| event.tick);
        ticks.extend(events.take_while(|&tick| tick <= until));
        ticks.push(until);
        let longest = ticks.windows(2).map(|pair| pair[1] - pair[0]).max();
        longest.unwrap_or(until)
    }

    fn waits(&self) -> [(&'static str, String, Verdict); 2] {
        let row = |target, until, most| {
            let longest = self.longest_wait(until);
            let measured = format!("{} s", longest / (MINUTE / 60));
            let known = self.ticks >= until;
            (target, measured, known.then_some(longest < most))
        };
        [
            row(
                "The longest wait for a purchase is under 3 minutes in the first 30 minutes",
                30 * MINUTE,
                3 * MINUTE,
            ),
            row(
                "The first hour is active: never 5 minutes without a purchase",
                HOUR,
                5 * MINUTE,
            ),
        ]
    }

    fn visits(&self) -> (&'static str, String, Verdict) {
        // The first session is the one that starts the game.
        let visits = self.log(CASUAL).sessions.iter().skip(1);
        let bought: Vec<usize> = visits.map(|session| session.purchases).collect();
        let counts: Vec<String> = bought.iter().map(ToString::to_string).collect();
        (
            "A player who looks in now and then always has something to buy",
            format!("purchases per visit: {}", counts.join(", ")),
            bought.iter().min().map(|&least| least > 0),
        )
    }

    fn variety(&self) -> (&'static str, String, Verdict) {
        let log = self.log(GOOD);
        let most = log.buildings.iter().max_by_key(|&(_, count)| count);
        let measured = most.map_or("nothing built".to_owned(), |(id, count)| {
            format!("{id}, on {count} of {} tiles", log.tiles)
        });
        (
            "No building type fills more than half the tiles in the best runs",
            measured,
            most.map(|(_, count)| 2 * count <= log.tiles),
        )
    }

    fn claims(&self) -> (&'static str, String, Verdict) {
        let log = self.log(&interval(240));
        let (first, fourth) = (log.first_claims(1, 8), log.first_claims(4, 8));
        let differ = fourth.iter().filter(|tile| !first.contains(tile)).count();
        let known = first.len() == 8 && fourth.len() == 8;
        (
            "At least three of the first eight claims in run 4 are not among those in run 1",
            if known {
                format!("{differ} are new")
            } else {
                "too few claims to compare".to_owned()
            },
            known.then_some(differ >= 3),
        )
    }
}

impl Report {
    /// `samples.parquet` has the state of every bot once a minute, and
    /// `events.parquet` all purchases.
    pub fn write_parquet(&self, folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let samples = || self.rows(|log| &log.samples);
        let whole = |value: &dyn Fn(&Sample) -> u64| {
            let values = samples().map(|(_, s)| i64::try_from(value(s)).unwrap_or(i64::MAX));
            Column::Whole(values.collect())
        };
        let decimal = |value: &dyn Fn(&Sample) -> Amount| {
            Column::Decimal(samples().map(|(_, s)| units(value(s))).collect())
        };
        parquet::write(
            &folder.join("samples.parquet"),
            vec![
                (
                    "bot",
                    Column::Text(samples().map(|(bot, _)| bot.to_owned()).collect()),
                ),
                ("run", whole(&|s| s.run.into())),
                ("tick", whole(&|s| s.tick)),
                ("relics", whole(&|s| s.relics.into())),
                ("relics_from_core", whole(&|s| s.from_core.into())),
                ("relics_from_ruins", whole(&|s| s.from_ruins.into())),
                ("relics_from_scouts", whole(&|s| s.from_scouts.into())),
                ("tiles", whole(&|s| s.tiles as u64)),
                ("core_level", whole(&|s| s.core_level.into())),
                ("timber", decimal(&|s| s.stock.timber)),
                ("stone", decimal(&|s| s.stock.stone)),
                ("metal", decimal(&|s| s.stock.metal)),
                ("food", decimal(&|s| s.stock.food)),
                ("timber_per_second", decimal(&|s| s.income.timber)),
                ("stone_per_second", decimal(&|s| s.income.stone)),
                ("metal_per_second", decimal(&|s| s.income.metal)),
                ("food_per_second", decimal(&|s| s.income.food)),
                ("timber_cap", decimal(&|s| s.cap.timber)),
                ("stone_cap", decimal(&|s| s.cap.stone)),
                ("metal_cap", decimal(&|s| s.cap.metal)),
                ("food_cap", decimal(&|s| s.cap.food)),
            ],
        )?;
        let events = || self.rows(|log| &log.events);
        parquet::write(
            &folder.join("events.parquet"),
            vec![
                (
                    "bot",
                    Column::Text(events().map(|(bot, _)| bot.to_owned()).collect()),
                ),
                (
                    "run",
                    Column::Whole(events().map(|(_, e)| e.run.into()).collect()),
                ),
                (
                    "tick",
                    Column::Whole(
                        events()
                            .map(|(_, e)| i64::try_from(e.tick).unwrap_or(i64::MAX))
                            .collect(),
                    ),
                ),
                (
                    "action",
                    Column::Text(events().map(|(_, e)| e.action.to_owned()).collect()),
                ),
                (
                    "tile",
                    Column::Text(events().map(|(_, e)| e.tile.clone()).collect()),
                ),
                (
                    "what",
                    Column::Text(events().map(|(_, e)| e.what.clone()).collect()),
                ),
            ],
        )?;
        Ok(())
    }

    fn rows<'a, T: 'a>(
        &'a self,
        part: impl Fn(&'a Log) -> &'a Vec<T> + 'a,
    ) -> impl Iterator<Item = (&'a str, &'a T)> {
        self.logs
            .iter()
            .flat_map(move |(bot, log)| part(log).iter().map(move |row| (bot.as_str(), row)))
    }
}

fn average_run(log: &Log) -> Option<u64> {
    let ticks: u64 = log.sailed.iter().map(|run| run.ticks).sum();
    ticks.checked_div(log.sailed.len() as u64)
}

fn largest(amounts: &PerResource<Amount>) -> Amount {
    let amounts = amounts.each().into_iter();
    amounts
        .map(|(_, amount)| *amount)
        .fold(Amount::ZERO, Amount::max)
}

fn time(ticks: u64) -> String {
    match (ticks / HOUR, ticks % HOUR / MINUTE) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours}h"),
        (hours, minutes) => format!("{hours}h {minutes:02}m"),
    }
}

fn maybe(ticks: Option<u64>) -> String {
    ticks.map_or("never".to_owned(), time)
}

/// Three digits or so, with K, M or B.
fn short(amount: Amount) -> String {
    let value = units(amount);
    match value {
        v if v >= 1e9 => format!("{:.1}B", v / 1e9),
        v if v >= 1e6 => format!("{:.1}M", v / 1e6),
        v if v >= 1e3 => format!("{:.1}K", v / 1e3),
        v => format!("{v:.1}"),
    }
}
