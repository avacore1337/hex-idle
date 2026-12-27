# Feedback

Notes from the owner's playing, collected until there is enough for a balance round. **The owner** is what they said. The rest is Claude's: how it works now and what to think about, and not decided.

New notes go under "Open", with the next number (65) and the date. While a branch waits for a merge, a note says whether it is about that branch or about the game in general. When one is built, shorten it to a line or two under "Built". The long version stays in git: `git log -p FEEDBACK.md`.

## Open

### 3b. The church at castle level 4? (2026-12-23)
The castle can hold back buildings, as it does with the harbour. The church could be next. Only a few, because many buildings already wait for the shrine, and two locks on one building are confusing.

### 4. The Sea chart behind castle level 5 feels odd (2026-12-23)
**The owner:** To a player, the map and the shrine are very separate screens. Balancing and gating here need a lot more discussion.

- Which screen should lead to a new map: the shrine, the map, or the moment you set sail?
- Should the way there be something you do on the map, such as a shipyard, a harbour or a far landmark?
- If a run's goal unlocks something in the shrine, the game has to say so on the map, when it happens.
- **Partly answered (note 36):** it no longer needs castle level 5, but relics spent. That stays within the shrine.

### 5. Upgrades for rushers and for long runs (2026-12-23)
**The owner:** Have upgrades that suit both players who push one run for long, and those who rush, such as a faster start. Upgrades that change how fast prices rise are welcome too.

- **For rushers:** more starting stock, free claims, a higher castle at the start, or double income for the first 10 minutes. Little use in a long run.
- **For long runs:** prices that rise more slowly (built, see note 38), more storage, or every fifth level counting double. Little use in the first hour.
- `IDEAS.md` has a list. Of these, starting stock and free claims exist. A higher castle did, and was worse than starting stock (note 31).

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

- **Built in ticket 14:** each level adds 1.75 times as much room as the one before instead of 2.1, at the same price. The first two levels are the same. For one level 9 warehouse from before you now need about three.
- **To see when playing:** do you build a second one now, does land get scarce, and is a visit after a night still worth it?
- **After that:** the prices of the upgrades for more places. If land gets scarce, they get stronger by themselves.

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
- **Stone again:** each church waited for stone. At the end there were 41,000 stone and over a million wood, with six quarries and four lumberjacks. Wood and stone are equals since ticket 14, see 25 under "Built".
- **Food had no use (note 27):** 351,000 of 381,000 was left.
- **One warehouse again (note 28),** at level 9.
- **Castle level 5 was never bought,** though it was affordable near 5h. It cost 120,000 stone, which is stone for churches, and gave 1 relic and a little income.

**Not solved by ticket 14, to talk about with the owner:**
- **Relics late in a run** from something besides churches, which costs wood and food. That uses what is left over, and gives a long run more than one goal. In the bots' long runs, churches still give more than half.
- **A reason for castle level 5,** now that the Sea chart doesn't need it.
- **The Sea chart's 20 and 40.** A bot that looks in three times a day can go to the coast after not quite 2 days and 5 runs. The target is 3 to 5 days.

### 37. More of the same kind stays cheap forever (2026-12-25)
**The owner:** The base cost for standard buildings grows so slowly that it's never relevant. You shouldn't always be able to fill all the land you can afford with buildings of the same type. So the cost has to grow much faster than land.

- **Built in ticket 16:** one more of the same kind costs ×2.3 instead of ×1.15. Land stays at ×1.26. The 5th lumberjack costs 28 times the first one instead of 1.7 times, and the 8th 340 times instead of 2.7.
- **To see when playing:** does it make you mix, or does it only feel like a punishment? Is a second and third warehouse still worth it (note 28)?
- If it is too much, 2.0 is the next softer step. Below 1.8 it stops to matter.

### 38. Upgrades that change how prices grow (2026-12-25)
**The owner:** There should be more upgrades in the shrine that alter the growth curves. For people who do deep runs. They don't need to matter much in shallow ones.

- **Built in ticket 16:** eight of them, listed in `SHRINE.md`. Together they save 18% of the time to 10 relics and 37% to 60.
- **Open:** the four for villages save little by themselves. Are they tempting, or should they be one upgrade for all kinds?

### 39. The wiki's numbers inside the game (2026-12-25)
**The owner:** How can we tie the wiki data into the game? I really like what Factorio and Oxygen Not Included have. We have less fluff and more number charts though.

Nothing is built. The suggestion, in steps that each work alone:

1. **Numbers where you decide.** The box of a building gets a "Numbers" part that opens: its price and income for the next levels as a small chart, with a dot where you are, and how long the next level takes to pay for itself. With your own upgrades and boosters counted in, which the wiki can't do. The same for land and for "one more of this kind".
2. **A book that knows what you look at.** Like the database in Oxygen Not Included: one key or a "?" on any building, resource, terrain or upgrade opens its page over the game. Each page is numbers, charts and links: made by, used for, boosted by, stands on, unlocked by. Every name is a link, and there is a way back and a search. The wiki's cards become these pages.
3. **It fills as you play.** Only what you have seen has a page. The rest are "?", so it hides gold and the coast until then, and shows that there is more to find.
4. **Your own history,** like Factorio's production graphs: income, relics and stock over this run, with lines for the last runs. The most useful one is relics per hour, because it shows when to set sail.
5. **What if:** pick two upgrades or buildings and see their curves together.

