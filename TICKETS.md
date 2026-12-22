# Tickets

Read `DESIGN.md` and `DECISIONS.md` first. The invariants in `DESIGN.md` section 4 apply to every ticket.

**Order:** 1, 2, 3, 5, **E1**, 6, 7, **E2**, 8, 9, 10, **E3**, ten supervised tickets, **E4**.

Don't start past an evaluation (E1-E4) until its result is in `DECISIONS.md`.

A ticket is done when its checks pass in `cargo xtask verify` and nothing outside its scope has changed.

## Build

Tickets 1-7 and 9 are reviewed line by line by the owner. Everything later depends on them.

### 1. Workspace and data loading
Create the layout from `DESIGN.md`. Load `data/` at runtime in `sim`, and embed it in `wasm`. Add `cargo xtask verify` with formatting, Clippy and tests. Generate the integer cost tables.
- **Checks:** invalid data gives an error naming the file and field. Clippy rejects floats in `core`. Regenerating the tables produces no diff.

### 2. Hex map and claiming
Axial coordinates, terrain types, maps generated from size, mix and seed, reveal, adjacency and `Claim`. Include a 20-tile test map and a way to print a map for any seed.
- **Checks:** the same seed always gives the same map, with exactly the chosen mix. Claims fail with a specific reason when a tile is hidden, not adjacent, owned or unaffordable. A failed action leaves the state unchanged.

### 3. Production, storage and softcaps
`Build`, `Upgrade` and the three starting buildings, limited by terrain. `advance` steps one tick at a time.
- **Checks:** hand-calculated tests of the soft cap curve at 1×, 2× and 3× cap and in between. Income never rises as stock rises. Resources are never negative. `advance(a)` then `advance(b)` equals `advance(a + b)`. A benchmark reports the time for 30 simulated days.

### 4. Skip-ahead
Dropped: decision 8 is firm.

### 5. Saves, replays and WASM wrapper
The thin WASM wrapper with the API from `DESIGN.md`, versioned saves, text export, and replays stored as `(seed, [(tick, action)])`.
- **Checks:** save then load gives identical state. Three golden replays give the same state hash on native and WASM.

### E1. Evaluate core and engine
See `DECISIONS.md`. The agent writes the measuring scripts and a one-page report with a recommendation for each question. It changes nothing else.

### 6. Reset and first permanent upgrades
`Reset`, the reward formula, `BuyPermanent` and four upgrades: extra starting tile, longer sight, a softer cap curve, and opening the mountain pass.
- **Checks:** a reset clears `run` and keeps `meta`. The reward matches a table of known values.

### 7. Bots and pacing report
Bots: mixed, production-heavy, storage-heavy, and casual (three visits a day). Vary the reset time. Print a one-page report and write Parquet.
- **Checks:** the same seed gives the same report. The report covers every target in `DESIGN.md` section 6. Compare against the rough results there and explain large differences.

### E2. Evaluate the economy
See `DECISIONS.md`. Settle D1 and D2 here.

### 8. Map 1
Choose the size, mix and seed (61 tiles to start). Add adjacency bonuses and one region behind the pass.
- **Checks:** every tile is reachable. The pacing report runs on it.

### 9. Full `verify`
Turn the section 6 targets into assertions. Run `cargo-mutants` on `core` and close the gaps.
- **Checks:** each target fails when its data is deliberately broken. Any surviving mutant has a written reason.

### 10. Playable slice
Coloured hexes in Pixi, Vue panels for resources, buildings and reset. No art. Expose `window.__game` in dev builds.
- **Checks:** a Playwright test claims, builds, saves, reloads and resets. No costs or rules are calculated in `web/`.

### E3. Evaluate the slice
The owner plays it. See `DECISIONS.md`. Continue only if choosing the next tile is fun.

### E4. Evaluate unattended work
After ten supervised tickets. See `DECISIONS.md`.

## Design questions

These don't block E1. Answer each with a simulation or by playing the slice.

| # | Question | Needed by | Starting point |
|---|---|---|---|
| D1 | How do we make overbuilding storage cost more? | E2 | Upkeep, or a smaller cap bonus for each extra warehouse |
| D2 | How should the reward offset grow with permanent upgrades? With a fixed one, each doubling of income halves the best run length | E2 | Raise it with each reset or map, then simulate runs 1-8 |
| D3 | Can a building be replaced, and what is refunded? | 6 | Yes, 50% of its cost |
| D4 | Which adjacency bonuses? | 8 | Two at most, visible before you build |
| D5 | Is a third resource needed? | After slice | No, unless choices feel flat |
| D6 | What are the full upgrade list and prices? | After slice | About 12 upgrades |
| D7 | What rule makes maps 2 and 3 different? | After slice | Map 2: scarce stone. Map 3: stock slowly decays |
| D8 | When do new maps unlock? | After slice | Resets 3 and 5 |
| D9 | Is there automation, such as auto-upgrade? | After slice | A late permanent upgrade, run inside `core` |
