# Reasons to go outwards

Written by Claude on 2026-12-25, after the owner's answers to [`scouts.md`](scouts.md) and [`variation.md`](variation.md). **Ideas, not decisions, unless marked.** Numbers for new things are guesses.

## What the owner said

- **New things each run:** maybe, it depends.
- **Distance** may be a cost.
- **Camps** aren't settled. Explore whether some way of claiming could be fun.
- **Timers:** no building timers for the castle's town. But resources are a kind of timer too, so a scout's time is another way of getting things. Never strictly needed, but rewarded, such as searching ruins for a few relics.
- **Encourage players to do what is good for them.**
- **Reward active play.** Churches reward almost only being away.
- **More choice in where to build.** Now you build nearly only in the centre. Building far out should be a choice when there is nice land.
- **Exploring by itself:** the scout takes the shortest path to the next dark tile. That is worked out once, and the rest is a timer.

## The short version

1. **A scout's time is a second purse.** It has one job at a time: explore, search ruins, or stake out land. Short jobs suit a player who is there, and long ones a player who leaves.
2. **You build in the centre because far land is no better.** It costs the same and has the same mix. So put better land farther out, in some directions.
3. **Of the ways to claim,** two look fun: staking out land with time instead of wood and stone, and closing a loop to get what is inside.
4. **Try better land first.** It answers the oldest complaint, needs no scout, and the bots can measure it.

## A scout with three jobs

| Job | Takes | Gives | Good when |
|---|---|---|---|
| **Explore** | 3 minutes a step, goes on by itself | Shows land, ruins and good spots | always. It does this without orders |
| **Search ruins** | 15 to 20 minutes | Supplies, or now and then a relic | you're there and can give the next order |
| **Stake out land** | An hour, then two, then four | One tile next to your land, without paying | you're about to leave |

**Why this could be fun:** each job is fine, but the scout can only do one. "One more ruin, or stake out that forest?" is a real question, and the answer depends on what *you* do in the next hour. The game never has to ask whether you play actively. You show it by the job you pick.

I said before that a scout claiming land for free is a chore, because it is always right. That changes when it costs the scout's time, which could have brought relics.

**So that it stays a bonus:**
- When a job is done, the scout goes back to exploring. It is never idle, and nothing is lost if you're late.
- About three orders an hour at most, and none are needed.
- Each site can be searched only once in a run. There are maybe 6, for about 3 or 4 relics in all. So there is an end to it, and no reason to sit there all day.
- The first ship and the least number of relics for setting sail must be easy to reach without it.

**One trap: active play is already rewarded, but for the wrong thing.** Somebody who never leaves gets the most from starting over every hour: 514 relics in two days, against 266 with runs of 6 hours. Relics from searching close to the castle would make that even stronger. So **the sites belong 4 steps out or more.** Then they pay in hours one to three, which is where runs have a dead spot today (notes 27 and 30), and staying becomes as good as starting over.

### Exploring by itself

The owner's rule is all it needs. I tried it on empty islands, without a river, starting with 3 steps visible:

| | Today's size | 8 steps in every direction |
|---|---|---|
| Steps until everything is seen | 36 | 67 |
| At 3 minutes a step | 1h 48m | 3h 20m |
| Finds a certain spot 5 steps out after | 16 steps on average | 23 |
| Sent straight there | 3 steps | 3 steps |

- **It looks natural:** it works its way around and outwards, because the nearest dark tile is usually beside the last one.
- **Sending it yourself still pays,** but only if you have a reason to pick a direction, such as a "?" or a mountain range.
- **Small print:** if you claim land and see its goal that way, it picks the next one. It skips what it can't reach, such as the far bank. Two scouts never have the same goal. The same choice between equal tiles always comes out the same, for the replays.
- It only has something to do if the fog comes back, so if the land or what's on it is new.

## Why everything is in the centre

The simple bot in its fourth run, after 4 hours: 24 of 35 claims are within 3 steps. In the first run, 21 of 32. It fills the inside first and goes out when the inside is full. That is right today: **a forest 5 steps away is the same as one next to the castle, and getting there costs more.**

### Better land farther out

| Steps | Land |
|---|---|
| 1 to 3 | Normal |
| 4 | Here and there a good tile: +50% for what is built on it |
| 5 and more | A few patches of 3 or 4 very good tiles: +100% |

