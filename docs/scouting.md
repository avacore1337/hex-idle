# How scouting could work

By Claude, 2026-12-25, from the owner's note 46 in `FEEDBACK.md`. A friendly and a hostile reviewer, both Claude too, went through it in two rounds. **Nothing here is decided or built.**

## The short version

1. **A wide island,** dealt anew each run, with ruins farther out. That makes scouts useful and relics worth a decision.
2. **Ruins have two parts.** Loose relics, which only scouts bring home. And a vault, which you buy as ruins are bought now, once your land reaches it.
3. **It can be balanced:** on paper, a run gives about as much as today up to 8 hours, and somewhat more after that for whoever gives orders.
4. **Giving orders pays,** about two thirds more loose relics after 4 hours. Nobody has to: alone, the scout explores and empties the near ruins.
5. **One weak spot is left:** whether growing in one direction is right depends on how long you stay, and hardly on the island.

## The same in all three proposals

- **When:** runs 1 to 3 stay exactly as they are. Around run 4, an upgrade at the shrine unlocks scouts and the wide island. Today's island can still be chosen.
- **The wide island:** 9 steps in every direction, 271 tiles instead of 127. The same tiles at each distance, in new places. Fog in every run.
- **About 20 checked islands,** each also turned and mirrored, so that you don't recognize them. As they are checked, there can be rules that the generator doesn't promise, such as "no two ruins next to each other" or "at least one ruin at 5 steps on your side of the river".
- **Seven ruins,** at 5, 5, 6, 7, 7, 8 and 9 steps, instead of four at 3 to 6.
- **Distance is a price:** each step beyond the castle's reach costs 2.5 times as much. From the start, a line to step 5 costs 2,500 wood and stone, more than castle level 2. Later, one step too far is a fair price for something good.
- **Rivers:** scouts cross them. Your land needs a bridge.

## The band: a river on one side, a mountain on the other

The owner's idea (note 47), added after the reviews. **Nothing below is tested with bots.** The island is round and 9 steps wide, but the river cuts it 3 tiles from the castle, and a mountain range 4 tiles away on the opposite side. Until you can cross them, you live in the band between.

| Land within | 2 steps | 3 | 4 | 5 | 9 |
|---|---|---|---|---|---|
| Open island | 18 | 36 | 60 | 90 | 270 |
| Band | 18 | 32 | 44 | 56 | 104 |

- **The start stays nearly the same,** and from step 4 on you have to go east or west.
- **It opens twice:** the bridge adds about 75 tiles, a way over the mountain about 60. Those are two large goals on the same island.
- **One island may be enough for all runs.** The first runs only need near ruins in the band. Then nobody has to choose between today's island and a wide one.
- **River and mountain stay in place each run,** and only the land between is dealt anew. That suits ticket 12, where a river with real banks may have to be fixed.
- **Scouts can cross the river before you can.** They show what the bridge would lead to, and could fetch loose relics from there.
- **The weak spot gets smaller, but isn't gone.** Growing "in all directions" ends at step 4 by itself. What is left is east or west, and that depends on what the scout finds there.

**Risks:**
- Two directions are few. If both sides look alike, it's no choice, so the deal must make them different: near ruins on one side, for example, and richer ones on the other.
- Mountains must look like a wall. Today "bare mountain" is land you can claim, so this needs a terrain of its own, and pictures.
- The bridge has to come later than now (8 relics at the shrine, castle level 3 to reach the river). The far bank has the best ruins today, so their relics must move into the band.

---

## Proposal A: Loose relics and a vault
*Scouts bring the small things. Your land gets you the large one.* **The one I'd build.**

| In each ruin | How you get it | How much |
|---|---|---|
| **Loose relics** | Only with scouts. They dig one out and carry it to your nearest tile | 1 at 5 and 6 steps, 2 farther out. 11 on the island |
| **The vault** | Own the land, then pay metal. The first costs 60,000, each next one 3 times as much | 2 relics at 5 and 6 steps, 3 or 4 farther out |

- **The scout walks** 3 minutes a step. Digging takes 5 minutes for the first relic and 10 for the second.
- **Left alone,** it explores the nearest dark tile and fetches from the ruins at 5 and 6 steps. It never waits for you.
- **With orders,** it goes where you say, also to far ruins. You can line up three orders, for example before the night.
- **The land matters twice:** it shortens the way home, and it leads to vaults.

**Ten minutes at the game.** The scout comes home with a relic from the north. On the way it saw ruins in the east, 7 steps out. Fetch the second relic in the north for a trip of 25 minutes, or go east, where there are two? The vault in the north is three claims away, so you send the scout east and grow north yourself. One order, two claims.

**A night away.** You line up the three farthest ruins. In the morning: "3 relics brought home. Two new ruins found." Without orders, it would have explored, and brought what was near.

**What stays open:** the best way to grow. See "Is it balanced?".

## Proposal B: Dig sites
*A ruin is a building site for your scouts, on your own land.*

- Nothing is bought with metal and nothing carried. Once the ruin's tile is yours, a scout digs there, about two hours for each relic.
- Every tile of yours around it makes it faster, up to twice as fast with all six. So a ruin becomes the middle of a second town.
- With one scout you choose: dig, or look for the next ruins?

**Good:** the strongest reason to build far out, and very simple. **Bad:** relics come late, after 1 to 2 hours for the land and then two more. And while the scout digs, nothing happens. Its best part could go into A: **your tiles around a ruin make the vault cheaper,** 8% each.

## Proposal C: The way in
*The smallest change: scouts make ruins cheaper.*

- Ruins are bought as now, but they are sealed and cost five times the metal. A scout that searches them for 20 minutes finds a way in, and the price is normal again.

**Good:** little to build, and easy to understand. **Bad:** scouts are only a key. An hour into run 4, metal is hardly what holds you back, so it is worth little.

