# Plan: the band island and scouts

By Claude, 2026-12-25. Built from proposal A in [`scouting.md`](scouting.md) and the band (note 47 in `FEEDBACK.md`). The owner asked for this to be built, with a scout tech tree, and for a reviewed plan first. Two reviewers, both Claude too, went through it: one as a player, one against the code. The end says what changed.

**[owner]** is the owner's word. Everything else is my choice, and all numbers are starting points until step 6. It is all built now, but small ruins, old towns and temples are gone again: there is one kind of ruins (note 54 in `FEEDBACK.md`).

## What the player gets

1. **One bigger island** for all runs: round, 9 steps in every direction, a river on one side and a tall mountain range on the other. You start squeezed in between. [owner]
2. **A new island every run** from run 2 on, out of 20 checked ones. River and range stay where they are, and the land and ruins around them move.
3. **Scouts,** unlocked at the shrine around run 4, with a part of the tree of their own. [owner: more than one, faster, dig faster]
4. **Three big goals, in this order:** the bridge, the way over the mountains, the Sea chart. The Sea chart means you have won. [owner]
5. **No map 2.** What was built for it moves to notes for an expansion. [owner]

## The rules, exactly

### The island
- 271 tiles of land, river and range, plus ocean around. The two rings next to the castle are the same as now.
- **River:** 3 to 4 tiles from the castle, on the side towards the viewer. **Range:** a new terrain, "High peaks", 4 to 5 tiles away on the far side. Both run from coast to coast, are one tile deep, and have a fixed course. So one bridge or one pass always gets you across.
- **Dealt by distance:** on every ring, each of the three parts of the island has the same mix of land in every run, only in new places.
- **Ruins:**

| Where | Steps | Kind | Relics for the metal | Loose relics |
|---|---|---|---|---|
| Between river and range | 3, 4 | **Small ruins,** as today | 1, 2 for 800 and 8,000 | none |
| Between river and range | 5, 6, 7, 8, 9 | **Ruins** | 2, 2, 3, 4, 4 for 50,000 to 1 million | 1, 1, 2, 2, 2 |
| Across the river | 5, 7 | **Old town** | 5, 6 for 100,000 and 400,000 | 1, 2 |
| Behind the range | 6, 8 | **Temple** | 7, 9 for 500,000 and 1.5 million | 1, 2 |

- **20 islands are picked by a check:** ruins not next to each other, small ruins reachable by land, and east and west clearly different.
- Run 1 is always the same island. Then they come in a fixed order, by how often you set sail, so bots and players can be compared.
- **Fog again every run,** because the island is new.

### Land
- **Distance is a price, not a wall:** each step beyond the castle's reach costs 2.5 times as much. A watchtower still adds a step of reach near it.
- **Free claims come first, and only in the first two circles** around the castle. [owner] While you have any left, land farther out can't be claimed yet, and says why. After that, everything has its full price.
- The panel and the plus show the real price of that tile. The red line around the castle's reach stays, and now means "from here on it gets expensive".

### Ruins
- **A vault's price depends only on its place.** A price that rises with each vault would punish whoever takes the near one first.
- **Loose relics** only exist once you have scouts. Ruins stay on the map until both parts are gone. Then the tile is plains.
- Small ruins say "Nothing for scouts here".

### Scouts
- They start at the castle in every run. **2 minutes a step.** They see 1 step around them, cross the river, and can use your bridge or pass.
- **By itself** a scout fetches from known ruins up to 6 steps from the castle. Otherwise it walks to the dark place nearest to where it is.
- **An order** is "go there", for any tile you can see. At ruins the scout digs and carries until nothing loose is left. At the edge of the fog it goes on exploring from there, so that is how you send it east or west.
- **Three orders for each scout** wait in one list. One button adds all known ruins, nearest first. An order can be taken back.
- A new order interrupts walking, but never digging or carrying. The nearest free scout takes it.
- **Digging:** 10 minutes for the first relic in ruins, 20 for the second, 30 for each one more. It carries 1 to your nearest tile, where it counts.
- **Two scouts never choose the same thing** by themselves.
- The way is worked out once, when it sets out. Everything after that is a timer, also while you are away.
- **What is in its bag when you set sail is lost.** The question before setting sail says so, and when it would be home.
- With nothing left to do, it waits where it is, and the panel says so.

### At the shrine
**Scouts** (new section). Bonuses of the same kind add up.

