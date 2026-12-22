# E1: core and engine

Measured 2026-12-22 on commit `14c1852`. The questions and limits are in `DECISIONS.md`. The owner decides; nothing here is final until it is in the results table there.

**Recommendation: keep everything.** Seven of eight questions pass. The one about Rust misses its number, but the cases behind it were small.

| Question | Result | Limit | Recommendation |
|---|---|---|---|
| Is the feedback loop fast? | 6 s after a one-line change, 31 s from clean | 60 s / 5 min | Keep |
| Is stepping fast enough? | 30 days in 0.71 s in Chromium, 1 day in 0.024 s | about 1-2 s | Keep stepping every tick |
| Is it deterministic? | 1,000 random replays (105,500 actions, 168 million ticks): 0 differences | 0 | Keep |
| Do integers work? | Off by at most 0.013% | 0.1% | Keep |
| Is there headroom? | 7.2e8 timber produced in a 60-day run | 1e12 | Keep |
| Is the boundary cheap? | 0.03 ms for an action and its diff, 0.09 ms for the whole view (56 visible tiles) | 2 ms | Keep JSON |
| Does Rust help or hinder? | 5 of 8 failed attempts were about language or build | 25% | Keep, see below |
| Is it easy to extend? | A farm needed 6 lines of data, no code | no change in `core` | Keep, fix one test |

## Notes

**Integers.** The 0.013% comes from an almost full store with a tiny income. In 20 random runs of 300 actions, the error was 0.0000011%. The comparison was a separate calculation in double precision.

**Headroom.** There are no permanent upgrades yet. Even with the ×20 limit on multipliers, about 1.4e10, there would be room for 70 times more.

**Rust.** The failures, over tickets 1-5:

- Language or build (5): a Clippy complaint about a long type, a number type the compiler couldn't guess, a comment in the wrong place, an overflow in a test's own calculation, and Node 16 being too old for the WASM tests.
- Game logic (3): the soft cap rounding down twice, replay steps after the end being pulled forward, and a test that used a building name that later became real.

By the number, this fails. But each took one attempt to fix. The Node one also led to a commit going in before its check had passed; the check then passed without changes, and Node is now pinned. The separate code reviews found 5 more bugs, all in logic that the compiler can't check. Porting to TypeScript would cost a day and give up the exact replays between platforms, which worked the first time.

The sample is small, and the agent counted its own mistakes.

**Extending.** `real_data_matches_the_design` in `crates/core/tests/data.rs` insists on exactly six buildings and on the starting numbers. Every balance change would break it. It should check the frozen copy of the data instead.

**Size.** The WASM file is 863 kB, or 337 kB compressed. Speeds are from a Ryzen 7 5800X; a slow laptop or phone may take several times longer.

## Found along the way: a player can get stuck

A simple bot that buys the first thing it can, and never destroys, was permanently stuck within a day: 9 buildings, no warehouse, and every price higher than it could store. Income fell to zero and stayed there.

Destroying a building and putting up a warehouse gets out of it. None of the 1,000 random runs, which sometimes destroy, got stuck. But a new player may not think of that, and decision 17 says a mediocre strategy must still get there.

Options for E2:

1. The core can be upgraded for more storage, at a price that always fits in the store. *Recommended: there is always a next step, and nothing has to be explained.*
2. Each claimed tile adds a little storage.
3. Leave the rules alone, and have the UI point out that a warehouse is needed.

## Running it again

```text
nvm use
mkdir -p target/e1
cargo run --release -p hex-sim --example e1 -- target/e1
wasm-pack build crates/wasm --release --target web --out-dir ../../target/e1/pkg
cd evaluations/e1 && npm install && npx playwright install chromium-headless-shell && npm run measure
```

The feedback loop was timed with `cargo xtask verify` in a fresh clone.
