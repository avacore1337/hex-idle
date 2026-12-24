# Tickets

What comes next. `CLAUDE.md` says how a change goes from start to end, and the invariants in `DESIGN.md` section 4 apply to every ticket. A ticket is done when its checks pass in `cargo xtask verify` and nothing outside its scope has changed.

## Now

**The first few runs must feel right to the owner.** They play, notes go into `FEEDBACK.md`, and balance changes are made from those.

**Then, in this order:** close E2, 9, 10, E3. Ferries (7f) and the way to island 2 (notes 4, 21 and 22 in `FEEDBACK.md`) wait until the owner takes them up.

## How to balance

**One goal at a time.** Each map ends with a goal. Balance the road to it with everything that is available on the way, and only then build the next one. New content may not change the time to an earlier goal by more than about 10%.

**Two players, always the same.** One is always there, one looks in three times a day. The second is the target. The first is a check: being there all the time may be about twice as fast, not ten times.

**In this order**, because each step moves everything after it:
1. Income and prices, until the first reset is right.
2. Room in the store, until a visit after a night feels worth it.
3. What gives relics: castle, ruins, churches. No single one should give more than half.
4. The price of upgrades, last. The time one saves in the next run should be noticeable when you can first afford it: 10% or more for the big one of a cluster, 3 to 5% for a small one, and anything for those that open up a choice.

**What the bots can't tell:** whether it is fun. They also buy the cheapest upgrade and not the best, never build markets or watchtowers, and have never played on the coast. The searching bot in `reports/plans.md` plays far better, but knows the whole map.

## Open tickets

### E2. Close the evaluation of the economy
See `DECISIONS.md`. Its missed targets are in `DESIGN.md`, section 6. Suggestion: call it passed once the owner has played a full run and likes it, and drop "sailing 20% too early costs less than 10%", because the minimum number of relics now does that job.

### 7f. Ferries
An upgrade that needs the bridge. With a harbour you can claim any bank of the river, and small islands off the coast. The price is a placeholder until a balance round.
- **Checks:** ferries need a harbour, and never reach farther than the castle does. `hex-sim -- upgrades` shows what they save compared to a bridge.

### 9. Full `verify`
Turn the section 6 targets into assertions. Run `cargo-mutants` on `core` and close the gaps.
- **Checks:** each target fails when its data is deliberately broken. Any surviving mutant has a written reason.

### 10. Playable slice
Most of it exists: the map in Pixi, the panels, the tutorial and the tests in the browser. What is left:
- The dev menu only in dev builds, and a real build without cheats.
- **Tooltip:** a price that doesn't fit in the store says so and points to warehouses. `core` decides when that is, not the UI.

### E3. Evaluate the slice
The owner plays it. See `DECISIONS.md`. Continue only if choosing the next tile is fun.

### E4. Evaluate unattended work
After ten supervised tickets. See `DECISIONS.md`.

## Done

| Ticket | What |
|---|---|
| 1, 2, 3, 5 | Workspace and data, hex map, production and storage, saves and replays |
| E1 | Everything kept. Report in `evaluations/e1` |
| 5b | Dev menu: presets, time, cheats, inspecting |
| 6a to 6d | Storage per resource, churches and the shrine, ruins, castle levels |
| 7, 7b | Bots and the pacing report, tutorial |
| 7c | Compact panels |
| 7d, 7e | River, ocean, harbour and bridge |
| 7g | Mason's yard, tavern, town hall and watchtower |
| 8 | Map 1. The region behind the pass became the far side of the river |
| 4 | Dropped: decision 8 is firm |

## Design questions

Answer each with a simulation or by playing. Those that are answered are in `DESIGN.md`.

| # | Question | Starting point |
|---|---|---|
| D4 | Are more adjacency bonuses needed? | See note 22 in `FEEDBACK.md`: boosts with a range, on island 2 |
| D7 | What rule makes maps 2 and 3 different? | Map 2: scarce stone. Map 3: stock slowly decays. More in `IDEAS.md` |
| D8 | When do new maps unlock? | Map 2 with the Sea chart. Open again, see notes 4 and 21 |
| D9 | Is there automation, such as auto-upgrade? | A late permanent upgrade, run inside `core` |
| D11 | What are fields for? | Farms. Other buildings come with upgrades |
| D12 | How much harder and more rewarding is each next map? | Simulate so that quick runs and deep runs pay about the same per hour |