| Upgrade | Relics | Does | Cluster |
|---|---|---|---|
| **Scouts** | 5, after spending 8 | One scout, and orders. Golden edge once it can be bought | first |
| **Good boots** | 2, 4, 7 | +25% walking speed each | first |
| **Sharp spades** | 2, 4, 7 | +35% digging speed each | first |
| **Spyglass** | 4 | Scouts see 1 step farther. "Lookouts" is only for your land | first |
| **Own judgement** | 3, 8 | By itself, a scout also fetches 1 step farther away | first |
| **Second scout** | 12 | One fetches, one explores | second |
| **Large packs** | 8 | Carries 2 relics, also from two ruins that are close to each other | second |
| **Rumours** | 5, 10 | 2 more ruins show on the map from the start | second |
| **Trails** | 8, 16 | Land where a scout has walked in this run counts as 1 step nearer for its price | second |
| **Climbing gear** | 8 | Scouts cross the range before you can | second |
| **Third scout** | 25 | | third |
| **Deep digging** | 20, 40 | 1 more loose relic in every ruin 7 or more steps away | third |
| **Swift horses** | 30 | +50% walking speed | third |

"Own judgement" is for whoever looks in rarely, "Trails" and "Rumours" for whoever plans.

**Goals:** a row next to the middle, larger than the rest. All three can be seen from the first upgrade on, and the later ones say what they need.

| Goal | Relics | Spend first | Together | Aim |
|---|---|---|---|---|
| **Bridge** (was 8) | 15 | 20 | 35 | run 5 to 7 |
| **Mountain pass:** a new building on the range, like a bridge | 40 | 80, and the bridge | 120 | run 8 to 10 |
| **Sea chart:** you have won | 80 | 180, and the pass | 260 | run 12 to 14 |

- The pass costs about 5 times what a bridge does, and each further one ×6.
- **What the bridge and the pass give** is the vaults: 11 relics across the river and 16 behind the range, more for the metal than anywhere else.
- **Winning:** a card says how long it took and in how many runs. A mark at the shrine stays, and opens the card again. The game goes on if you like.

## The steps

All on one branch, `scouts`. Each step ends with a commit that passes `cargo xtask verify`. That includes the browser tests, so **each step brings its own pictures, texts, presets and changed tests.**

**0. Notes.** Note 48 in `FEEDBACK.md`: the order of the goals, and map 2 as winning. Keep today's numbers (`cargo xtask keep`) and today's bot report. Write a table of relics per run for both bots, to check the goals against.

**1. The island.**
- `map.rs` deals by distance and part. `maps.toml` gets the two courses, ruins by place, and the list of seeds. Old maps and golden replays keep their layout.
- Price by distance as an optional field, so that golden data keeps "too far". The checks that the castle reaches the coast and that the tables are long enough change with it.
- Peaks can't be claimed before the upgrade. The river still can, for a harbour.
- Next seed when setting sail, and new fog. The same for a lost save: a seed that isn't in the list is replaced.
- Small ruins, old town, temple, high peaks: data and pictures.
- `hex-sim -- islands` checks and lists seeds, and a test repeats it for the 20 in the data.
- **Page:** price per tile, the meaning of the lines, "Too far away", tutorial texts about reach, "a new island" in the text and button for the next run, camera limits. Browser tests that count on today's island.
- *Done when:* tests cover walls without gaps, exact counts, prices beyond the reach with free claims, new fog, and the next island.

**2. Goals, and the bots on the new island.**
- The bridge's new price, the pass as a building with pictures in three directions, and the row of goals.
- Map 2 goes: coast, gold veins, gold mine, fishing docks, six upgrades, the gold hint, the preset. The numbers move to `docs/expansion.md`. Taverns no longer name those buildings. The resource "gold" stays in the code, because saves contain it. `sea_chart` keeps its name, and now wins.
- Bots: a price for each tile, two kinds of bridges, far ruins. The searching bot looks at the new island after each start.
- *Done when:* the first 4 relics take 60 to 75 minutes (66 now), and runs 1 to 3 give relics as fast as today, within 10%. **If not, I fix the island before going on.**

**3. Scouts, in `core`.** A file of its own, `scouts.rs`.
- State in the run, actions for orders, reasons why not, and all that the page shows.
- **One function for time passing,** also for the bots' quick way and the dev menu's "skip until affordable", which have their own today.
- Time in one piece or in many small ones must give the same. A test with many random splits and three scouts proves it.
- Saves, replays, damaged and lost saves, presets. Old replays keep their hash.
- *Done when:* tests cover exploring everything, fetching, two scouts, orders taken back, no way there, land surrendered on the way home, and setting sail with a full bag.

**4. The scout tree,** with an icon for each upgrade, a colour and a large picture for the section, and lines in "Your bonuses". `refunds` goes up by 1, so everybody gets their relics back.
- *Done when:* a test for each upgrade shows what a scout then does differently.