- **Start with 1 and 2.** They reuse the charts and wording of the wiki page. 4 needs a new thing to save, about a point per minute.
- **On a phone:** a page fills the screen, and a tap on a chart reads its values.
- **The wiki page stays** for comparing versions of the balance, which players don't need.

### 40. Why does level 2 cost an extra jump? (2026-12-25)
**The owner:** I get that it might be for balance, but it's weird for the user, right?

- **Built in ticket 17:** every level costs ×2.5 the one before, and warehouse room grows ×2.1 per level. Before, level 2 cost ×5.25 and each later one ×2.1, and room had a jump of its own.
- **What changes:** levels 2 to 6 are cheaper, up to half the price for level 2, and later ones more expensive. The first ship comes about 13 minutes sooner for the bots. Warehouses hold less up to level 5 and more from level 6.
- **To see when playing:** are the first levels too easy now, so that new land matters less (note 1)? Then ×2.6 or more is the next step, with fewer than 25 levels.

### 41. Bridges must stay a choice that matters (2026-12-25)
**The owner:** They should get more expensive fast. "As many as you like" was only about the old limit of one. The first should be a bit expensive for where the player is, and the next one 4 to 10 times as much. With today's water nobody will probably ever build a second one.

- **Built in ticket 17:** the first costs 20,000 wood and stone and 4,000 metal instead of 7,000 and 850, and each next one ×6 instead of ×1.15.
- **To see when playing:** is the far bank still worth it in the first run after buying the upgrade?

### 45. You build nearly only in the centre, and only waiting is rewarded (2026-12-25)
**The owner:** I want more choice in area. Right now you end up building pretty much only in the centre. Building further away should be a choice if there is some nice land. And churches pretty much only reward passive play, so something with a reward for active play is interesting. It shouldn't be strictly needed.

- **The simple bot does the same:** after 4 hours of its fourth run, 24 of 35 claims are within 3 steps. Far land costs the same and has the same mix, so nothing is worth the way.
- **Nothing is built.** [`docs/outward.md`](docs/outward.md) has ideas: better land farther out, a scout with jobs, and ways to claim.

### 46. The middle of the game is about scouts (2026-12-25)
**The owner,** on the six proposals in [`docs/proposals.md`](docs/proposals.md): The proposals should focus on how scouting could work, and tweak existing features or add smaller ones to work with it.

- **They scout, so the map has to be bigger and a bit randomized.** Then you might have to grow in one direction, instead of mostly taking what is around the core.
- **Relics would become less stale farther out.** Now the distances are so short that it's a no-brainer to take them. Where do ruins fit into the new system?
- **If scouts should reward active play, they need to earn relics in some way,** direct or indirect, since that's the easiest to balance.
- **Scouts need to be worth it for this mid game,** not for map 2.
- **About 20 fixed seeds:** yes. Then there can be rules that the generator doesn't guarantee, and islands that don't fit are thrown out.

| Idea | The owner |
|---|---|
| Better land, old workshops | Not bad, but icing on top and no reason for scouts. Saved for later. Added percent is interesting early, multiplied late, or an upgrade makes it multiply |
| Roads | Liked. To explore separately: what would they be, and how do they look without paving tiles at random? |
| Lighthouse, or a variation | OK, but not the focus now |
| Shaping land | No |
| Expeditions | No, feels disconnected |

Nothing is built. The proposals that follow from this are in [`docs/scouting.md`](docs/scouting.md).

### 47. One island, squeezed between a river and a mountain (2026-12-25)
**The owner,** thinking about the future:

- **A round, bigger island,** maybe with a river on one side and a tall mountain on the other. The bridge comes late, so you are squeezed in between, and the island is in effect wide.
- **The player should only be on one island.** Map 2 becomes a thing only when we run out of fun things here.

Nothing is built. What the band does to the scouting proposal is in [`docs/scouting.md`](docs/scouting.md), under "The band". Open: what happens to the Sea chart, which leads to map 2 today and is the largest goal at the shrine.

### 48. Three goals, and map 2 means winning (2026-12-25)
**The owner:**

- **The bridge is goal 1,** then the tech for the mountains, then the Sea chart.
- **Map 2 stays out of any equation.** For now it is the player "winning". We keep notes on what to do there, for when we build the expansion.
- **Build it, with scouts and the new bigger map.** The scouts' part of the shrine has to matter: more than one, moving faster, digging faster and so on.