---

## Where ruins fit

| | Now | With A |
|---|---|---|
| **First runs** | Two near ones, 3 relics | The same |
| **Taking them** | Always right, because they are close | The loose ones are a question of what comes first. The vaults cost land and metal that you also need elsewhere |
| **After taking them** | Plains | The same, once both parts are gone |
| **Dig out or buy?** | Buy | Both, side by side. Neither makes the other worth less |

I first had one store for both, where buying takes what scouts have left. The hostile reviewer showed why that fails: everything a scout digs is then one less to buy, so whoever can pay gains nothing from scouts.

## Is it balanced?

**How I checked:** the simple bot in the real game says what castle and churches give in run 4 without any ruins. Scouts, land and vaults are calculated on 56 dealt islands with the same wood and stone as the bot, and with 40% of the metal it makes in a first run for vaults. That is good enough for a direction, and not for final prices. Rivers are left out.

**Until you can set sail.** Run 4 needs 6 relics, later runs up to 9:

| Minutes to | 6 relics | 9 relics |
|---|---|---|
| **Today** | 99 | 166 |
| Wide island, without scouts and vaults | 197 | 214 |
| Scout left alone, land in all directions | 130 | 201 |
| Scout with orders, land in all directions | 115 | 169 |
| Scout with orders, one vault later on | 115 | 146 |
| Scout with orders, land in one direction from the start | 116 | 126 |

**Over the whole run,** all relics together:

| After | 4 h | 8 h | 12 h |
|---|---|---|---|
| **Today** | 20 | 26 | 37 |
| Scout left alone, land in all directions | 15 | 19 | 33 |
| Scout with orders, land in all directions | 17 | 24 | 41 |
| Scout with orders, one vault later on | 19 | 27 | 43 |
| Scout with orders, land in one direction | 16 | 30 | 49 |

- **Orders pay:** 4.6 loose relics after 4 hours against 2.8, and 8.4 against 3 after 8. That is the reward for active play, and churches still do their part at night.
- **It can't run away:** there are never more than 11 loose relics in a run, however often you look in.
- **It also slows the quick restart,** which pays best today.

**Five numbers to adjust, each for one thing:**

| Number | What it changes |
|---|---|
| Loose relics on the island | The most that scouts can bring |
| Minutes a step | How soon they bring it |
| Which ruins the scout empties by itself | How much orders are worth |
| Relics in a vault, and its metal | How much it pays to grow in one direction |
| Price of distance | How early you can go far |

### The weak spot

| Best way to grow after | 2 h | 4 h | 8 h |
|---|---|---|---|
| In one direction from the start | 96% of islands | 2% | 100% |
| In all directions, then one path to a vault | 2% | 96% | 0% |
| Only in all directions | 2% | 2% | 0% |

- **There is no plan that is always best,** but the right one depends on when you want to set sail, not on what the island looks like. *Which* direction is still up to the island.
- **What could help:** ruins with different things in them, see below. Or better land in some places, which the owner wants to keep for later. That may be where it belongs.
- **This is the first thing to test with real bots,** before anything is drawn.

## A second step: ruins with different things

Once the scout has found them, ruins show what else is there besides relics: **metal, food, or an old map** that shows the next two ruins.

An example from the friendly reviewer: you have 5 relics and need 6. In the west is a relic, 30 minutes for the trip, and then you can sail. In the north is metal that pays for the vault next to your land. In the east is a map, best if you stay all evening. **The scout can't know what you plan. You do.** That makes orders a choice instead of a better routine.

Every one of them is useful by itself, so it isn't a puzzle.

## Upgrades

None of them raises the 11 loose relics, so they can't break the balance.

| Upgrade | Does | Why it's fun |
|---|---|---|
| **Second scout** | One fetches, one explores | The big one. You feel it at once |
| **Rumours** | Two ruins show as "?" from the start | A plan in the first minute, another one each run |
| **Trail** | Land along the scout's last way home costs no distance | Your order also decides where you can grow |
| **Large packs** | Carries both loose relics from a far ruin in one trip | Makes far ruins the better choice |
| **Good boots** | 2½ minutes a step instead of 3 | Plain, but nice |
| **Lookouts** (exists) | See one step farther, scouts too | Finally useful in every run |

## What the reviewers said

| | Friendly | Hostile |
|---|---|---|
| **Which one** | A | A, with orders needed for far ruins |
| **Best part** | Loose relics tied to your land | The two separate parts, and the limit of 11 |
| **Biggest worry** | Active play was only a promise | "The scout is now a second church": good without you |
| **Different things in ruins** | Yes, it is what makes orders interesting | Yes, but as a second step |
| **Too much at once?** | Not in steps | Yes, so the island first and the scout after it |

**What changed because of them:**
- Ruins got two separate parts.
- The scout is good by itself, but not as good as with you. In my second version, orders gained nothing at all.
- Land in one direction is paid for in the calculation. Before, it was free.
- **Dropped:** following clues to a treasure, because that is a puzzle. Relics just for discovering things, because everybody gets the same. Trails as the core, because the scout itself would earn nothing.

**Where I don't follow the hostile one:** it wants the wide island to be fun without scouts first. The bots should test it that way, but you shouldn't play it like that. Without scouts it is only slower.

## How to build it

1. **For the bots only:** the wide island, distance as a price, far ruins with vaults. Is there more than one good way to grow? If not, the prices change first.
2. **To play:** one scout with loose relics and orders.
3. **Then:** different things in ruins, and the upgrades.

**Stop if,** after three runs, you always sent the scout to the nearest ruins, or always grew the same way.

## For the owner

1. Is A the right direction?
2. Should the scout do less by itself, as it is here, so that orders are worth something? Or should being away be just as good?
