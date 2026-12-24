# Feedback

Notes from the owner's playing, collected until there is enough for a balance round. **The owner** is what they said. The rest is Claude's: how it works now and what to think about, and not decided.

New notes go under "Open", with the next number (37) and the date. When one is built, shorten it to a line or two under "Built". The long version stays in git: `git log -p FEEDBACK.md`.

## Open

### 3b. The church at castle level 4? (2026-12-23)
The castle can hold back buildings, as it does with the harbour. The church could be next. Only a few, because many buildings already wait for the shrine, and two locks on one building are confusing.

### 4. The Sea chart behind castle level 5 feels odd (2026-12-23)
**The owner:** To a player, the map and the shrine are very separate screens. Balancing and gating here need a lot more discussion.

- Which screen should lead to a new map: the shrine, the map, or the moment you set sail?
- Should the way there be something you do on the map, such as a shipyard, a harbour or a far landmark?
- If a run's goal unlocks something in the shrine, the game has to say so on the map, when it happens.

### 5. Upgrades for rushers and for long runs (2026-12-23)
**The owner:** Have upgrades that suit both players who push one run for long, and those who rush, such as a faster start. Upgrades that change how fast prices rise are welcome too.

- **For rushers:** more starting stock, free claims, a higher castle at the start, or double income for the first 10 minutes. Little use in a long run.
- **For long runs:** prices that rise more slowly, more storage, or every fifth level counting double. Little use in the first hour.
- Slower price rises get stronger the longer a run lasts, so take small steps and measure them in long runs.
- `IDEAS.md` has a list. Of these, starting stock, free claims and a higher castle exist.

### 21. A clear goal: the way to island 2 (2026-12-24)
**The owner:**
- Players should know that island 2 is a goal to work towards.
- Tell them that they will get gold there to spend at the shrine. Until they see gold, they know to focus on relics.
- A hint when they have too many relics: maybe it is time to move on.
- Maybe you must "finish" map 1 before map 2. A later upgrade from map 2 could let you start there directly.
- Loading cargo for relics belongs here, not to map 1's castle level 4.

**This changes a decision:** gold is a secret now until you can go there.

**To try:**
- **Guidance:** after the second run, a line at the shrine such as "Goal: the coast, where there is gold", with what is still missing.
- **The hint:** when the relics to spend would pay for the Sea chart, or little is left to buy for relics alone.
- **Finishing map 1:** something you do on the map and not only buy, which also answers note 4. Such as a lighthouse or a shipyard on the far bank, which needs castle level 5 and a bridge.

**Open, for the owner:** is map 1 finished once and for all, or again in every run until you have that upgrade? Claude leans towards once. Otherwise every run spans both islands.

### 22. Island 2 as a new start with more to do (2026-12-24)
**The owner:** Maybe scale the costs on island 2, so that it feels a bit like the start of island 1 again, but with more stuff. Maybe move some of the upgrades for more places to build there. Maybe more complex boosts, such as +X to all Y within 2 or 3 tiles, with only one of them on each map.

- **The owner, later the same day:** soon we need to talk about what map 2 is, but more iterations are needed first.
- **Costs:** if everything there costs 50 times as much, the upgrades from island 1 are what makes it possible, and early choices matter again.
- **Places to build:** island 1 now opens up something in most runs. If many of those move, it needs fewer runs, or something else that is new.
- **Boosts with a range:** one spot then decides the plan for the whole map.
- **Later:** the first few runs come first.

### 25. Wood and stone should maybe be symmetric (2026-12-24)
**The owner:** Why does the quarry give half as much as the lumberjack? For metal it makes sense, but wood and stone should maybe be symmetric.

- **Now:** a quarry gives 0.42 per second and a lumberjack 0.6, so 70%. The castle itself gives half as much stone as wood, 0.3 and 0.6. With one of each, that is 0.72 stone and 1.2 wood.
- **Why:** most things cost less stone. Land costs 40 wood and 20 stone, and castle level 2 costs 1,000 and 700. The buildings themselves are already mirrored.
- **Seen in the owner's second run (note 27):** stone was what they waited for at the end, with 6,000 left next to 204,000 wood. That was with five quarries and four lumberjacks. Churches cost half as much stone again as wood.
- **To think about:** early on, with more stone alone, wood is what you wait for, and stone piles up. So land and the castle should cost about as much of both too. Then the first runs get a little faster or slower, depending on the new prices.

### 26. The first run took 50 minutes for 4 relics (2026-12-24)
**The owner:** Playing at 10x speed, I got 4 relics in 50 minutes.

