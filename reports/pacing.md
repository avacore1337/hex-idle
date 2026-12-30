# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Two of them sleep from 23 to 7 and begin at 19. Both leave once nothing made a noticeable difference for a few minutes. The semi-idle one is back after an hour. The one who looks in also leaves after an hour of playing, and stays away for two hours or more, and longer each time as income grows less. The numbers are in `Habits` in `bots.rs`.

| Player | Wins after | × always there | Runs | Present | Sessions a day | Longest break |
|---|---|---|---|---|---|---|
| always there | 23h 22m | 1.0 | 23 | 100% | - | - |
| semi-idle | 49h 11m | 2.1 | 20 | 35% | 8.8 | 8h 52m |
| looks in | 84h 42m | 3.6 | 17 | 16% | 6.2 | 10h 13m |

Each run is its length and its relics.

- **always there:** 1h 41m: 4, 57 min: 4, 1h 16m: 5, 53 min: 6, 53 min: 7, 59 min: 8, 1h 15m: 10, 1h 13m: 9, 1h 09m: 15, 2h 02m: 26, 1h 15m: 16, 1h 15m: 15, 1h 13m: 16, 51 min: 14, 53 min: 13, 51 min: 13, 43 min: 14, 39 min: 12, 42 min: 13, 42 min: 12, 40 min: 11, 38 min: 11, 42 min: 13
- **semi-idle:** 1h 41m: 4, 57 min: 4, 1h 16m: 5, 10h 45m: 10, 2h 11m: 13, 54 min: 8, 1h 15m: 10, 2h 50m: 13, 1h 05m: 15, 2h 45m: 19, 10h 39m: 21, 2h 28m: 13, 47 min: 13, 57 min: 16, 1h 50m: 20, 1h 27m: 15, 35 min: 12, 1h 25m: 16, 1h 42m: 20, 1h 42m: 20
- **looks in:** 3h 02m: 4, 57 min: 4, 32h 03m: 30, 51 min: 7, 4h 20m: 8, 3h 05m: 19, 4h 55m: 20, 10h 50m: 21, 2h 58m: 24, 49 min: 11, 4h 48m: 25, 2h 49m: 25, 38 min: 14, 2h 22m: 15, 39 min: 12, 9h 01m: 21, 35 min: 12

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 35m | 3 | 12 | 36 | 86 | 45 | 5 | 94 |
| good player | 1h 39m | 3 | 12 | 38 | 88 | 45 | 5 | 95 |
| storage-heavy | 2h 43m | 1 | 5 | 24 | 82 | 42 | 5 | 52 |
| casual | 3h 01m | 3 | 4 | 4 | 31 | 31 | 5 | 95 |
| careless 1 | 6h 48m | 0 | 1 | 4 | 22 | 52 | 5 | 7 |
| careless 2 | 15h 26m | 0 | 3 | 3 | 9 | 38 | 4 | 17 |
| careless 3 | 6h 36m | 0 | 1 | 4 | 30 | 52 | 5 | 9 |
| careless 4 | 11h 25m | 0 | 0 | 4 | 22 | 48 | 5 | 10 |
| careless 5 | 8h 26m | 0 | 1 | 4 | 24 | 47 | 5 | 14 |
| wins, always there | 1h 39m | 3 | - | - | 13 | 36 | 3 | 4401 |
| wins, semi-idle | 1h 39m | 3 | - | - | 20 | 34 | 4 | 3011 |
| wins, looks in | 3h 01m | 3 | - | - | 12 | 32 | 3 | 2374 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one looks in now and then, as above. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 29.9 | 29.9 | 8.4 | 18.2 |
| 2h | 1 | 3 | 0 | 101.9 | 101.9 | 29.4 | 55.6 |
| 4h | 2 | 7 | 3 | 320.3 | 320.3 | 72.6 | 128.1 |
| 8h | 3 | 7 | 16 | 888.0 | 888.0 | 152.2 | 288.0 |
| 12h | 3 | 7 | 28 | 1.5K | 1.5K | 153.8 | 559.7 |
| 24h | 3 | 14 | 53 | 3.1K | 3.0K | 546.7 | 539.3 |
| 48h | 3 | 14 | 71 | 8.1K | 7.7K | 1.2K | 1.1K |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 35m | 86 | 0 of 45 tiles |
| storage ×0.5 | 1h 36m | 88 | 6 of 46 tiles |
| good player | 1h 39m | 88 | 5 of 45 tiles |
| storage ×2 | 1h 43m | 88 | 5 of 45 tiles |
| storage ×4 | 1h 53m | 83 | 6 of 45 tiles |
| storage-heavy | 2h 43m | 82 | 6 of 42 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 39 min | 73 | 1867 | 4 | 74 |
| 1h | 1h 03m | 45 | 1589 | 4 | 82 |
| 2h | 2h | 24 | 1540 | 4 | 128 |
| 3h | 3h | 15 | 1264 | 9 | 162 |
| 4h | 4h | 11 | 923 | 12 | 175 |
| 6h | 6h | 8 | 881 | 21 | 188 |
| 8h | 8h | 6 | 618 | 26 | 196 |
| 12h | 12h | 4 | 446 | 38 | 196 |
| 24h | 24h | 2 | 221 | 70 | 151 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -4% time, storage-heavy takes +65% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 8h 26m, against 1h 35m for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 39m for the good player | yes |
| A player who looks in now and then wins after 4 to 7 days | 84h 42m | **no** |
| That takes 12 to 14 runs | 17 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 4h 56m, with 20 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 25% when early, 12% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 39 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 116 s | yes |
| The first hour is active: never 5 minutes without a purchase | 127 s | yes |
| A player who looks in now and then always has something to buy | purchases per visit: 54, 15, 1, 18, 77, 17, 11 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 9 of 45 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 3 are new | yes |
| No amount can exceed 1e12 units | the most in store was 1.2B | yes |
