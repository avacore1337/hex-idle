# A different island every run

Written by Claude on 2026-12-25. The owner asked for more ideas, such as a fixed set of tiles for each distance with random places, and how they work together. It goes on from [`scouts.md`](scouts.md). **Nothing here is decided or built.**

## The short version

1. **The owner's idea works: same tiles at each distance, new places.** Four of five islands made like that are as quick as today's. Fully random ones manage three of five.
2. **The second ring has to take part.** If only the land from step 3 on changes, the first eight claims stay exactly the same.
3. **It changes what I said about scouts.** With new land, the fog comes back in every run, and scouts have a real job again. The land itself is then the thing to find, so special finds can wait.
4. **My favourite combination:** the first run on today's island, then freshly dealt ones, a choice between two of them before each run, and later distance as a price and a scout.
5. **Try the dealing alone first.** It is smaller than anything in `scouts.md`.

## Ways to deal an island

| | How | Good | Bad |
|---|---|---|---|
| **Fully random** | A new seed, as the generator can do now | Most variety | Luck decides a lot |
| **Per distance** (the owner's) | Each ring keeps its tiles, in new places | Always the same amount of forest close by. Fair and simple | Large forests or mountain ranges only by chance |
| **Slices** | Six slices like a cake, which change places | You recognize things: "the mill valley is in the north this time". Each slice can be made by hand | Fewer surprises, and the seams can look odd |
| **Turned** | The same island, turned or mirrored | Perfectly fair | You notice after two runs. It isn't new, only confusing |

### Measured

The simple bot played up to 32 islands of each kind. The first ring, the river and which side the best ruins are on stayed the same, except for the fully random ones, where the second ring stays too and the river moves. Today's island takes 66 minutes to 4 relics in a first run, and 37 in a fourth run with four upgrades.

| | First run, usual time | Slowest | Within 15% of today, in both runs | New places among the first 8 claims |
|---|---|---|---|---|
| Fully random | 69 min | 137 | 62% | 0 |
| **Per distance, from step 2** | 66 min | 128 | 78% | **3.0** |
| Per distance, from step 3 | 66 min | 129 | 78% | 0 |
| Slices | 67 min | 101 | 65% | 2.5 |
| Turned | 66 min | 68 | 100% | 3.7 |

- **The target is three new claims of the first eight,** and dealing per distance reaches it. But turning reaches it too, and there nothing is really new. So the number alone doesn't prove that it feels different.
- **About one island in five is slow,** up to twice the time. That would feel like bad luck, so those should be left out. The game can carry a list of island numbers that the bots have played and found fair. Trying a few hundred takes under a minute.
- **Long runs differ more.** After 4 hours in the fourth run, today's island gives 20 relics. Those dealt per distance mostly give 11 to 20, and 18 in the middle. Today's is one of the best, so prices need another look afterwards.
- **What this can't say:** one simple bot, two starts, and nobody played it. The bot also doesn't look ahead: it played just the same when it could see the whole island.

## What it does to the rest

| | With the same land | With new land every run |
|---|---|---|
| **Scouts** | Little to do after a few runs | **Show land you really don't know** |
| **Lookouts** (see one step farther) | Useless once you know the island | Worth it in every run |
| **Special finds** | Needed, or nothing is new | Nice extra, for later |
| **Upgrades for more places to build** | Weak, because you know the best spots (note 28) | **Stronger:** they help with whatever you get |
| **Distance as a price** | One best line outwards to learn by heart | The reason to go far is different each time |
| **Towers** | The same hill every time | You look for a good hill |
| **Ruins** | You know where they are | On the same rings, but in which direction? |
| **"Rebuild my last town" button** (idea from the bots' notes) | Works, and saves up to 59 clicks | **Doesn't work.** Dropped for good by the owner (2026-12-27), because the map is new in every run |
| **Knowing your island** | Yes, it becomes home | Lost, unless you can keep one |

The last two are the price. Reading a new island is fun when a run lasts hours, and may be tiring when it lasts 20 minutes. That is why the choice below matters.

## Other ideas

### Good together with new land
- **Choose one of two islands.** Before a run you see two, each with a short hint: "Much forest, metal is far" or "Rich mountains, little plains". You pick what fits your upgrades. This turns luck into a choice, costs one click, and belongs to the third big question in `DESIGN.md`: *which map next?* **The best addition here.**
- **"The same island again"** as the third choice. For whoever wants to do it better, or just wants to play without thinking. It also makes "rebuild my last town" possible there.
- **Island numbers.** Each island has a number that you can type in and share. Nearly free, because islands are made from a number anyway.
- **Land in groups.** After dealing, a few tiles trade places in their ring so that forests touch forests. Then there are places for a sawmill valley, and boosters matter more. Bots have 0.2 to 0.9 boosters next to each producer now, and the prices assume 2.
- **No repeats.** Special islands or finds come from a bag: each comes once before any comes again. Luck without long streaks.

### Good, but one at a time
- **A trait for each island:** "Fertile: farms +50%", "Old forest: the first three lumberjacks are free". Easy to understand, and it makes the choice of two clearer. It is a plain bonus, though, and the land should be interesting by itself first.
- **A wish for the run:** "Set sail with four churches: +3 relics". Gives direction to long runs. Always optional, or it becomes a list of chores.

### Good, but not with new land
- **An island with a memory.** Same land, but your last run leaves traces: where the castle's town stood, you find old foundations. Where many lumberjacks were, the forest has thinned out. It is personal and I like it a lot, but it needs land that stays. Maybe it is the special rule for another map.
- **Special finds that move** (from `scouts.md`). Fine with new land too, but both at once is more news than anyone needs.

### Rather not
- **Drawing tiles:** you get three and place one. A good game, but another one.
- **An island of the day.** Punishes you for not looking in.
- **Paying to deal again.** Then the best way to play is to do it until the island is perfect. That is a chore.

## Three combinations that make sense

| | A. The known island | B. A new island every run | C. The island with a memory |
|---|---|---|---|
| **Land** | Same | Dealt per distance | Same, with traces of you |
| **What is new** | Finds move | The land, and you choose one of two | What you did last time |
| **Scouts** | Hardly needed | Useful | Hardly needed |
| **Best kind of fun** | A plan that works out | Curiosity, and making the best of it | Growing, and feeling at home |
| **To optimize** | One perfect plan, learned over many runs | Reading an island well. **No plan fits all** | Preparing the next run in this one |
| **Weak point** | Becomes routine | No home, and no rebuild button | Hard to balance, and hard to undo |
| **Work** | Medium | Small at first | Large |

**I'd go for B.** It fits "not a puzzle" best: there is no single solution to look up, and many small decisions to get better at. Someone who doesn't care still gets a fair island. "The same island again" keeps the best of A.

It changes a firm decision, "same map every run at the start". Its reason to reopen it is that "runs repeat one opening", and that is what we measured. **The first run should stay on today's island,** because the tutorial and the first hour are tuned to it.

## How to try it

1. **Deal the land per distance from run 2 on,** only fair islands, with fog in each run and nothing else. *Question: do you look at the island before your first claim?* **Stop if** you play the same way as before, or miss your old island.
2. **Choose one of two, or the same again.** *Question: did you hesitate, and could you say why you picked it?*
3. **Distance as a price,** after a check with the bots over many islands.
4. **One scout and "Rumours",** once there is unknown land worth looking for. One or two more rings belong here.
5. **Finds, traits, towers and camps,** only for what is still missing.

This replaces the order in `scouts.md` if the owner likes B. That one starts with moving finds, which is right for A.

**What it means for our own work:** balance has to be measured on many islands instead of one. That is slower, but more honest: today a price can be right only because of where one hill is.

## For the owner

1. A, B or C?
2. Is it fine to lose "my island", if you can always choose the same one again?