**5. The page for scouts.**
- **Map:** scouts walk smoothly from tile to tile, with a thin dotted line to where they go. A mark for loose relics on ruins.
- **Scouts panel:** what each one does, how long it still takes, the orders. On a phone it stays small until you tap it. A quiet sign when a scout comes home or has nothing to do, without anything jumping.
- **Tile panel:** "Send a scout", with how long the trip takes and what it brings. Ruins show both parts.
- **Relics panel** and the question before setting sail.
- **When you come back:** what the scouts brought and found.
- **Winning:** the card and the mark.
- **Performance mode** shows the same without movement.
- **Tutorial:** hints for the first scout, sending it, the first vault, and the three goals.
- **Wiki:** scouts, ruins by kind and distance, price by distance, nothing about gold.
- **Dev menu:** finish the scouts' trips now, choose the island, win. Presets: first run with scouts, scouts with far ruins, at the range, just before winning.
- *Done when:* a browser test goes from tapping an order to the relic, and I looked at all of it on a computer and a phone screen.

**6. Balance.** Two bots with scouts: one always there who gives orders, one who looks in three times a day. Always the same 20 islands.

| Target | Now | Wanted |
|---|---|---|
| First 4 relics | 66 min | 60 to 75 min |
| Run 4, time to 6 relics | 99 min | 90 to 130 min |
| Run 4, relics after 8 h | 26 | 23 to 30 |
| Orders against none after 4 h, loose relics, first upgrades only | - | at least 1.4 times |
| **Best length of a run, with every scout upgrade** | 58 min | at least 60 min |
| Bridge, pass, Sea chart, looking in 3 times a day | - | runs 5–7, 8–10, 12–14, in 4 to 7 days |
| Bridge and pass earn back their relics | - | within about 4 runs |
| Best way to grow | - | not the same on more than 80% of islands |
| Every scout upgrade | - | saves time when you can first afford it |

- **Short runs again and again** are the largest danger: three fast scouts can empty the near ruins in half an hour. If that pays best, the Third scout and Swift horses get weaker first, then the least number of relics to set sail grows.
- **The best way to grow** is the weak spot from the proposal. I change prices of distance and vaults once or twice, and then tell the owner instead of tuning forever.
- Reports are written again: `pacing`, `upgrades`, `news`, `deep`.

**7. Speed.** Twice the tiles. Measure the page and the bots before and after (`reports/speed.md`). The map must hold 30 pictures a second.

**8. Finish.** `DESIGN.md`, `DECISIONS.md` (3: same map every run, 30: hard limit by castle level), `SHRINE.md`, `TICKETS.md`. The code-review skill, fixes, push, and a preview link. **Not merged** until the owner says so.

**9. A larger balance pass,** once everything is in and reviewed. [owner]
- Hours of the searching bot and the career bots on the real thing, instead of quick checks.
- **The shrine as well:** what each upgrade costs and gives, and where it stands. Upgrades may move.
- **Fewer directions to start in from the middle.** [owner: too many right now] Count them, choose the few that a new player should see first, and hang the others farther out.
- Look at the new tree on a computer and a phone, and review again what changed.

## Not in this

Different things in ruins (metal, food, maps), roads, better land, desert, real river banks. All stay as ideas.

**A new game is needed.** Whoever has a save gets all relics back, and starts a new run.

## What the reviews changed

| Found | Changed |
|---|---|
| **Land for free:** the upgrade for free claims made any distance free | Free claims must be used first, in the first two circles (the owner's choice) |
| **The order of vaults was a trap:** the same four could cost twice as much | The price depends only on the place |
| **The goals took 370 relics,** far too many for 14 runs | 260, and a table of relics per run first |
| **The bridge gave too little,** as scouts cross the river anyway | Old towns give 11 relics together |
| **You couldn't send a scout into the fog** | From the edge it goes on exploring there |
| **Three orders in all** were too few for a night | Three for each scout, and one button for all known ruins |
| **Faster digging was hardly noticed,** a minute per trip | Digging takes a larger part of a trip, walking less |
| **Good late upgrades came last,** when you have nearly won | Deep digging and the Third scout cost less |
| **Short runs again and again** had no target | A target, and what to weaken first |
| **Steps couldn't pass the checks:** browser tests want pictures at once | Each step brings its own pictures and tests |
| **Bots would have played with scouts standing still** | One function for time passing |
| **A river that moves makes an equal mix impossible** | Fixed courses, which also helps real river banks later |
| **The Sea chart would have been hidden** for ten runs | All three goals show from the start |