- **Not simply added.** Next to strong boosters, +100% would hardly count any more. [`proposals.md`](proposals.md) has a better way: boosters count double there.
- **Is +100% enough?** One more building of the same kind costs 2.3 times as much. A tile that makes twice as much is like a whole extra building without that. Getting there takes about 3 more claims, and those double the price of all later land. So it is worth it for some, and not always. That is what we want.
- **A patch and not a single tile:** with a plain in the middle for a sawmill, it becomes a second centre. You see it on the map, and it looks like a plan.
- **Only in some directions.** If all far land is better, going out is always right, and the choice is gone again.
- **You see it from afar:** a denser forest, a mountain that glitters without moving. The box says +100%.
- It goes with distance as a price: a good reason to pay it.
- **Upgrades that fit:** patches are one tile larger, or good land also makes boosters stronger.

## Ways to claim

All judged by the four questions in `scouts.md`: is it always the same answer, do you know why, does forgetting annoy you, does it matter later?

| | How it works | Fun? |
|---|---|---|
| **Stake out** | The scout claims a tile with time. Each one in a run takes longer | **Yes.** One choice before you leave, and a small present when you return |
| **Close a loop** | If your land goes all around up to 3 tiles, you get those without paying | **Yes, carefully.** See below |
| **Busy towns** | Land next to a building of level 5 or more costs 30% less | Good and calm. No clicks, and strong buildings at the edge pull you outwards |
| **A new area** | Claims in a new part of the island start cheap again | Works, but it is hard to explain why this tile costs less than that one |
| **A whole valley at once** | Land is sold in groups of 3 to 5 tiles | Fewer clicks, but also fewer choices |
| **Settle away from your land** | The camp from before | Open. The strongest way to a second centre, and the hardest to keep fair |

**Closing a loop** is the most playful one. One tile inside takes 6 around it, two take 8, and three take 9.
- **Good:** you see it on the map, it makes your town's shape matter, and the last tile of a loop feels great. Lots to optimize for whoever likes it, and a pleasant surprise for whoever doesn't.
- **Why at most 3 tiles:** otherwise you'd claim one large ring around the castle and get everything inside for free. That would be the only right way to play.
- **Risk:** it comes close to a puzzle. It has to stay a bonus of a few tiles in a run.
- River and coast shouldn't count as a wall, or every bay is free land.

**Together:** a rich patch 5 steps out. Do you pay for the distance, stake it out over night, build towards it with busy towns, or close a loop on the way? All four work, and which one is best depends on how you play. One or two of them are enough, though.

## Encouraging what is good for the player

**A reward belongs on something that is worth doing anyway.** Then a player who follows rewards also learns to play well.

| Good for you | How the game can help |
|---|---|
| Look around before you spend | The scout starts by itself, and good land can be seen from afar |
| Try another way than last time | Good land in another place |
| Stop at a good moment | Before you leave: "Your scout could stake out land meanwhile" |
| Set sail in time | Show relics per hour, and when it starts to fall (idea 4 in note 39) |
| Not to feel bound to the game | Nothing expires, no streaks, nothing to catch |

If the game recommends something, it must really be good. The four recommended upgrades at the shrine are the example to follow.

## New each run? "It depends"

All of this works both ways. If the land stays, good patches and sites can move. If the land is dealt anew, they are dealt with it, at the same distances. A middle way: **the island stays the same for the first runs, and changes once you know it.** Then new land is something that you unlock, and not something that takes your island away.

## How to try it

1. **Better land farther out.** The bots check that going there is sometimes right and sometimes not. Then the owner plays it. *Question: did you build a second centre because you wanted to?*
2. **A scout that explores and searches.** *Question: do you give it orders when you're there, and don't mind when you aren't?*
3. **Stake out,** as its third job.
4. **Distance as a price,** and one of "close a loop" and "busy towns".

## What I'm unsure about

- **Whether three orders an hour are fun or a duty.** Only playing shows it. If it feels like a duty, longer jobs with larger rewards are the way out.
- **How many relics searching should give.** 3 or 4 in a run is about half of what a first run has after 4 hours. That may be too much.
- **Whether good land is just always right.** Then we'd have moved the centre instead of adding a choice. The bots can show that quite well.