[`docs/scouts-plan.md`](docs/scouts-plan.md) is the plan, reviewed twice. It is being built on the branch `scouts`. What had been built for map 2 is in [`docs/expansion.md`](docs/expansion.md).

### 49. Too many directions from the middle of the shrine (2026-12-25)
**The owner:** once the island and the scouts are in and reviewed, spend some time on a bigger balance pass, also of the upgrades at the shrine, and move things around if needed. **Too many directions start from the middle right now.**

**Built:** 5 lines leave the middle now, and there were 10: the lumber mill, the mason's yard, the smelter, the supplies and the bridge. The other sections grow from those.

### 50. The balance pass after scouts (2026-12-25)
Claude's, measured with bots. The full list is in `DESIGN.md` section 6, and what each upgrade gives is in `SHRINE.md`.

**Changed:**

| What | Before | Now | Why |
|---|---|---|---|
| Bridge, relics to spend first | 20 | 30 | Somebody who looks in three times a day had it by run 3 |
| Ruins behind the peaks | 7 and 9 relics | 8 and 10 | The pass took too long to pay for itself |
| Spyglass | 4 | 3 | Gives little |
| Rumours | 5, 10 | 3, 6 | Gives little |
| Swift horses | 30 | 20 | Weaker than the other late ones |

**The owner's answers:** a good base.
- **Short runs again and again pay best** for somebody who never leaves: 44 minutes each, and 843 relics in two days against 545 with runs of an hour. **Fine as it is.**
- **Orders bring only a fifth more** once you have the first scout upgrades. **Fine,** because people will want to send scouts themselves anyway. An idea: scouts with an order are a little faster than those on their own. The owner wants to test the feel first, so it isn't built.

**The owner is going to test:**
- **A scout in run 4 is strong:** 41 relics after 8 hours instead of 30. The owner takes this as a sign to look into how it feels.

**Still open:**
- **Loose relics run out after about 4 hours.** A second or third scout only brings them sooner. Should ruins hold more, or is it fine that scouts are for the start of a run?
- **Careless play became slower,** 6 to 10 times the best instead of 5 to 6. Watch whether you ever feel lost on the larger island.

### 51. In general: the tutorial and the building menu are too big on a phone (2026-12-25)
**The owner:** especially the tutorial, and the building menu a bit too.

Measured on a screen of 390 × 844:
- **The tutorial's card** is 157 high and covers more than half of the map that is visible, including land next to the castle. A smaller one could be a single line with the task, which opens for the rest, with "Hide tutorial" inside.
- **The building menu** for hills at the start of a game is 1,057 high, more than the whole screen. 8 of its 10 buildings are locked, and those take about 70% of it. Locked ones could fold into one line, such as "8 more from the shrine", and prices could stand side by side.

**The owner:** yes, on phones, but start with just a little bit. The tutorial should be half the size.

**Built on `scouts`, only for phones:**
- **The tutorial's card** is 76 high at the first step instead of 157. The longest hint, about the first scout, is 124 instead of about 200. The text is a little smaller, and the buttons are beside the title.
- **The building menu** for hills is 682 high instead of 1,057. Buildings that need an upgrade from the shrine only say which one, and no longer what they would do. Those that wait for a castle level still say it.
- **If that isn't enough:** fold the locked ones into one line, and put prices side by side.

### 52. In general: too many things can be built on hills (2026-12-25)
**The owner:** hills have too many things you can build there.

- **10 buildings in all.** 4 without an upgrade for the place: the quarry, the mine, the mason's yard and the watchtower. 6 with one: the farm (6 relics), the smelter (7), the warehouse (10), the church (12), the windmill (16) and the lumber mill (25).
- Suggestion: hills are for stone and metal, so keep the first 4 and the smelter. Take away the other 5 upgrades, or move them to other land. That leaves 5 holes in the shrine, and fewer places for late runs, so it needs a balance check.
- Folding the locked ones (note 51) makes the menu shorter, but doesn't make hills any clearer.

**The owner (2026-12-26):** do it, but go through all land, so that each kind has a reasonable amount and every building has more than one place once you have the upgrades.

**Built on `places`.** Bold is new, and the rest was there. The table of all places is in `DESIGN.md`.

| Land | Before | Now | What it is for |
|---|---|---|---|
| Plains | 12 | 9 | the village: everything that doesn't make a resource |
| Fields | 10 | 8 | farms and a second place for the village, with the **town hall** |
| Hills | 10 | 5 | stone and metal, and the watchtower |
| Forested hills | 3 | 5 | also the **lumber mill** and the **watchtower** |
| Forest | 4 | 5 | also the **farm** |
| Rich mountain | 2 | 4 | also the **warehouse** and the **church** |
| River | 2 | 3 | also the **watermill** |
| Shallow water | 1 | 2 | also the **windmill** |