- 50 minutes on the game's clock, so about 5 real ones.
- **Compared:** the target is 60 to 120 minutes. The bot that is always there needs 1h 21m for 4 relics, and the best plan found sails with at least 3 after 30.
- **The speed:** at 10x, a second of thinking costs ten seconds of game time. So the same choices at normal speed could be quicker still.
- **To think about:** the owner knows the game well, and a new player is slower. The 60 to 120 minutes should fit a new player, so this alone is no reason to change prices.

### 27. The second run took 4h 19m for 23 relics (2026-12-24)
**The owner:** Second run, 4h for 23. Read from the save they sent, in game time. The run before had bought the central upgrade, lumber mill, mason's yard and smelter.

| After | Relics | What happened |
|---|---|---|
| 0:37 | 2 | Castle level 3 and the first ruin. Something was bought nearly every minute until here |
| 1:55 | 8 | Nothing bought from 0:37 to 1:43, though castle level 4 could be paid from about 0:45. Then that, a church and the second ruin |
| 3:32 | 12 | The second church. Almost nothing bought from 2:22 on |
| 4:19 | 23 | The third church, a level more for all three, and the third ruin |

- **Churches gave 14 of the 23,** 9 for themselves and 5 from faith. Ruins gave 7 and the castle 2. The guideline is that nothing gives more than half.
- **The last 47 minutes gave 11 relics,** almost half. So staying longer paid off, and the slow part was the middle.
- **Food had little use:** 77,000 of 91,000 was left, from one farm.
- **The owner:** It wasn't very optimized, with a wait of an hour in the middle while cooking. The last 2.5 hours were skipping time until the next church.
- The cooking was 0:37 to 1:43, so the run could have been about an hour shorter.
- **To think about:** after about 1:50 there was one goal left, the next church, and little else worth buying on the way. For someone who looks in a few times a day that is fine. For someone who stays, run 2 needs more to do there, or a reason to sail sooner. They had 8 relics at 1:55 and needed only 4. Cheaper churches alone would make the wait shorter, but give churches an even larger share.

### 28. One warehouse is enough, so land is no choice (2026-12-24)
**The owner:** Warehouses are too good. I almost never need two, because it is cheap enough to upgrade the one. That takes away choices: there are enough plains for churches and boosts, which is another reason why there is no big need for the "place in other areas" upgrades.

**The owner, on those upgrades:** They are good to take once they are cheap enough. They are probably never better than +25% to a resource, but when you have that and its next level costs twice as much, they might be worth it. There is also the human side: they remove some frustration, which might make the run feel easier.

- **Now:** a level more costs 2.1 times as much and gives 2.1 times the room. A second warehouse costs the same for the same room, but also takes a tile. So upgrading always wins.
- **In the second run (note 27):** one warehouse at level 9 at the end, for 860,000 of everything. Two others were built and torn down again. Of the 9 plains they owned, 7 had other buildings: 2 churches, 2 smelters, 2 mason's yards and a lumber mill.
- **To try first:** each level gives less extra room, such as 1.7 or 1.8 times the one before, at the same price. At 1.7 a level 9 warehouse holds about 200,000, so the same room needs two to four of them. A second one is then cheaper than a level more, and land is what it costs.
- **Watch out:** in the first simulation, slower growth filled most of the land with small warehouses. The first run and visits after a night need enough room too, so the first levels should stay as they are.
- **Other ways:** the castle's level limits the warehouse's, or a store for just one resource, like the granary in `IDEAS.md`.
- **The upgrades for more places:** if land gets scarce, they get stronger by themselves. So change warehouses first, and their prices after that.

### 29. Castle cellars is too bad an upgrade (2026-12-24)
**The owner:** It doesn't really solve anything.

- **Now:** 200 more room per level, 800 for all four, for 10 relics. A first warehouse gives 700 for 18 wood and 12 stone, and its second level brings that to 3,199. The bots saved no time with it either.
- **The two after it have the same problem:** Castle vaults gives 3,000 more room for 38 relics, and Grand vaults 30,000 for 160.
- **The owner chose:** the castle also works as a warehouse of the castle's own level, for 1 relic. It is meant as a convenience, because higher warehouse levels soon make it meaningless. So it is bought once, and gives about 19,000 at castle level 4 with today's numbers.
- **Still open:** what the two after it become. Claude would drop them, or have each one add levels to the castle's warehouse.

### 30. The third run took 7h for 40 relics, by saving for churches (2026-12-24)
**The owner:** I played this one for "longer", and skipped even more time to save for churches. Read from the save, in game time:

| After | Relics | Of those from churches and faith |
|---|---|---|
| 1:04 | 10 | 3 |
| 2:45 | 21 | 14 |
| 4:38 | 32 | 25 |
| 6:59 | 40 | 33 |

