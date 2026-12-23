# Balancing later, and what to question in the plan

Written by Claude on 2026-12-23, after the first map got food, a tutorial, new numbers and a way to map 2. These are suggestions. Nothing changes until the owner says so.

## 1. What to decide first

| # | Question | Suggestion |
|---|---|---|
| 1 | Should the minimum to set sail grow by 1 or 2 relics each time? | **Decided: 2** |
| 2 | Most of the shrine can't be bought before map 2. Is that intended? | Yes, but show it: see 3.1 |
| 3 | Is it fine that somebody who never leaves doesn't need warehouses? | Yes. Measure storage with the player who looks in three times a day |
| 4 | Is the careless bot's limit of 4× still right? | Measure the time to the first reset, for a bot that follows the tutorial |
| 5 | When do you play a full first run yourself? | Before more content is added |

## 2. How to balance from here

**One goal at a time.** Each map ends with a goal, like the Sea chart. Balance the road to that goal with everything that is available on the way, and only then build the next one. Afterwards, freeze it: new content may not change the time to an earlier goal by more than about 10%.

**Two players, always the same.** One is always there, one looks in three times a day. The second is the target, and the first is a check: being there all the time may be about twice as fast, not ten times. Both are in `reports/pacing.md`.

**Fix things in this order**, because each one moves everything after it:
1. Income and prices, until the first reset is right (60 to 120 minutes).
2. Room in the store, until a visit after a night feels worth it.
3. What gives relics: core, ruins, churches. No single one should give more than half.
4. The price of upgrades, last.

**The price of an upgrade.** The time it saves in the next run should be noticeable when you can first afford it. Proposal: 10% or more for the big one of a cluster, 3 to 5% for a small one, and anything for those that open up a choice, such as a new building.

**What the bots can't tell yet**, from most to least useful to fix:
1. They buy the cheapest upgrade, not the best one. Let them compare two or three by playing the next run with each.
2. They measure an upgrade only until 15 relics. Late upgrades pay off in long runs, so their results are mostly noise. Measure those until 40 relics.
3. They never build markets.
4. They have never played on the coast.

**And play it.** Bots can show that something is broken, not that it is fun. One real first run says more than the next ten reports.

## 3. What to question

### 3.1 The shrine is far bigger than the road to map 2
All upgrades for the first map cost about 3,800 relics together. A player reaches map 2 after collecting about 240, which is 6% of that. So the third clusters are really for later maps, and so are most of the second ones. That is fine for an idle game, but then their prices should be balanced together with the coast, and not now.

### 3.2 Many upgrades look worthless in the report
48 of the 78 save less than 5% of the time to every goal. Part of that is how it is measured (see section 2). But some are probably really weak: cheaper levels of a building, more room in the core, more churches on other land. Try them by playing, then make them stronger or merge them. Fewer and clearer upgrades would also be easier to follow than 78.

### 3.3 The first hour is very busy
The bots buy about 230 things in the first hour, almost 4 a minute. "Active" was the wish, but this may be too much clicking. Options: fewer and bigger levels, a "buy until level 5" button, or the Foreman upgrade from `IDEAS.md`.

### 3.4 Same land, same opening
Only two of the first eight claims change between run 1 and run 4. The aim was three. Every run also starts with the same three tiles. The Town hall and the Watchtower from `IDEAS.md` would help more than new numbers would.

### 3.5 Two rules now do the same job
The minimum number of relics prevents resetting too early, and so do the prices of core levels and ruins. The target "20% too early costs less than 10%" no longer makes sense, because just before core level 3 a run is worth almost nothing. Suggestion: drop that target, and keep the one for resetting too late.

### 3.6 What makes the coast different?
The plan says that each map has one rule of its own. The coast now has gold and more water, but plays the same otherwise. Ideas: warehouses hold half as much near water, income goes up and down with the tide, or land is scarce, so that every tile counts.

### 3.7 Should the home island stay useful?
"Play this map again or go to the harder one" is one of the three big choices. For that, the home island needs something that the coast doesn't have. The Prospectors upgrade does the opposite: it brings gold to the home island. Maybe that should be a late one, or go.

### 3.8 Ticket 8 is partly done
Map 1 has its size, fixed rings, ruins and seed. What is left is "a region behind the pass". Suggestion: make that the bridge (D10), and close the rest.

### 3.9 Is Pixi still needed?
There is a trial now: "Draw the map with Pixi" in the dev menu, and "Effects" beside it. Both maps show the same things and follow the same rules (`web/src/mapTiles.ts`).

- **What it adds:** moving water with foam along the shore, smoke from the core, smelters and lumber mills, shadows of clouds, birds, sparkles on gold and ruins, and a small jump with dust when something is built or upgraded. The core sends a ring over the map.
- **What it costs:** about 150 kB more to download, a second way to draw everything, and tests that can't click on tiles by name. Land you don't own has a bit more colour than in the normal map.
- **Not known yet:** speed and battery use, on a real computer and on a phone. The number beside the zoom buttons shows the pictures per second. With effects it should stay near 60. Without them it only draws when something changes, so it is often 0.

**To decide after trying it:** keep only Pixi, keep only the normal map, or use Pixi for effects only. Keeping both for long means drawing every new thing twice.

### 3.10 Evaluation E2 should be closed
Its question was whether the economy works. The missed targets are in `DESIGN.md`, section 6. Suggestion: call it passed after you have played one full run, and write the result in `DECISIONS.md`.

## 4. A possible order from here

1. You play, and your notes go into `FEEDBACK.md`. Then one balance round uses all of them together.
2. Close E2, and drop or change the targets named above.
3. Town hall, Tavern, Watchtower and Mason's yard.
4. Balance the coast: one rule of its own, and a goal that leads to map 3.
5. Better bots, when the coast needs them.
