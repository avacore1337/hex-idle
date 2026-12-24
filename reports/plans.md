# How well can the game be played?

The bots so far followed simple rules. The new one searches: it takes a whole run as a list of purchases, makes hundreds of thousands of small changes to it, and keeps what gives more relics per hour. Measured in the night to 2026-12-24, with the rules on branch `balance`. Prices, warehouses and some upgrades have changed since. A quick check after ticket 14 (2026-12-25) found nearly the same for the first two runs, such as 4 relics after 34 minutes in run 1 and 33 after 8 hours.

**Read this first:** the plans know the whole map, including land that a player hasn't seen, and never make a mistake. They show what is possible, not what a player will do. They are also only the best that was found: longer searches still find more, up to 10–20% in some cases.

## What I think it means

1. **Early runs are quicker than the target for an expert.** A perfect first run takes 30 minutes, or 34 if you only buy once a minute. You wanted 60–120 minutes for a first reset. A new player needs much longer than a perfect one, so your own times decide whether this is a problem.
2. **The shortest possible run is always the best one if you never leave.** From run 2 it is always castle level 4, three ruins and 9 relics. Upgrades only make the same run shorter: 42 minutes at first, and about 14 in run 9 with 59 levels of upgrades.
3. **Long runs still pay for anyone who isn't there all the time.** Eight hours give five to ten times as many relics as a short run. If you look in every 30 minutes, 4 to 6 hours is best by run 9. So nobody has to be forced.
4. **There is a dead spot right after the first ship.** In run 1, staying from 34 minutes to an hour gives nothing or 1 more relic. In run 2, a second hour gives only 4, after 9 in the first.
5. **Boosters hardly matter in short runs.** Good plans for run 2 get only 20–40% from them, and plans with few boosters do nearly as well. They matter in long, late runs: +196% in an 8-hour run 9.
6. **Several upgrades do nothing for a short run**, some of them expensive. See the table below.

If you want to change something, I'd start with 4: something worth 2–3 relics between castle level 4 and the first strong church. That makes staying a bit longer attractive, without forcing anyone.

## The versions

Relics per hour at the best moment to set sail, for a player who is always there:

| Start | Simple bot | Tuned bot | Looks ahead | Searches (1 minute) |
|---|---|---|---|---|
| Run 1 | 2.9 | 5.5 | 4.3 | **8.2** (4 relics in 29 min) |
| Run 2 | 3.4 | 8.3 | 4.6 | **11.8** (9 in 46 min) |
| Run 3 | 4.0 | 10.8 | – | **14.6** (9 in 37 min) |
| Run 5 | 6.1 | 12.5 | – | **20.1** (9 in 27 min) |
| Run 9 | 11.4 | 10.9 | – | **36.6** (9 in 15 min) |

- **Tuned:** the simple bot, with its six numbers and its taste for storage chosen by trying thousands of others on the first four of these starts. On 60 other starts it is about 1.8 times as fast as the simple one in the middle, but worse on 3, and on one of those it never sets sail. So it only gives the search something to begin with. The pacing report still uses the simple bots.
- **Looks ahead:** tries each good purchase and plays on for an hour before it chooses. Slow, and worse than the tuned one, so I removed it. It was only tried on two starts.
- **Searches:** the best by far. Five minutes instead of one gave 12.7 for run 2. The best plans for these five starts were played again through the real game, purchase by purchase, and all were allowed.

## How long should a run be?

At least this long, buying at most once a minute:

| At least | Run 1 | Run 2 | Run 9 |
|---|---|---|---|
| No limit | 4 in 34 min (7.1/h) | 9 in 54 min (10.0/h) | 9 in 18 min (30/h) |
| 1 h | 4 (4.0/h) | 9 (9.0/h) | 23 in 1.15 h (20/h) |
| 2 h | 10 (5.0/h) | 13 (6.5/h) | 32 (16/h) |
| 4 h | 19 (4.8/h) | 26 (6.5/h) | 58 (14.5/h) |
| 8 h | 28 (3.5/h) | 41 (5.1/h) | 86 (10.8/h) |
| 16 h | 44 (2.8/h) | 61 (3.8/h) | 115 (7.2/h) |

Run 9 when looking in only every 30 minutes: 9–10/h for 4½ to 6½ hours, 7.9/h for 9, and 6.6/h for 16.

