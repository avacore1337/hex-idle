# Tickets

What comes next. `CLAUDE.md` says how a change goes from start to end, and the invariants in `DESIGN.md` section 4 apply to every ticket. A ticket is done when its checks pass in `cargo xtask verify` and nothing outside its scope has changed.

## Now

**The first few runs must feel right to the owner.** They play, notes go into `FEEDBACK.md`, and balance changes are made from those.

**Next: the owner plays ticket 18,** the larger island with scouts. After that, the first step of ticket 22, if the owner likes it. Ticket 21 comes when they ask for it.

**To build now, on the owner's word (2026-12-27):** ticket 23, then ticket 24. Each gets its own branch and pull request. Both have a plan below.

**Then, in this order:** 10, 9. Everything about island 2 waits for an expansion (`docs/expansion.md`).

## How to balance

**One goal at a time.** Each map ends with a goal. Balance the road to it with everything that is available on the way, and only then build the next one. New content may not change the time to an earlier goal by more than about 10%.

**Two players, always the same.** One is always there, one looks in three times a day. The second is the target. The first is a check: being there all the time may be about twice as fast, not ten times.

**Before changing numbers,** run `cargo xtask keep "<date> before <what>"`. The wiki page then shows that version next to the new one.

**In this order**, because each step moves everything after it:
1. Income and prices, until the first reset is right.
2. Room in the store, until a visit after a night feels worth it.
3. What gives relics: castle, ruins, churches. In short runs, no single one should give more than half. Long runs are church runs. [decided]
4. The price of upgrades, last. The time one saves in the next run should be noticeable when you can first afford it: 10% or more for the big one of a cluster, 3 to 5% for a small one, and anything for those that open up a choice.

**What the bots can't tell:** whether it is fun. They also buy what is recommended and then the cheapest upgrade, not the best. `cargo run --release -p hex-sim --example balance` measures what scouts and the goals are worth, on 20 islands. The searching bot in `reports/plans.md` plays far better, but knows the whole map.

## Open tickets

### 21. The next big balance pass
When the owner asks for it. Everything to look at is collected in note 59 of `FEEDBACK.md`. The price of more buildings of the same kind needs the closest attention. It ends with the questions of E2 in `DECISIONS.md`, and with those of E3 once the owner has played it.

### 22. Numbers inside the game
**The owner** (2026-12-25) really likes what Factorio and Oxygen Not Included have, and wants the wiki's data tied into the game, with less fluff and more charts. The steps are Claude's suggestion, and each works alone:
1. **Numbers where you decide.** The box of a building gets a "Numbers" part that opens: price and income for the next levels as a small chart, and how long the next level takes to pay for itself. With your own upgrades and boosters counted in, which the wiki can't do.
2. **A book that knows what you look at.** A key or a "?" on any building, resource, land or upgrade opens its page over the game, with numbers, charts and links to what it needs and helps. On a phone it fills the screen.
3. **It fills as you play.** What you haven't seen is a "?".
4. **Your own history:** income and relics per hour over this run and the last ones. That shows when to set sail. It needs something new in the save.
5. **What if:** two upgrades or buildings, and their curves together.

Start with 1 and 2, which reuse the wiki's charts. The wiki page stays for comparing versions of the balance.

### 23. A button that resets the shrine
**The owner** (2026-12-27): it should be free. Between runs, one button takes back all upgrades and returns every relic that was spent on them. It asks first. The Sea chart stays bought, so a reset never undoes winning. [decided]