- **Only the bridge and the mountain pass have one place,** because they are ways across. A test checks both rules.
- **5 upgrades are gone,** 71 relics together: Tree planting, Hedgerows, Field sawmills, Field stones and Gravel pits.
- **6 upgrades open another place than before:** Slope sawmills, Cleared meadows, Rock cellars (was Hillside stores), Mountain chapels (was Hilltop chapels), Polder mills (was Ridge mills, and costs 6 instead of 16) and River mills (was Terraces, and costs 16 instead of 6).
- **The bots notice nothing:** 121 to 156 hours until winning for somebody who looks in three times a day, as before. They used to buy some of the 5 upgrades, such as Field stones and Gravel pits, but these didn't make them faster.

### 53. About `scouts`: the high peaks stand out in a bad way (2026-12-25)
**The owner:**
- The other pictures share a style, so don't change KayKit's models more than needed. Changed ones need the owner's approval before a merge (the rule is in `CLAUDE.md`).
- Prefers something simpler, such as using the bare mountain instead. It is rather useless early in the game and has no clear role.
- Later (2026-12-26): asked where the version with only bare mountains is.

**Built on `scouts`:** the bare mountain is the wall now, and high peaks are gone as a terrain. So it has one clear role: it is in the way until you build a pass.
- **There are none elsewhere on the island,** or the same picture would sometimes be a wall and sometimes not. The other kinds of land share the room, so there is about a tenth more of each.
- **4 upgrades are gone,** because they were for buildings on bare mountains: Mountain quarries, Mountain mines, Mountain forges and Rock cellars. Double bellows needs only Miners' lanterns now. The watchtower stands only on hills.
- **No picture has the snow tint any more.** The mountain, the pass and both upgrades show KayKit's models in their own colours.
- **6 of the 20 later islands are others,** because the east and the west of the old ones had become too alike.
- It needs a new game.

### 56. In general: warehouses are still way too powerful (2026-12-25)
**The owner:** they still seem way too powerful. Weren't they made much more expensive?

**No, they were made to hold less, and a part of that was given back.** What one warehouse at level 9 costs in all, in wood and the same in stone, and how much it holds:

| | Costs | Holds |
|---|---|---|
| Before ticket 14, in today's amounts | 54,000 | about 1,460,000 |
| After ticket 14 (note 28) | 54,000 | 498,000 |
| Now, since ticket 17 (note 40) | 76,000 | 865,000 |

- "×2.3 for each further copy" (note 37) is only about level 1. A third warehouse starts at 159 instead of 30, and its levels cost the same as those of the first.
- **The next level costs only a small part of what fits already:** 6% for level 5, 8% for level 7 and 11% for level 9. So it is never a choice.
- Claude suggested levels that cost ×3 the one before instead of ×2.5.

**The owner:** three times as expensive as that suggestion, or maybe twice and an even steeper curve. Upgrades from the shrine should make the higher levels possible.

**Built on `scouts`:** twice the price for level 1, and ×3.2 per level. The metal is doubled too. From level 5 on that is about three times the suggestion.

| Level | Cost before | Costs now | Part of what fits already | With all of Carpenters |
|---|---|---|---|---|
| 1 | 30 | 60 | 18% | 21 |
| 3 | 188 | 614 | 15% | 211 |
| 5 | 1,170 | 6,290 | 31% | 2,160 |
| 7 | 7,320 | 64,400 | 70% | 22,100 |
| 8 | 18,300 | 206,000 | 105% | 70,700 |
| 9 | 45,800 | 660,000 | 160% | 226,000 |

- **At the shrine:** Carpenters makes warehouses 30% cheaper for each of its three levels instead of 20%, at the same price. The upgrades for more room help too, because more fits.
- **A run starts with 160 wood and stone** instead of 130, so it still pays for the first four purchases (note 32).
- **Bots that never leave** notice nothing: 4 relics after 67 minutes instead of 66.
- **Whoever looks in three times a day is much slower:** 10 relics after the first night instead of 15, and 5 to 5½ days until winning for the best ones instead of 4. The others need 6 to 7 days instead of 4½ to 5½.
- **To see when playing:** is coming back in the morning of the first run still worth it? If not, ×3 per level is the next softer step.
- **To watch:** the castle's own warehouse got better in comparison, because it doesn't pay for levels.

