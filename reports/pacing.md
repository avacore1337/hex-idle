# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Two of them sleep from 23 to 7 and begin at 19. Both leave once nothing made a noticeable difference for a few minutes. The semi-idle one is back after an hour. The one who looks in also leaves after an hour of playing, and stays away for two hours or more, and longer each time as income grows less. The numbers are in `Habits` in `bots.rs`.

| Player | Wins after | × always there | Runs | Present | Sessions a day | Longest break |
|---|---|---|---|---|---|---|
| always there | 23h 49m | 1.0 | 24 | 100% | - | - |
| semi-idle | 44h 21m | 1.9 | 21 | 41% | 7.0 | 8h |
| looks in | 84h 01m | 3.5 | 15 | 16% | 6.3 | 9h 45m |

Each run is its length and its relics.

- **always there:** 1h 44m: 4, 52 min: 4, 1h 26m: 5, 51 min: 6, 1h 10m: 7, 1h 06m: 8, 1h 19m: 9, 1h 16m: 9, 1h 27m: 14, 57 min: 10, 1h 02m: 11, 51 min: 9, 1h 17m: 19, 1h 33m: 20, 48 min: 14, 49 min: 13, 40 min: 10, 39 min: 13, 39 min: 13, 42 min: 13, 40 min: 13, 44 min: 13, 38 min: 10, 39 min: 13
- **semi-idle:** 1h 44m: 4, 52 min: 4, 9h 25m: 6, 51 min: 6, 1h: 7, 1h 32m: 13, 2h 49m: 10, 1h 53m: 14, 1h 43m: 14, 2h 05m: 21, 1h 45m: 13, 1h 46m: 13, 9h 42m: 26, 1h 51m: 23, 39 min: 13, 43 min: 14, 32 min: 10, 45 min: 16, 40 min: 14, 1h 23m: 15, 41 min: 14
- **looks in:** 3h 01m: 4, 52 min: 4, 32h 09m: 33, 52 min: 7, 4h 25m: 10, 3h 09m: 21, 2h 50m: 13, 2h 42m: 17, 10h 07m: 22, 2h 54m: 24, 47 min: 13, 4h 21m: 23, 2h 42m: 21, 2h 46m: 24, 10h 24m: 26

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 38m | 3 | 12 | 36 | 74 | 37 | 5 | 89 |
| good player | 1h 42m | 3 | 12 | 37 | 83 | 44 | 5 | 88 |
| storage-heavy | 2h 46m | 1 | 5 | 24 | 82 | 40 | 5 | 53 |
| casual | 3h 01m | 3 | 4 | 4 | 31 | 32 | 5 | 88 |
| careless 1 | 22h 16m | 0 | 1 | 3 | 7 | 36 | 4 | 7 |
| careless 2 | 17h 22m | 0 | 3 | 3 | 13 | 36 | 4 | 16 |
| careless 3 | 6h 06m | 0 | 1 | 5 | 34 | 52 | 5 | 9 |
| careless 4 | 12h 11m | 0 | 0 | 2 | 26 | 46 | 5 | 10 |
| careless 5 | 7h 12m | 0 | 1 | 4 | 26 | 47 | 5 | 15 |
| wins, always there | 1h 42m | 3 | - | - | 13 | 33 | 3 | 4423 |
| wins, semi-idle | 1h 42m | 3 | - | - | 14 | 38 | 4 | 3491 |
| wins, looks in | 3h 01m | 3 | - | - | 26 | 35 | 4 | 2226 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one looks in now and then, as above. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 29.9 | 27.1 | 8.4 | 15.6 |
| 2h | 1 | 3 | 0 | 101.9 | 86.6 | 25.8 | 39.2 |
| 4h | 2 | 7 | 3 | 284.0 | 269.5 | 71.0 | 125.4 |
| 8h | 3 | 7 | 14 | 805.5 | 743.7 | 144.9 | 235.5 |
| 12h | 3 | 7 | 27 | 1.4K | 1.3K | 144.7 | 459.7 |
| 24h | 3 | 7 | 53 | 3.0K | 3.0K | 521.1 | 476.4 |
| 48h | 3 | 14 | 66 | 5.4K | 2.7K | 321.8 | 1.5K |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 38m | 74 | 0 of 37 tiles |
| storage ×0.5 | 1h 40m | 83 | 5 of 46 tiles |
| good player | 1h 42m | 83 | 5 of 44 tiles |
| storage ×2 | 1h 49m | 88 | 6 of 44 tiles |
| storage ×4 | 1h 58m | 83 | 5 of 42 tiles |
| storage-heavy | 2h 46m | 82 | 6 of 40 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 39 min | 72 | 2154 | 4 | 72 |
| 1h | 1h 04m | 44 | 1966 | 4 | 125 |
| 2h | 2h | 23 | 1680 | 4 | 140 |
| 3h | 3h | 15 | 1241 | 8 | 171 |
| 4h | 4h | 11 | 1107 | 12 | 197 |
| 6h | 6h | 8 | 947 | 21 | 223 |
| 8h | 8h | 6 | 655 | 23 | 196 |
| 12h | 12h | 4 | 453 | 37 | 196 |
| 24h | 24h | 2 | 226 | 63 | 163 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -4% time, storage-heavy takes +63% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 12h 11m, against 1h 38m for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 42m for the good player | yes |
| A player who looks in now and then wins after 4 to 7 days | 84h 01m | **no** |
| That takes 12 to 14 runs | 15 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 5h 26m, with 21 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 22% when early, 13% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 39 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 89 s | yes |
| The first hour is active: never 5 minutes without a purchase | 149 s | yes |
| A player who looks in now and then always has something to buy | purchases per visit: 47, 30, 3, 4, 37, 55, 6, 11 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 8 of 44 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 5 are new | yes |
| No amount can exceed 1e12 units | the most in store was 1.5B | yes |