**Plan** (Claude's, nothing is built):
1. **Rule in `core`:** a new action `ResetUpgrades` in `game.rs`, only between runs, next to `BuyUpgrade`. It gives back what was really paid (`meta.spent`, relics and gold), not today's prices, and empties `meta.upgrades`. The upgrade with `Effect::Win` stays, and so does its price in `spent`. `meta.won` isn't touched. With nothing to give back, it says why not.
2. **Bonuses:** go through `set_upgrade` or whatever works them out again, so that nothing of an old upgrade is left. Bridge, pass and scouts are gone in the next run until they are bought again.
3. **Goals:** `spend_first` compares with `meta.spent`, so taking it back there is enough to never count relics twice. After winning, the 80 of the Sea chart still count, which only opens the bridge and the pass sooner. [default]
4. **To check:** steps of the tutorial that were done stay done, and don't come back after a reset. A replay and a save with a reset in it load. `rescue.rs` still finds the same total of relics.
5. **Page:** a small button in the header of `ShrineView.vue`, only between runs and only with something to give back. The first press turns it into "Take back all upgrades and get N relics?" with Yes and No, in room that is always there, so nothing below moves. N comes from `core`. It must fit on a phone.
6. **Tests:** relics before and after are the same total, also after prices changed. Buying, resetting and buying again doesn't open a goal early. The Sea chart and having won stay. It is refused during a run. One test in the browser that resets and buys something else.
7. **To try it:** `web/start.mjs` with a preset that has upgrades and is between runs. Check which one does, or add one. The dev menu's "Refund all upgrades" is something else and stays: it acts as if the shrine had changed.

### 24. Claimed ruins make a building better
**The owner** (2026-12-27): a building on claimed ruins is 30% better. It is fine that not all buildings gain from it. [decided] It makes ruins worth taking earlier, and building away from the centre worth more.

**What to know:** claimed ruins become plains, where no building that makes a resource fits. So a bonus on income alone, like `income` in `data/terrain.toml`, would do nothing. Ruins with loose relics can't be built on before the scouts are done.

**Plan** (Claude's, nothing is built):
1. **Number:** `ruins_bonus = 30` in `data/economy.toml`, with `#[serde(default)]`, so that the golden replays stay as they are.
2. **What gets it** [default]: the room of warehouses (`cap`), the faith of churches (`faith_per_tick`), what boosters give their neighbours (`boost`), and the income of resource buildings (`full_income`), in case one ever fits there. Not the town hall, market, harbour or anything on water, and not the castle as a warehouse.
3. **How it adds up** [default]: 30% on top of everything else, so the same building is always 30% better there than next door. In `boost`, multiply the level first and round last: a lumber mill of level 1 gives 13% instead of 10%, a tavern 7% instead of 6%.
4. **Where:** one helper in `game.rs` that says how much better a tile is. It looks at `claimed_ruins`, not at the terrain. `cap` and `faith_per_tick` only go through the buildings now, and need their tiles too.
5. **Page:** the box of the tile says "Claimed ruins: +30%", and so does the button that claims them. The numbers in the building list come from `preview`, so they should follow by themselves. Check that, and mention it on the wiki page.
6. **Balance:** run `cargo xtask keep "<date> before ruins bonus"` first. Then a quick look with the report: the time to the first goals may not change by more than 10%. No balance round.
7. **Tests:** for each of the four kinds, the same building on claimed ruins and on plains. Ruins that aren't claimed and an old economy without the number give nothing.
8. **Notes:** a line on ruins in `DESIGN.md`, before the code.

### 11. Life on the map
*Built and merged. Only a smoother ship is left, if the owner wants it.* Their picks from `docs/PIXI_ART_PLAN.md` (2026-12-24), each judged by looking. Performance mode stays still, and shows only the new castles.
- **a. Turning windmill sails.** Once around in 16 seconds. The owner saw that the middle looks wrong in `docs/pixi/fan-real-vs-turned.webp`: the hub sticks out towards us, so it got skewed when the flat picture turned. Now only the sails turn, below a hub that stands still.
- **b. Looks by level for the castle,** one for each of the five. If the castle gets more levels later, spread the looks out over them.
- **c. A ship** that sails out from the harbour over water you have seen, and comes back. At the far end it fades out and in again facing home, because the owner didn't like it turning on the spot (2026-12-24). Later perhaps a real animation. It stays home for 25 to 65 seconds. Clicks go through it, the camera doesn't follow it, and bridges are in its way.
- **Dev menu:** "Send the ship out". The castle's level could be set already.

### 12. A river and coast with real banks
A larger ticket of its own, which needs a plan with the owner first. Now the water is plain tiles. The packs have pieces with banks, see `docs/pixi/rivers.webp`. It must both look good and be fun to play.
- **The owner:** it needs many kinds of tiles to work, so river and beach tiles have to be made for it. Maybe the river has to be fixed, also if other land becomes random.
- **The plan is in [`docs/river-banks.md`](docs/river-banks.md)** (2026-12-26). **Built and merged** the same day: banks, beaches, and a harbour and a watermill that stand with their back to the land. What is left is only for the eye, if the owner wants it: small tufts of grass that stand alone where the river meets shallow water, and an islet under the windmill in shallow water.

### 9. Full `verify`
Turn the section 6 targets into assertions. The bots' report still lists four that were dropped on 2026-12-27, so take them out of `crates/sim/src/report.rs`. Run `cargo-mutants` on `core` and close the gaps.
- **Checks:** each target fails when its data is deliberately broken. Any surviving mutant has a written reason.

### 10. Playable slice
Most of it exists: the map in Pixi, the panels, the tutorial and the tests in the browser. What is left:
- **Tooltip:** a price that doesn't fit in the store says so and points to warehouses. `core` decides when that is, not the UI.

## Much later

The owner's thoughts (2026-12-25), not plans. Talk about each with them before anything is built.

### 20. Roads, and more to find in ruins
The owner likes roads, as an idea to explore separately. Ruins could also hold other things than relics, such as metal, food or maps. What was thought so far is in [`docs/scouts.md`](docs/scouts.md), [`docs/variation.md`](docs/variation.md), [`docs/outward.md`](docs/outward.md), [`docs/proposals.md`](docs/proposals.md) and [`docs/scouting.md`](docs/scouting.md).

### 7f. Ferries
**On hold:** the bridge is the first goal now, and ferries would take away from it. Whether they still have a place is for the owner to say. The idea was an upgrade that needs the bridge: with a harbour you can claim any bank of the river, as far as the castle reaches, and small islands off the coast, which a bridge never does.

### 19. Going back and forth between maps
**On hold,** like everything about map 2, until we run out of fun things on the first island (decision 35).

Players should switch between maps to gain the most, instead of leaving map 1 behind. It needs some kind of **wall:** whoever pushes through it on map 1 gains more there than on map 2, which is only a bit harder. How that works is open. It belongs with the owner's wishes in [`docs/expansion.md`](docs/expansion.md), and with question D12 below.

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
| 15 | A wiki page with all prices and numbers, with charts and a comparison with older versions |
| 14 | Balance round: wood and stone as equals, weaker warehouses, a tavern that doesn't eat, and the castle as a warehouse. Results in `DESIGN.md`, section 6 |
| 16 | One more building of the same kind costs ×2.3 instead of ×1.15, and eight upgrades for deep runs make prices rise more slowly |
| 17 | Every level costs ×2.5 without a jump at level 2, bridges cost far more, and the wiki shows plain prices per level |
| 18 | A larger island that is new in every run, between a river and bare mountains. Three goals, of which the last one wins, and scouts with a tree of their own. The plan was [`docs/scouts-plan.md`](docs/scouts-plan.md) |
| 4 | Dropped: decision 8 is firm |

## Design questions

Answer each with a simulation or by playing. Those that are answered are in `DESIGN.md`.

| # | Question | Starting point |
|---|---|---|
| D4 | Are more adjacency bonuses needed? | Boosts with a range, on island 2: see `docs/expansion.md` |
| D7 | What rule makes maps 2 and 3 different? | Map 2: scarce stone. Map 3: stock slowly decays. More in `IDEAS.md` |
| D9 | Is there automation, such as auto-upgrade? | A late permanent upgrade, run inside `core` |
| D11 | What are fields for? | Farms. Other buildings come with upgrades |
| D12 | How much harder and more rewarding is each next map? | Simulate so that quick runs and deep runs pay about the same per hour |