### 58. About `scouts`: scouts are done too soon, and what they do by themselves feels weird (2026-12-26)
**The owner:**
- The scout moves jumpily at 10×, and hops to the side when it finds ruins. **Fixed:** it glides, and it walks where it also stands.
- It should be possible to click the scout on the map to select it. **Built:** its card takes the place of the selected tile's and says what it does, and a ring marks it.
- "Select where it is going" should be called "Move", and it only selected the tile. In the scouts' section it's unclear what pressing "Explores" does. **Built on `top-bar`:** what a scout does is plain text now, with a button "Move" beside it and on its card. The next tile you press is where that scout goes, instead of what it was ordered to do before. "Send a scout" still picks the nearest free one.
- What it does by itself feels weird: it went back to the castle after the ruins, and then jumped around. What does the 2 on ruins mean?
- The scout got stuck, and never went to the ruins that still had 2. A test should let the game run for long and check that all loose relics are home. **Fixed:** once everything is explored, it also fetches from ruins farther than 6 steps away. The test does that on all 21 islands, without any order. Across the river it needs a bridge, and behind the mountains Climbing gear or a mountain pass.
- It should be possible to switch the automatic mode off. **Built:** a checkbox in the scouts' panel. Without it they only follow orders.
- The 2 needs the relic symbol. **Built.**
- Scouts shouldn't walk on water. **Built:** they need a bridge to cross the river, and go around shallow water. **Also built:** Swimming, an upgrade for 5 relics.
- Maybe the speed should depend on the distance to your own land. Now one scout is done in 5 hours. **Built:** a step takes 40% longer for each tile that it is away from your nearest land. If you claim nothing, one scout is now busy for 16 to 20 hours. Claiming land makes it faster.
- To explore, a scout should take the quickest spot 3 or 4 steps around it. **Built:** 4 steps.
- "Own judgement" is hard to understand. **Taken out:** it let scouts go one tile farther for ruins before they explore, which hardly matters since they fetch everything in the end. Swimming has its place.
- "Second scout" should say "1 more scout". **Built,** for the third one too.

**How it works now:**
- The 2 is how many loose relics are left there for scouts.
- A bag holds one relic, so the scout goes home after each one, to the nearest land you own. Ruins with 2 take two trips.
- By itself it first fetches from known ruins up to 6 steps from the castle. Then it explores near your land first, and farther out after that.

**Built after that:** rules for where ruins are across the river and behind the mountains. The nearest of each is now right on the other side, so you see it early. The one across the river is 4 steps from the castle instead of 5, and has 2 loose relics instead of 1. Without a bridge, Swimming now brings 1.4 relics more in 4 hours, and 0.4 before. Climbing gear still brings about 2.4. The price of Swimming is still 5.

### 59. In general: for the next big balance pass (2026-12-26)
**The owner:**
- No full balance passes in the middle of building features, only a quick check that the game seems roughly playable. The balance may drift a bit. More measured guardrails come later.
- Income should probably rise by a factor too, and not by a very small constant as it seems to now.

**How it works now:** each level after the first adds the same amount, twice what level 1 makes, while its price is ×2.5 the one before. So each level takes about 2.5 times as long to pay for itself as the last one. Boosters add the same percent per level too.

What a lumberjack makes per second, without any bonuses:

| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Now | 1 | 3 | 5 | 7 | 9 | 11 | 13 | 15 |
| ×1.5 per level | 1 | 1.5 | 2.3 | 3.4 | 5.1 | 7.6 | 11 | 17 |
| ×1.8 per level | 1 | 1.8 | 3.2 | 5.8 | 10 | 19 | 34 | 61 |
| ×2 per level | 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128 |

**To think about, not decided:**
- The factor has to stay below the ×2.5 of the price, or higher levels pay off faster than lower ones.
- With any of these factors, the first levels give less than now. Level 1 could make more, or the first step could stay large.
- High levels would matter more, and more land less. Warehouses would need another look too, because the cap fills faster.

**Also for that pass:** careless play. Two of the five careless bots now need about 15 hours for their first 4 relics, and the target was missed before that too.

**Also for that pass:** Supplies. Its levels cost 1, 2 and 3 relics, but the later ones saved less, because income is higher by then. The owner had levels 2 and 3 raised right away, to be reviewed in the pass (2026-12-26). Minutes saved on the way to castle level 3, on 12 islands, with only the Blessing and with a few cheap upgrades more:

| Level | Timber and stone before | Saved | First try | Saved | Now, not measured |
|---|---|---|---|---|---|
| 1 | 1,700 | 5.4 and 4.4 | 1,700 | the same | 1,700 |
| 2 | 1,700 | 2.8 and 2.3 | 3,000 | 3.9 and 3.7 | 4,000 |
| 3 | 1,700 | 1.2 and 1.8 | 5,000 | 3.0 and 1.6 | 8,000 |

In the first try, the later levels were still worth much less per relic than the first, so the owner raised them again, and asked for food and metal too: 1,000 of each on level 2 and 2,000 on level 3. For that, the owner removed the rule that starting supplies never pay for anything that gives relics.

Sailing again and again right away still doesn't work: a run must be worth 3 relics before it can end, and one more each time, up to 9. The supplies pay for 1 or 2 of those.

### 61. In general: go through the symbols (2026-12-26)
**The owner:** a minor task for later. Faith should probably be a cross and not a church. Keep to KayKit.

**Built:** a cross for faith (KayKit's wooden one in lighter wood, because the dark one can't be seen on the dark page; the owner chose it over a golden one), a coin for gold, a gem for relics and a larger scout. In the shrine, a coin marks what gets cheaper, and a cross what gives faith. Supplies shows planks and stone, the vaults show chests without relics, and four small objects are larger.

