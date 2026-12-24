# Tickets

What comes next. `CLAUDE.md` says how a change goes from start to end, and the invariants in `DESIGN.md` section 4 apply to every ticket. A ticket is done when its checks pass in `cargo xtask verify` and nothing outside its scope has changed.

## Now

**The first few runs must feel right to the owner.** They play, notes go into `FEEDBACK.md`, and balance changes are made from those.

**Next: ticket 14,** the balance round from notes 25 to 32 and 35. It gets a session of its own.

**Then, in this order:** close E2, 9, 10, E3. The river with banks (12) starts with a plan. Ferries (7f) and the way to island 2 (notes 4, 21 and 22 in `FEEDBACK.md`) wait until the owner takes them up.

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

### 14. Balance round: wood and stone as equals
Needs the branch `sea-chart` in `main`. The notes in `FEEDBACK.md` have the owner's words, the three runs they played and the reasons. Things may only be complex for a reason. [decided]

**Decided by the owner:**

| What | Now | Then | Note |
|---|---|---|---|
| Lumberjack and quarry at level 1 | 0.6 and 0.42 per second | 1 and 1. Everything else is tuned around that | 25 |
| Price of a quarry | 14 wood, 8 stone | More wood than stone, a little more lopsided than now. The lumberjack the other way around | 25 |
| Smelter and windmill | 15% per level | 10%, like the other boosters | |
| Tavern | Eats food | Doesn't eat. Building and upgrading it costs mostly food | 35 |
| Castle cellars | 200 more room per level, 10 relics for all | The castle is also a warehouse of its own level. 1 relic, bought once | 29 |
| Old foundations | 5 relics | Gone. Full holds takes its place for 6 relics, and Master builders grows from that | 31 |

**Agreed as a direction, numbers open:** a little more to start with (note 32), and warehouses that make a second one worth it (note 28).

**How Claude would do it** [default]:
1. **Count prices in seconds of work** of one lumberjack and one quarry, add the two up, and split the sum anew. Then the times stay about the same, although stone was scarce before. An even split for what isn't a producer or a booster: land, the castle, warehouses, churches.
   - Land: 40 wood and 20 stone are 114 seconds, so about 57 of each.
   - Castle level 2: 1,000 and 700 become about 1,700 of each.
   - First church: 15,000 and 22,500 become about 39,000 of each. Today stone alone decides when it comes, 54,000 seconds of it, so this is quicker for a player with as many quarries as lumberjacks.
   - Lumberjack: about 14 wood and 29 stone, and a quarry the reverse. That is 67–33, now 65–35.
   - Round them all to simple numbers.
2. **Everything else that is an amount goes up by the same 1.67:** mines from 0.24 to 0.4 and farms from 0.36 to 0.6, with metal and food in all prices, the room in the castle and in warehouses, and starting supplies from the shrine. The castle's own income becomes 1 and 1. Faith and percentages stay.
3. **Metal:** smelters at 10% mean up to a fifth less of it with two grown smelters next to each mine. Look at whether metal becomes what you wait for before changing its prices.
4. **To start with:** enough for a lumberjack, a quarry, a warehouse and the first claim.
5. **Warehouses:** each level gives 1.7 to 1.8 times the room of the one before instead of 2.1, for the same price. The first levels stay as they are. This is the one most likely to go wrong, so change and measure it by itself, after the prices.
6. **Castle vaults and Grand vaults:** drop them, or let each one add levels to the castle's warehouse. Claude would drop them, and pick what stands in their place together with the owner.

**What must hold:**
- The first reset comes after 60 to 120 minutes for a new player. The owner needed 50, and knows the game well.
- The owner's second run gave 23 relics in 4h 19m, and the third 40 in 7h. The same play should give about the same.
- After the round, wood and stone run out about equally often in a long run.
- No source gives more than half of the relics. Churches gave 14 of 23 and 33 of 40, so this isn't solved by prices alone, see below.
- A visit after a night still feels worth it, also with weaker warehouses.

**To talk about with the owner, not to build:**
- **Relics late in a run** from something other than churches, paid with wood and food (note 30).
- **A reason for castle level 5,** now that the Sea chart doesn't need it.
- **The Sea chart's 20 and 40,** once it is clear how fast relics come in.

**Good to know:**
- Upgrades that disappear or change their name make old saves go through the rescue of ticket 13. Raise `refunds` in `data/economy.toml`, so that everybody gets their relics back to spend again. The owner plays on, so tell them.
- New mechanics (the castle as a warehouse, a tavern that doesn't eat) are small changes in `core`. What nothing uses any more goes away: `eats_per_second`, `core_start`, and maybe `core_storage`. The frozen data of the golden replays uses none of them.
- `core` refuses starting supplies that pay for anything that gives relics, so check Full holds against the new prices.
- The building texts take their numbers from the data. The line about eating in `web/src/buildings.ts` goes away.

**Steps:** prices and income with a quick check, then the shrine, then warehouses, then one thorough measurement with `report`, `news` and `upgrades`. All reports are from before notes 23 and 24. Update `DESIGN.md` section 6 and `SHRINE.md` from the new ones, and shorten the notes.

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
| 13 | A broken save gives back relics, gold and what the run had produced. How it works is in `DESIGN.md`, section 4 |
| 4 | Dropped: decision 8 is firm |

## Design questions

Answer each with a simulation or by playing. Those that are answered are in `DESIGN.md`.

| # | Question | Starting point |
|---|---|---|
| D4 | Are more adjacency bonuses needed? | See note 22 in `FEEDBACK.md`: boosts with a range, on island 2 |
| D7 | What rule makes maps 2 and 3 different? | Map 2: scarce stone. Map 3: stock slowly decays. More in `IDEAS.md` |
| D8 | When do new maps unlock? | Map 2 with the Sea chart, after spending 40 relics. Whether it also needs something on the map is open, see notes 4 and 21 |
| D9 | Is there automation, such as auto-upgrade? | A late permanent upgrade, run inside `core` |
| D11 | What are fields for? | Farms. Other buildings come with upgrades |
| D12 | How much harder and more rewarding is each next map? | Simulate so that quick runs and deep runs pay about the same per hour |