- **Churches gave 33 of the 40:** 24 for themselves (four at level 3) and 9 from faith. Ruins gave 5 and the castle 2, and neither gave any more after 1:04. So a longer run is a church run, with nothing else to go for.
- **Relics per hour:** 9.4 after 1:04, 7.6 after 2:45 and 5.7 at the end. So shorter runs are better for someone who stays, and longer ones for someone who is away. That is as decided.
- **Stone again (note 25):** each church waited for stone. At the end there were 41,000 stone and over a million wood, with six quarries and four lumberjacks.
- **Food had no use (note 27):** 351,000 of 381,000 was left.
- **One warehouse again (note 28),** at level 9.
- **Castle level 5 was never bought,** though it was affordable near 5h. It costs 120,000 stone, which is stone for churches, and gives 1 relic and a little income.
- **To think about:** something besides churches that gives relics after castle level 4, and that costs wood and food. That uses what is left over, and gives a long run more than one goal.

### 31. Old foundations is worse than a second level of Supplies (2026-12-24)
**The owner:** It is just worse.

- **Now:** Old foundations costs 5 relics and starts the run with castle level 2, which is worth 1,000 wood and 700 stone. The second level of Supplies gives exactly that for 2 relics, to spend on anything.
- **The owner, on Claude's ideas for a higher castle level:** you are trying too hard to keep the upgrade. Replace it with something easier that players still want, or keep it on theme with the upgrades that come after, or replace it with one of those.
- **To do:** drop it, and move Full holds into its place: 10,000 wood and 8,000 stone at the start, for 6 relics. It continues Supplies, and anyone can see what it is good for. Master builders then grows from it. For the Sea chart see note 36.

### 32. A little more to start with (2026-12-24)
**The owner:** You should probably always start with a small amount of resources, to give the player more to do in the first minute.

- **Now:** 30 wood and 15 stone. In the second run, that was a lumberjack after 3 seconds, a quarry after 14, a warehouse after 36 and the first claim after 58.
- **To try:** about 80 wood and 55 stone, which pays for all four at once. It saves about a minute, so it changes nothing later.

### 33. What does a new building do? (2026-12-24)
**The owner:** When unlocking a building, I have no idea what it will do, at least on the phone. The tavern and the town hall are all a mystery.

- **Now:** the shrine only says "Unlocks the lumber mill", on a computer too. On the map, you only see its price and what would change on that tile. For a booster without neighbours that is nothing.
- **What it costs the game:** a tavern turns food into more of everything next to it, and the owner had food left over in both long runs (notes 27 and 30). Nothing told them.
- **To do:** one sentence for each building, such as "Gives each lumberjack next to it +10% per level. Stands on plains." Shown at the shrine before you buy, and on the map where you build. The numbers come from the data, so that they are always right.

### 34. Faith can't be seen anywhere (2026-12-24)
**The owner:** It is a kind of resource, so I want to see at least x/y.

- **Now:** it is hidden in the box that opens when you tap the number of relics.
- **To do:** a line with the other resources once you have a church: faith towards the next relic, such as 8.8 / 152, with the time until then in its box.

### 35. Taverns seem complex (2026-12-24)
**The owner:** What's the balance thought on taverns? It seems complex.

- **The thought:** a mill gives +10% per level, but only to lumberjacks. A tavern gives +6% to every producer next to it, so it is the better one in a mixed corner, with three or more neighbours that would otherwise need different boosters. Eating food was meant to give food a use. How it works was Claude's guess, not a decision.
- **What is wrong with it:** the food it eats, 0.2 per second per level, hardly matters. One farm at level 1 feeds it, and farms grow faster than its hunger. But the player has to understand income, hunger, and that nothing works when there is too little.
- **To do (the owner agrees):** it no longer eats. Building and upgrading it costs mostly food instead. Then it is "+6% per level to everything next to it, paid with food", and a real use for the food that is left over (notes 27 and 30).

### 36. Nobody may miss the Sea chart (2026-12-24)
**The owner:** We need to make sure people don't miss it. We can highlight it even without unlocked neighbours, move it to the core, or something else. Any suggestions?

- **Now:** it is far out in the land section, and hidden until you own an upgrade that it grows from. It costs 40 relics, needs two other upgrades, and castle level 5 in some run. Nothing tells you any of that before.
- **The owner decided:** visible from the start, locked behind relics spent, and cheaper, maybe 20.
- **How** [default]: next to the middle, growing from the central upgrade only, larger than the others and with its own picture of a ship and an island. It says "Spend 40 relics here first: 12 / 40", and after that its price.
- **How many to spend first** [tune]: 40. With the 20 it costs, that is 60 in all, a little more than today's 40 and the upgrades in front of it. The owner earned 67 in three runs, so they could have gone after the third.
- **Castle level 5 is no longer needed for it** [default], so that there is one condition and not two. Then level 5 needs a better reason of its own (note 30).
- Counting what was spent comes with ticket 13.
- Goes with notes 4 and 21, and answers part of them. Gold stays a surprise: the text only says that it leads to a new island.

