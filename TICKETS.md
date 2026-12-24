# Tickets

What comes next. `CLAUDE.md` says how a change goes from start to end, and the invariants in `DESIGN.md` section 4 apply to every ticket. A ticket is done when its checks pass in `cargo xtask verify` and nothing outside its scope has changed.

## Now

**The first few runs must feel right to the owner.** They play, notes go into `FEEDBACK.md`, and balance changes are made from those.

**Then, in this order:** close E2, 9, 10, E3. Ticket 13 is being built now, separately from this. The river with banks (12) starts with a plan. Ferries (7f) and the way to island 2 (notes 4, 21 and 22 in `FEEDBACK.md`) wait until the owner takes them up.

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

### 11. Life on the map
*Built and merged. Only a smoother ship is left, if the owner wants it.* Their picks from `docs/PIXI_ART_PLAN.md` (2026-12-24), each judged by looking. Performance mode stays still, and shows only the new castles.
- **a. Turning windmill sails.** Once around in 16 seconds. The owner saw that the middle looks wrong in `docs/pixi/fan-real-vs-turned.webp`: the hub sticks out towards us, so it got skewed when the flat picture turned. Now only the sails turn, below a hub that stands still.
- **b. Looks by level for the castle,** one for each of the five. If the castle gets more levels later, spread the looks out over them.
- **c. A ship** that sails out from the harbour over water you have seen, and comes back. At the far end it fades out and in again facing home, because the owner didn't like it turning on the spot (2026-12-24). Later perhaps a real animation. It stays home for 25 to 65 seconds. Clicks go through it, the camera doesn't follow it, and bridges are in its way.
- **Dev menu:** "Send the ship out". The castle's level could be set already.

### 12. A river and coast with real banks
A larger ticket of its own, which needs a plan with the owner first. Now the water is plain tiles. The packs have pieces with banks, see `docs/pixi/rivers.webp`. It must both look good and be fun to play.
- **The owner:** it needs many kinds of tiles to work, so river and beach tiles have to be made for it. Maybe the river has to be fixed, also if other land becomes random.
- **To plan:** which pieces the course of the river needs, what happens at shallow water and at the ocean, how the harbour and bridges fit on them, and what performance mode shows.

### 9. Full `verify`
Turn the section 6 targets into assertions. Run `cargo-mutants` on `core` and close the gaps.
- **Checks:** each target fails when its data is deliberately broken. Any surviving mutant has a written reason.

### 10. Playable slice
Most of it exists: the map in Pixi, the panels, the tutorial and the tests in the browser. What is left:
- The dev menu only in dev builds, and a real build without cheats.
- **Tooltip:** a price that doesn't fit in the store says so and points to warehouses. `core` decides when that is, not the UI.

### E3. Evaluate the slice
The owner plays it. See `DECISIONS.md`. Continue only if choosing the next tile is fun.

### 13. A broken save never costs the player their progress
*Being built, on the branch `save-rescue`.* **The owner (2026-12-24):** keep track of the relics, gold and resources spent and saved. If a save can't be loaded, give those back. They are 90% of a player's progress: they buy their upgrades again, and then get the run back to where it was. Today such a game is replaced by a new one as soon as you play.

What to build [default, apart from the owner's words above]:
- **A small lifeline, stored next to the save under its own key:** relics and gold earned in total, how often they set sail, best castle level, maps reached, the seed, and what the current run has produced. Its format is so simple that it never has to change. It counts what was earned and doesn't add up prices, because prices change between versions. Games from before this have none: work it out once, from the relics they have and what their upgrades cost.
- **Three steps when loading.** First the whole save. If that fails, keep the shrine and start a new run, because the run is what changes most. If that fails too, or an upgrade no longer exists, give back all relics and gold to spend again. The same goes for a pasted save. `core` decides all of this, not `web/`.
- **The run:** the new one has the same map and seed, and starts with everything the old one had produced, also above what the store holds, so that it can be built up again at once. It gets no relics for the lost run. This can't be used to earn relics again and again: a run only gives relics by setting sail, and that ends it. If the rescued run breaks too, count what it was given once, not twice.
- **Replays still work:** what a run was given belongs to its start. The golden replays must not change. If one does, stop and find out why.
- **Never overwrite a save that didn't load.** Keep it and offer it as text, so that a later version can still read it. Also keep the one from the last time the player set sail. Neither may fill up the browser's storage: one of each is enough.
- **Say it kindly:** a card that says what was saved and what to do now, and stays until it is read. It fits on a phone.
- **The same for big changes on purpose,** such as a new shrine: raising one number in `data/` gives everybody their relics back to spend again.
- **Games of today keep loading** as they are, with nothing lost.
- **Checks:** each part of a save is broken on purpose, and the relics always come back. A save of today's format is kept as the first example, and `verify` tries all examples. A test in the browser breaks the save, reloads, and sees the card and the relics.
- **Dev menu:** buttons that break the run, the whole save, and only the lifeline.
- **Not in this ticket:** saves in the cloud, and reading old formats in full.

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
