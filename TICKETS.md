# Tickets

Read `DESIGN.md` and `DECISIONS.md` first. The invariants in `DESIGN.md` section 4 apply to every ticket.

**Order:** 1, 2, 3, 5, **E1**, 5b, 6a, 6b, 6c, 6d, 7, **E2**, 7b, 8, 9, 10, **E3**, ten supervised tickets, **E4**.

Don't start past an evaluation (E1-E4) until its result is in `DECISIONS.md`.

A ticket is done when its checks pass in `cargo xtask verify` and nothing outside its scope has changed.

A new terrain or building needs a picture (`web/art/README.md`).
From ticket 5b on, it must also keep the dev UI current: whatever the ticket adds to the game can be set, triggered or inspected there, and has a preset if it takes a while to reach by playing.

## Build

The owner reviews the `.md` files and judges results. A bigger code review comes later, once the game is close to the idea. So for every ticket:

- One pull request into `main`, merged by the owner or on their word. Changes to `.md` files get their own commit.
- The agent does a separate code review pass before calling the ticket done, and fixes what it finds.
- The summary ends with a short list of things to try: in the terminal at first, in the browser from ticket 5b on.
- Changes to rules and balance numbers go to the owner in plain language.

### 1. Workspace and data loading
Create the layout from `DESIGN.md`. Load `data/` at runtime in `sim`, and embed it in `wasm`. Add `cargo xtask verify` with formatting, Clippy and tests. Generate the integer cost tables.
- **Checks:** invalid data gives an error naming the file and field. Clippy rejects floats in `core`. Regenerating the tables produces no diff.

### 2. Hex map and claiming
Axial coordinates, terrain types, maps made from fixed inner rings plus a mix and seed, blocking water, reveal, adjacency and `Claim`. Include a 20-tile test map and a way to print a map for any seed.
- **Checks:** the same seed always gives the same map, with exactly the chosen mix. Claims fail with a specific reason when a tile is hidden, blocked, not adjacent, owned or unaffordable. A failed action leaves the state unchanged.

### 3. Production, storage and softcaps
`Build`, `Upgrade`, `Destroy` and the six starting buildings, limited by terrain. Boosts for neighbours. Prices that grow per building type. `advance` steps one tick at a time.
- **Checks:** hand-calculated tests of the soft cap curve at 1×, 2× and 3× cap and in between. Income never rises as stock rises. Resources are never negative. No state is a dead end: with every tile built on and every price above the soft cap limit, destroying a building still offers a way out. `advance(a)` then `advance(b)` equals `advance(a + b)`. A benchmark reports the time for 30 simulated days.

### 4. Skip-ahead
Dropped: decision 8 is firm.

### 5. Saves, replays and WASM wrapper
The thin WASM wrapper with the API from `DESIGN.md`, versioned saves, text export, and replays stored as `(map, seed, [(tick, action)])`. Golden replays use a frozen copy of the data, so balance changes don't break them.
- **Checks:** save then load gives identical state. Three golden replays give the same state hash on native and WASM.

### E1. Evaluate core and engine
See `DECISIONS.md`. The agent writes the measuring scripts and a one-page report with a recommendation for each question. It changes nothing else.

### 5b. Dev UI
A plain web page for testing, long before the real UI: the map as simple hexes, and a dev panel. In ticket 10 the panel moves into the real game, in dev builds only.
- **Presets:** start from a chosen situation, such as fresh start, first warehouse, stock at 1×, 2× and 3× cap, mid run, everything built on, just before a reset. They live in `data/dev/presets.toml`. The current state can be exported as a new preset.
- **Time:** pause, speeds 1×, 10×, 100× and 1000×, step 1 tick, 1 second, 1 minute or 1 hour, and run until a chosen purchase is affordable.
- **Cheats:** set resources, free purchases, claim or reveal any tile, place a building at any level, pick map and seed. Later tickets add points, permanent upgrades, bridges and so on.
- **Inspect:** tick, income per resource, soft cap percentage, boosts per tile, why an action is locked, state hash. Copy and load saves and replays, with saves as exported text or as readable JSON to edit.
- **Checks:** every preset loads, tested in `verify`, so a preset that no longer fits the game fails the build. Cheats go through `core` behind a `dev` feature, and the release build doesn't contain them. Cheats are recorded in replays, and a save that used them is marked.

### 6a. Storage per resource
Each resource gets its own cap. Production buildings add a little to the cap of what they make.
- **Checks:** hand-calculated caps, and a store that is full of one resource doesn't slow the others.