### 62. What do the church upgrades pay back in a deep run? (2026-12-26)
**The owner** asked for napkin math, so this isn't measured. It takes a run like the owner's third one: 7 hours, four churches at level 3, which is 24 relics from the churches and 9 from faith. "Pays back" is the price divided by the relics it adds per run.

| Upgrade | Price | More relics per run | Pays back after |
|---|---|---|---|
| Pilgrims, level 1, 2, 3 | 10, 25, 50 | 4 each | 2.5, 6 and 12 runs |
| Volunteers, all five | 25 | 4 | 6 runs, and 2 in a deeper run |
| Choirs, level 1 to 5 | 2 to 12 | 0.5 down to 0.3 | 4 runs, up to 42 |
| Bell towers, level 1, 2, 3 | 15, 25, 40 | 0.9, 0.7, 0.5 | 17, 38 and 77 runs |
| Cathedrals, both | 150 | 5 | 29 runs, and 16 to 21 in a deeper run |
| Parishes, all three | 120 | 2 | 51 runs, and 8 to 13 in a deeper run |
| Abbeys, level 1, 2 | 80, 120 | 0.8, 0.6 | 100 and 200 runs |

- "A deeper run" spends 4 to 14 times as much on churches, for four at level 4 or five at level 5.
- **More faith can't pay off.** Each relic needs ×1.5 the faith, so twice as much faith is always 1.7 relics more, however long the run is. Abbeys would have to cost about 5.
- **To compare:** the game is won after about 15 to 19 runs, so whatever needs more than about 8 is never worth it before that.
- **For the next balance pass (note 59):** either cheaper faith upgrades, or a gentler step than ×1.5, which would also make waiting pay more.

### 63. A new baseline for faith and metal (2026-12-26)
**The owner:** add balance notes on faith, maybe an upgrade that changes the cost curve, and make the faith boosts twice as good without checking the result, so that the balance pass starts from a better place. Rich mountains a bit rarer but with 50% more metal, and 20% less metal in general. No balance pass for this.

**What changed, none of it measured:**

| What | Before | Now |
|---|---|---|
| Choirs, per level | +25% faith | +50% |
| Bell towers, per level | +100% | +200% |
| Abbeys, per level | +200% | +400% |
| Hymns, new: 10, 20, 40 relics | | each relic from faith needs ×1.4, ×1.3, ×1.2 the one before, instead of ×1.5 |
| A mine at level 1 | 0.4 metal/s | 0.32, and 0.48 on a rich mountain |
| Rich mountains, share of the land that is dealt out | 12% | 9% |

**For the balance pass (note 59), about faith:**
- The table in note 62 is from before this change. The step of ×1.5 is why more faith gave so little: twice the faith was always 1.7 relics more. With all of Hymns it is about 3.8.
- By hand, for that same run (9 relics from faith): Hymns gives about 1, 2 and 3 more, so its levels pay back after about 8, 11 and 12 runs. That is still long, as the game is won after about 15 to 19.
- **Hymns and the boosts multiply each other.** All of them together turn those 9 relics into about 30. Check that this doesn't make waiting better than playing.
- Bell towers and Abbeys are probably still too expensive without Hymns.
- Cathedrals and Parishes haven't changed. They pay back after 29 and 51 runs in that run.

**About metal:** the first run needs it for warehouses, the castle and ruins. Check how much later the third castle level comes, and whether anybody still builds mines on hills once a rich mountain is in reach.

**About the player who looks in now and then** (the owner, 2026-12-27): three times a day is a bit too little. Such a player still plays for up to 10 minutes at a time in the beginning, and has the longer waits towards the end. They complete the game with far less effort than somebody who is always there.
- The bot for this plays for an hour once, at the very start. After that it comes back after 11, 5 and 8 hours, for up to 20 minutes each time, also right after starting a new run. So it stays long enough, but comes back too seldom early on.
- Before judging the 7½ days of note 72, give it more visits early on and fewer later. How many is still open, and so is the target of 4 to 7 days for it.

### Seen by the bots, not yet by the owner
- **More expensive copies make simple play better** (ticket 16). Bots that buy whatever pays back soonest used to pile up quarries. Now they mix, and got 16 to 40% more relics from many short runs. Players who already mix gain nothing.
- **Are the numbers still consistent after ticket 14?** (2026-12-25, the owner asked.) In working time, nearly all prices are within 5% of before. Boosters stick out: smelters and windmills went from 15% to 10% at the same price, so a percent costs 13 and 12 seconds, and 11.5 for the other two. A percent from a tavern costs 49, so it needs four or five neighbours to beat one of the others, though most of that is food. Suggestion: smelter and windmill at 57 of each, and tavern at 70 food. The bots' times stayed the same with that, because they build few boosters, so it is about what looks fair to a player.
- **Watermills are now better than the special boosters,** 12% per level against 10%, because smelters and windmills went down from 15%. They cost 25 relics and need shallow water, so that may be fine.
- **Boosters matter little in short runs:** 20 to 40% with the best plans found. Bots have 0.2 to 0.9 next to each producer, and the prices assume 2.
- **Storage, the windmill, the tavern and church upgrades do nothing for short runs.** See `reports/plans.md`.
- **The first visit after a reset takes up to 59 clicks,** because the island has to be built again. Repeating the last run's buildings with one button could be an upgrade.
- **From run 19 there is little left but percentages.** That needs new content.
- **The cheaper church (note 23) isn't measured in later runs,** where upgrades make churches cheaper still.