The search had 35 seconds for each number. Long runs are harder to search, so those are too low: another try found 5 relics in an hour for run 1, and 38 in two hours for run 9.

## Several runs in a row

The search also chose what to buy at the shrine, among up to 60 random ways to spend everything each time:

| Run | Always there | Buys once a minute | Looks in every 30 min from run 4 |
|---|---|---|---|
| 1 | 4 in 30 min | 4 in 34 min | 4 in 34 min |
| 2 | 9 in 42 min | 9 in 47 min | 9 in 45 min |
| 3 | 9 in 34 min | 9 in 39 min | 9 in 37 min |
| 4 | 9 in 29 min | 9 in 35 min | 9 in 1½ h |
| 5 | 9 in 26 min | 9 in 31 min | 10 in 1½ h |
| 6 | 9 in 23 min | 9 in 28 min | 10 in 1½ h |
| 7 | 9 in 20 min | 9 in 25 min | 10 in 1½ h |
| 8 | | | 58 in 7½ h |
| 9 | | | 63 in 6 h |

All three first bought Blessing, Land rights, the smelter and Supplies.

## What is an upgrade worth?

How much more one extra level gives per hour in a short run. Copies without any extra level differed by at most 0.1%, but I measured everything twice, and most numbers moved by 1–2 points between the two. Town hall moved most: +7.7% and then +1.8% in run 5. These are the second ones:

| Upgrade | Price at each start | Run 2 | Run 3 | Run 5 | Run 9 |
|---|---|---|---|---|---|
| Supplies | 1, 2, 3 | +7.8% | +2.7% | +2.1% | has all |
| Full holds | 6 | – | – | – | +7.7% |
| Town hall | 5 | – | +8.0% | +1.8% | has it |
| Better chisels (stone) | 1, 2, 5, 8 | +3.9% | +3.5% | +4.0% | +2.0% |
| Sharper axes (timber) | 1, 2, 5, 8 | +3.5% | +2.1% | +2.0% | +1.7% |
| Stronger picks (metal) | 1, 2, 3, 8 | +3.0% | +2.5% | +2.3% | +1.7% |
| Iron wedges (stone) | 6 | – | +4.3% | +5.7% | +3.4% |
| Miners' lanterns (metal) | 6 | – | +4.6% | +4.1% | +2.6% |
| Bellows | 2, 2, 2, 8 | +4.7% | +2.2% | +3.0% | +3.0% |
| Block and tackle | 2, 2, 4, 8 | +1.2% | +1.5% | +4.2% | +2.5% |
| Land rights | 1, 1, 12 | – | +2.2% | +2.9% | +1.5% |
| Old foundations | 5 | – | +2.7% | +2.2% | has it |
| Master builders | 10 | – | – | – | +4.3% |

A dash means that it couldn't be bought yet.

**Nothing, in short runs:**
- Storage: Taller shelves.
- The windmill, Wider sails and the tavern.
- Buildings on other land: Field sawmills (20), Ridge mills (16), Tree planting (18), Mountain quarries, Hidden shafts, Mountain paths.
- Bridge (8), Lookouts, the market (30).
- Everything for churches: Volunteers, Choirs, Pilgrims.

**In runs of at least 4 hours**, these help most:
- Town hall: +13% in run 5.
- Pilgrims: +10% in run 5 and +7% in run 9.
- Volunteers: +4% in run 2 and +8% in run 5. In run 9 it was +9% the first time and nothing the second.

Smaller differences don't show there, because most of these runs only differ by whole relics.

**Be careful with the zeros for land.** Each search began from a plan made without the upgrade, and only changed it bit by bit. It can miss a completely different layout. And a plan that already knows the best spots has little use for more choice, while a player likes it. I wouldn't lower those prices because of this alone.

## Run it again

From the root of the project, with `cargo run --release -p hex-sim --example`:

- `plans -- 60 0.01`: the best plans for five starts.
- `study -- length 1 35 1` and `study -- value 1 20 0`: the two tables above, for one start.
- `career -- minute 7 1 1`: several runs in a row.
- `tune -- tune 480` and `tune -- compare 60`: the tuned bot.

The results differ a little each time, because the search stops after a set time.