### Seen by the bots, not yet by the owner
- **Boosters matter little in short runs:** 20 to 40% with the best plans found. Bots have 0.4 to 0.9 next to each producer, and the prices assume 2.
- **Storage, the windmill, the tavern and church upgrades do nothing for short runs.** See `reports/plans.md`.
- **The first visit after a reset takes up to 59 clicks,** because the island has to be built again. Repeating the last run's buildings with one button could be an upgrade.
- **From run 19 there is little left but percentages.** That needs new content.
- **The cheaper church (note 23) isn't measured in later runs,** where upgrades make churches cheaper still.

## Built

| # | The owner said | What came of it |
|---|---|---|
| 1 | Too many clicks in the first minutes. Upgrades could start dearer, so that new land matters more, and buying many at once would help | Dearer levels, and "Buy 5 levels". Then half as many levels, see 14. A run takes 130 to 210 clicks |
| 2 | The lumber mill gets past 100% too early, which isn't tactical enough. Why is it better than the mason's yard? | Both give 10% per level with mirrored prices. Smelter and windmill 15% |
| 3 | Buildings can stand in too many places at the start. Open that up bit by bit with upgrades | 11 upgrades for more places, from 1 to 20 relics |
| 6 | The small symbols in the shrine are confusing. Stone and metal look too alike | One large, faint picture behind each section. Metal is a bar, relics a chest |
| 7 | Clicking a plus should buy the land. Then: too easy by accident, make it a double click | One click selects and shows the price, two buy |
| 8 | Something new every run or every other. The player looks in once a minute at first, and every 30 minutes later | All of the first 18 runs bring something new, measured in `reports/news.md` |
| 9 | A lumberjack should mostly cost stone, and a quarry wood. 60–40 or a bit more | 65–35, for the mill, the yard and the levels too |
| 10 | Highlight what you can afford to upgrade, subtle but clear | A small green arrow that doesn't move |
| 11 | Show the time until a store is full, maybe also until 2× | "Full in" and "2× in", in the box for a resource |
| 12 | The core is called the castle, and its level can hold back buildings. The harbour is so cheap that you want to reset too soon | The harbour needs castle level 3 |
| 13 | The tutorial's level 5 warehouse is too strict. Then: never mind | Level 3, because levels are bigger now |
| 14 | Fewer levels that each do more, about half as many | Each level adds twice the first one, and costs 2.1 times the one before |
| 15 | Churches cost far too much. "I went for one church and then the ruin, and the ruin is so much better" | A quarter of the price, but the next one and each level get dearer faster. Then see 23 |
| 16 | Why +15 this run? It seems to count old relics | The box says where each relic comes from |
| 17 | Ruins count in the first runs, and the tutorial should say so. The castle shouldn't make them pointless: 1 relic per level from level 3 | 1, 2 and 3 relics for levels 3 to 5. The tutorial has a step for two ruins |
| 18 | Each area of the shrine starts with its booster. Upgrades for boosters give 5% and double in price. Count on 2 boosters for each producer, 3 at best | Built like that. `SHRINE.md` has the prices |
| 19 | "Costs 20% less" should say that it counts for upgrades. Discounts should multiply | Both |
| 20 | The minimum to set sail must never force long runs. It only nudges against tiny runs forever | It stops at 9 relics, not 20 |
| 23 | Too few relics right after castle level 4. Not a whole new building: change the first church, which also rewards leaving the game overnight | Half the price for the first church, and the first relic from faith after 28 minutes instead of 83. The quickest runs stay the same. Two hours in run 2 give 18 relics instead of 14, and a church left alone for 8 hours 6 instead of 4 |
| 24 | The minimum to set sail should grow by just 1 each time. Too many quick runs are solved with hints and the like. Far ruins may give more in a later balance round | It grows by 1 instead of 2, still up to 9. The hints aren't built yet, see 21 |

## Decided on the way
Those about the game itself are in `DESIGN.md`.

- The first few runs come first. Island 2 and the way there wait until the owner is happy with them. (2026-12-23)
- Short and deep runs may take turns being the best. (2026-12-23)
- Bots that play too badly are useless. The careless one saves for what it picks, goes for relics every other time, and buys no water that it has no use for. (2026-12-23)
- The birds are gone, because they were distracting. They come back only if they get much better. All effects and animations get a look of their own later. (2026-12-23)
- The map draws 30 pictures per second, to be easy on phones. (2026-12-23)
- Quick checks for each change, and thorough measuring only every few changes. (2026-12-24)