### 6b. Churches, setting sail and the shrine
Churches with base relics and faith, `SetSail`, `BuyUpgrade`, `StartRun { map }`, the upgrade tree and its summary. See `DESIGN.md`. All prices are placeholders until E2.
- **Boosters (owner's wish):** the smelter and lumber mill are locked until an upgrade unlocks them. Until then the tile panel shows them greyed out, with the upgrade they need. `core` says which, not the UI.
- **Pictures:** church, ship and shrine, all from the KayKit pack.
- **Dev UI:** give relics, buy upgrades for free, a preset just before a reset and one with some upgrades.
- **Checks:** a reset clears `run` and keeps `meta`. Relics match a table of known values. Destroying and rebuilding a church gains nothing.
- **More terrain (owner's wish):** upgrades for quarries on bare mountains and lumberjacks on plains.

### 6c. Ruins
Ruins on map 1 that give relics, in every run. You claim the land first and then the ruins, which leaves plains. Their places are fixed in `maps.toml`.
- **Checks:** a ruin pays once per run. Claiming one costs metal, so a very short run can't reach it.

### 6d. Core levels
Upgrades for the core that raise income, give relics at the higher levels, and decide how far away land can be claimed. Two more rings on map 1.
- **Dev UI:** set the core level, and `core_level` and `claimed_ruins` in presets.
- **Checks:** land that is too far away says which level it needs. A new run starts at level 1. The highest level reaches the edge of every map.

### 7. Bots and pacing report
Bots: mixed, careless (follows the tutorial, then random purchases), production-heavy, storage-heavy, and casual (three visits a day). Vary the reset time. Print a one-page report, `reports/pacing.md`, and write Parquet.
- **Length:** two simulated days per run. A placeholder, until the game design says something more specific.
- **Checks:** the same seed gives the same report. The report covers every target in `DESIGN.md` section 6. Compare against the rough results there and explain large differences.

### E2. Evaluate the economy
**Span:** from the first run until a player can reasonably go to the second map. That is one goal to balance towards, and it needs everything that is available until then, so the way to map 2 is decided first.
Also builds what the owner asked for after the first pacing report: the sail button appears at core level 3, the central upgrade, and a first batch of upgrades priced to match the first run.
See `DECISIONS.md`. Settle D1 and D2 here.

### 7b. Tutorial system
Comes after E2, because its steps depend on the numbers. One step at a time, each with a short text, something to point at and a goal.
- **First run:** claim a tile, build a lumberjack, build a warehouse, upgrade a building, upgrade the core, claim ruins, set sail at 3 relics.
- **First time at the shrine:** what relics are for, and the central upgrade.
- **Later:** a hint the first time something new shows up, such as a church, a boosting building or a full store.
- The steps are in `data/`, and `core` decides when one is done. The UI only shows it. A step that you have already done is skipped.
- It can be turned off and on again, and what you finished is saved.
- **Dev UI:** jump to any step, and start over.
- **Checks:** a bot that only follows the tutorial gets to its first reset. Every step can be finished, and none can block another.
- **Left for later:** a tooltip for prices that don't fit in the store (ticket 10), and hints for the second map.

### 7c. Compact panels
*Built.* Also: on a phone the resources stay on top, what you select shows up right below the map, and two fingers zoom.
Relics in one line, "5, +11 this run", with the rest on mouseover. Resources show only what you have and what fits. Mouseover shows income per second, the normal income and why it has fallen.
- A small arrow stays visible while income is slowed, because that is easy to miss.
- A phone has no mouse, so a tap opens the same box.
- **Checks:** nothing moves when a box opens. Every number that is there today can still be found.

### 7d. River, ocean and harbour
*Built.* Early pacing stays the same: the first reset comes after 1h 29m instead of 1h 32m. Runs of a day give fewer relics (65 instead of 80), and a player who looks in three times a day needs 5½ days instead of 4 for map 2, because the best ruins now wait for the bridge.

A river from ocean to ocean that cuts one side off, ocean around the whole island, and a harbour that you need to set sail. See "Water" in `DESIGN.md`.
- `maps.toml` says how near the river comes, and the seed decides its course. The core, the inner rings and the ruins stay where they are, and are never cut off by accident.
- **Tutorial:** a step for the harbour, before setting sail.
- **Bots:** they build a harbour before they sail.
- **Dev UI:** the harbour in the presets that can set sail.
- **Checks:** for many seeds, the river goes from ocean to ocean, comes to 3 tiles from the core, and leaves the far side neither too small nor too large. No other land is cut off. Setting sail without a harbour says what is missing. The pacing report before and after, side by side.
- Needs a new game.

### 7e. Bridge
*Built.* An upgrade that unlocks bridges, on river tiles that you claim first. There can be several. The price is a placeholder until the balance round.
- It is worth having: with it, a player who looks in three times a day earns more from each later run (35 relics instead of 27), and gets to map 2 in 4½ days. The first reset stays the same.
- **Dev UI:** the preset "at_the_river" can build one straight away.
- **Checks:** the far side can't be claimed without it. Destroying it doesn't take land away. Water alone leads nowhere, even when you own it. A bridge can't be built where it leads to no new land.

### 7f. Ferries
An upgrade that needs the bridge. With a harbour you can claim any bank of the river, and small islands off the coast. The price is a placeholder until the balance round.
- **Checks:** ferries need a harbour, and never reach farther than the core does. `hex-sim -- upgrades` shows what they save compared to a bridge.

### 7g. Early buildings
*Built.* The mason's yard, tavern, town hall and watchtower from `IDEAS.md`, each unlocked by a cheap upgrade in the first ring of the shrine.
- The first run stays the same, because they are locked. Later runs get shorter: over many runs, about 1 hour 40 minutes instead of 3 hours, mostly from the mason's yard. The prices are placeholders until the balance round.
- The bots don't see what a watchtower is good for, so they never build one.
- **Dev UI:** the preset "town" has all four.
- **Checks:** a town hall counts each type once. Taverns do nothing without food, and never make a stock fall. A watchtower opens only land near it.

### 8. Map 1
Choose the size, mix and seed (127 tiles to start). Fix the inner rings by hand. Add one region behind the pass.
- **Checks:** every tile is reachable, counting bridges. The pacing report runs on it.

### 9. Full `verify`
Turn the section 6 targets into assertions. Run `cargo-mutants` on `core` and close the gaps.
- **Checks:** each target fails when its data is deliberately broken. Any surviving mutant has a written reason.

### 10. Playable slice
The map in Pixi with the pictures from `web/art`, Vue panels for resources, buildings and reset. No further art. Expose `window.__game` and the dev panel in dev builds.
- **Tutorial:** the one from 7b, in the new screens.
- **Tooltip:** a price that doesn't fit in the store says so and points to warehouses. `core` decides when that is, not the UI.
- **Checks:** a Playwright test follows the tutorial, then claims, builds, saves, reloads and resets. No costs or rules are calculated in `web/`.

### E3. Evaluate the slice
The owner plays it. See `DECISIONS.md`. Continue only if choosing the next tile is fun.

### E4. Evaluate unattended work
After ten supervised tickets. See `DECISIONS.md`.

## Design questions

These don't block E1. Answer each with a simulation or by playing the slice.

| # | Question | Needed by | Starting point |
|---|---|---|---|
| D1 | How do we make overbuilding storage cost more? | E2 | Answered: each warehouse makes the next one dearer, and the storage-heavy bot is by far the slowest |
| D2 | Do later runs become too short as permanent upgrades raise income? | E2 | Answered: no. The minimum to set sail rises, and later runs take 2 to 4 hours for a player who is always there |
| D3 | Can a building be replaced, and what is refunded? | 3 | Answered: destroy it for free, no refund |
| D4 | Are more adjacency bonuses needed than lumber mill and smelter? | 8 | No. Bonuses are visible before you build |
| D5 | Is metal worth having, and what is it spent on besides lumber mills? | E2 | Answered: core levels, warehouses, ruins and churches |
| D6 | What are the full upgrade list and prices? | After slice | About 12 upgrades |
| D7 | What rule makes maps 2 and 3 different? | After slice | Map 2: scarce stone. Map 3: stock slowly decays |
| D8 | When do new maps unlock? | After slice | Resets 3 and 5 |
| D9 | Is there automation, such as auto-upgrade? | After slice | A late permanent upgrade, run inside `core` |
| D10 | How do you cross water? | 7e | Answered: bridges on claimed river tiles, unlocked at the shrine, and later ferries along the whole river |
| D11 | What are fields for? | After slice | The same as plains for now. Later probably farms that make food |
| D12 | How much harder and more rewarding is each next map? | After slice | Simulate so that quick runs and deep runs pay about the same per hour |
| D13 | What would food and gold be for, and does each add a real choice? | After slice | Owner's ideas. Add one at a time |