## Built

| # | The owner said | What came of it |
|---|---|---|
| 1 | Too many clicks in the first minutes. Upgrades could start more expensive, so that new land matters more, and buying many at once would help | More expensive levels, and "Buy 5 levels". Then half as many levels, see 14. A run takes 130 to 210 clicks |
| 2 | The lumber mill gets past 100% too early, which isn't tactical enough. Why is it better than the mason's yard? | Both give 10% per level with mirrored prices. So do the smelter and windmill since ticket 14 |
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
| 15 | Churches cost far too much. "I went for one church and then the ruin, and the ruin is so much better" | A quarter of the price, but the next one and each level get more expensive faster. Then see 23 |
| 16 | Why +15 this run? It seems to count old relics | The box says where each relic comes from |
| 17 | Ruins count in the first runs, and the tutorial should say so. The castle shouldn't make them pointless: 1 relic per level from level 3 | 1, 2 and 3 relics for levels 3 to 5. The tutorial has a step for two ruins |
| 18 | Each area of the shrine starts with its booster. Upgrades for boosters give 5% and double in price. Count on 2 boosters for each producer, 3 at best | Built like that. `SHRINE.md` has the prices |
| 19 | "Costs 20% less" should say that it counts for upgrades. Discounts should multiply | Both |
| 20 | The minimum to set sail must never force long runs. It only nudges against tiny runs forever | It stops at 9 relics, not 20 |
| 23 | Too few relics right after castle level 4. Not a whole new building: change the first church, which also rewards leaving the game overnight | Half the price for the first church, and the first relic from faith after 28 minutes instead of 83. The quickest runs stay the same. Two hours in run 2 give 18 relics instead of 14, and a church left alone for 8 hours 6 instead of 4 |
| 24 | The minimum to set sail should grow by just 1 each time. Too many quick runs are solved with hints and the like. Far ruins may give more in a later balance round | It grows by 1 instead of 2, still up to 9. The hints aren't built yet, see 21 |
| 25 | Why does the quarry give half as much as the lumberjack? Wood and stone should maybe be symmetric | Both make 1 per second. A lumberjack costs 14 wood and 29 stone, a quarry the reverse, and land, the castle, warehouses and churches the same of both. All amounts are about 1.7 times as high, so the times stay the same |
| 29 | Castle cellars is too bad an upgrade. It doesn't really solve anything | For 1 relic, the castle is also a warehouse of its own level. Castle vaults and Grand vaults add levels to that (the owner's choice), for 16 and 50 relics in all instead of 38 and 160 |
| 31 | Old foundations is just worse than a second level of Supplies | Gone. Full holds stands there now, for 6 relics |
| 32 | A little more to start with, to have more to do in the first minute | 130 wood and stone: a lumberjack, a quarry, a warehouse and the first claim |
| 33 | When unlocking a building, I have no idea what it will do. The tavern and the town hall are a mystery | The shrine says what each building does and where it stands. The map already did for boosters, now in the same words |
| 34 | Faith is a kind of resource, so I want to see at least x/y | A line with the other resources: faith towards the next relic, with the time until then in its box |
| 35 | What's the balance thought on taverns? It seems complex | They no longer eat. Building and upgrading them costs mostly food, which gives food a use |
| 36 | Nobody may miss the Sea chart. Visible from the start, locked behind relics spent, and cheaper, maybe 20 | Next to the middle, larger than the others. 20 relics, once 40 were spent on others. Castle level 5 is no longer needed, so that level needs a better reason of its own (note 30). Now it is the last of three goals that show up one at a time (note 55) |
| 42 | The tutorial should say what to do at the shrine. Hide the Sea chart behind the first upgrade. Mark the wood, stone and metal boosters as recommended, like the one in the middle, and highlight them | A step for those three, a golden edge around all four until you have them, and the tutorial's card no longer covers the shrine on a phone |
| 43 | At the shrine, the long line to the supplies runs through the Sea chart | The Sea chart is one place farther left and the land section one farther down. The town hall and the surveyors have new places next to the supplies |
| 44 | In the dev menu, separate the technical presets from those for steps in the progress | Two groups in the list: the steps of a game in order, and those for testing |
| 54 | About `scouts`: take out old towns and temples for now, and small ruins too. Too many new things and details that Claude is likely to mistake for decisions later. Just ruins, all the same, and more for the eye if it's needed | One kind of ruins, with one name and picture. What they pay stayed as it was: more when farther away, and most across the river and behind the peaks |
| 55 | About `scouts`: the three goals at the shrine shouldn't always show. One at a time, with a line between them like all other upgrades | The mountain pass shows up once you have the bridge, and the Sea chart once you have the pass. They stand farther apart, in an arc around the middle, because there was no room for a line. This replaces what note 36 says about seeing the Sea chart from the start |
| 57 | In general: it should be possible to close the tutorial's text without hiding it permanently, and both options should exist. Maybe a checkbox to skip the tutorial, but check how most games do it | "Close" leaves only the title on one line, as small as possible, with the usual icon for expanding, which brings the text back. The next step opens by itself. "Skip tutorial" ("Skip all" on a phone) replaces "Hide tutorial" and turns all of it off, until "Show tutorial" below. Other games also keep closing one message apart from a switch for the whole tutorial. Two buttons instead of a checkbox, because that takes one tap and less room. Built on `scouts` |
| 60 | In general: the panel beside the map is a mess. It needs markers between its sections, and the scouts' actions belong with the scouts. On a computer, resources and relics should be in a bar at the top | A box for each part: the selected tile first, then the scouts, then your bonuses, and lines between the things you can do with a tile. "Send a scout" is with the scouts. The bar at the top has resources, relics, setting sail and the shrine. As on phones, only an icon says which resource it is, and the box that opens on hover has the name. On a phone the resources stay where they were. The button that opens the tutorial's text again has two arrows pointing out |
| 64 | About `river-banks`: waves in the river and the sea end in straight lines on a phone. Everything else about the river looks good | The phone rounded the water's numbers in its own way. Now they are whole numbers, which can't be rounded. The white foam along the shore is gone too, because it followed the tiles' straight edges and not the banks |
| 65 | Did the river pieces need a new colour, or was it the wrong colour set from the pack? Go with the original colours, which look much nicer and more coherent | It was the wrong set. The whole map now uses KayKit's summer set as it is, and nothing on it is recoloured. That makes the hills green, the mountains brown-grey, and all water the same blue |
| 66 | On a computer: the top right corner should be for the settings, not the shrine. "Your bonuses" belongs next to the Shrine button, under the mouse, and not in the menu on the right. The wiki should be linked from the settings. Not sure: everything about relics and the shrine should probably be left of the line to that menu. Say "Bonuses", because "your" is redundant in a game | Two versions to choose from, and the owner took the second: resources and relics left of the line, and Shrine, Bonuses and Settings right of it. The bar takes two lines where it doesn't fit in one. On a phone, the three are below the relics, and Bonuses opens with a tap |
| 67 | Maybe the bare mountains should be slightly bigger, to look more impenetrable | Shown as they were, 12% and 25% bigger. The owner took 12%, which closes the gaps between them |
| 68 | Water shows behind the land on the river pieces | The moving water covered the whole tile and spilled a little onto the next one. Now it stays away from the sides with land, where the bank covers what is missing |
| 69 | Replace the scout with the Rogue from KayKit's characters, with the KayKit Character Animations, or without them if that is too much for a phone | The Rogue walks, stands and digs with a shovel, and sits on the horse. The animations are drawn in advance as small pictures, so they cost a phone nothing extra but 180 kB to load. The horse itself doesn't move its legs, because the pack has no animations for animals. The icons and the upgrades at the shrine show the Rogue too |
| 70 | At the shrine on a phone, the text about an upgrade is too big, and "Now" and "Next" in front of every line is too much | One line for both, such as "+25% → +50% stone", and equal amounts share a line. Smaller letters on phones. All of them fit now |
| 71 | Told to go right, a scout first went up into the hills. Is finding the way broken? | It had already left for the hills, and finished that step first. Now it turns around on the spot if that is quicker |
| 72 | Cut all warehouse storage in half. The upgrade that gives storage to the castle should give an amount that fits the cost of the castle's level | A warehouse has room for 600 instead of 1,200 at level 1, and half as much at every level. With Castle cellars, the castle has room for about what its level costs: 1,900, 22,000, 98,000 and 206,000 at levels 2 to 5. It was 3,700, 9,000, 20,000 and 43,000. The tutorial asks for a level 4 warehouse instead of level 3, because that is what the next castle level needs now. Castle cellars costs 2 relics instead of 1, because it is actually useful now (the owner's choice) |

## Decided on the way
Those about the game itself are in `DESIGN.md`.

- The first few runs come first. Island 2 and the way there wait until the owner is happy with them. (2026-12-23)
- Short and deep runs may take turns being the best. (2026-12-23)
- Bots that play too badly are useless. The careless one saves for what it picks, goes for relics every other time, and buys no water that it has no use for. (2026-12-23)
- The birds are gone, because they were distracting. They come back only if they get much better. All effects and animations get a look of their own later. (2026-12-23)
- The map draws 30 pictures per second, to be easy on phones. (2026-12-23)
- Quick checks for each change, and thorough measuring only every few changes. (2026-12-24)
