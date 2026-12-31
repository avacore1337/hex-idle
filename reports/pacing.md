# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Two of them sleep from 23 to 7 and begin at 19. Both leave once nothing made a noticeable difference for a few minutes. The semi-idle one is back after an hour. The one who looks in also leaves after an hour of playing, and stays away for two hours or more, and longer each time as income grows less. The numbers are in `Habits` in `bots.rs`.

| Player | Wins after | × always there | Runs | Present | Sessions a day | Longest break |
|---|---|---|---|---|---|---|
| always there | 22h 41m | 1.0 | 22 | 100% | - | - |
| semi-idle | 60h 08m | 2.7 | 16 | 27% | 9.2 | 9h 05m |
| looks in | 72h 38m | 3.2 | 15 | 18% | 6.6 | 9h 18m |

Each run is its length and its relics.

- **always there:** 1h 45m: 4, 57 min: 4, 1h 15m: 5, 51 min: 6, 55 min: 7, 1h 15m: 9, 1h 14m: 9, 1h 13m: 9, 1h 23m: 18, 2h 06m: 31, 1h 21m: 19, 1h 24m: 20, 48 min: 13, 51 min: 14, 46 min: 15, 40 min: 13, 39 min: 13, 38 min: 13, 38 min: 13, 39 min: 13, 40 min: 10, 43 min: 14
- **semi-idle:** 1h 45m: 4, 57 min: 4, 1h 15m: 5, 32h 04m: 48, 1h 42m: 14, 1h 47m: 16, 1h 40m: 14, 1h 57m: 21, 2h 01m: 23, 54 min: 15, 1h 51m: 23, 1h 44m: 20, 38 min: 13, 46 min: 13, 39 min: 13, 8h 28m: 22
- **looks in:** 3h 02m: 4, 57 min: 4, 32h 03m: 30, 2h 59m: 16, 5h 08m: 29, 2h 57m: 22, 2h 40m: 16, 10h 15m: 29, 48 min: 14, 2h 41m: 16, 2h 31m: 21, 2h 44m: 22, 38 min: 13, 2h 36m: 21, 39 min: 13

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 39m | 3 | 12 | 36 | 74 | 37 | 5 | 91 |
| good player | 1h 43m | 3 | 10 | 43 | 88 | 44 | 5 | 90 |
| storage-heavy | 2h 45m | 1 | 5 | 25 | 82 | 41 | 5 | 54 |
| casual | 3h 01m | 3 | 4 | 4 | 32 | 30 | 5 | 90 |
| careless 1 | 8h 48m | 0 | 1 | 4 | 18 | 43 | 5 | 7 |
| careless 2 | 15h 39m | 0 | 3 | 3 | 7 | 38 | 4 | 16 |
| careless 3 | 6h 46m | 0 | 1 | 7 | 27 | 52 | 5 | 9 |
| careless 4 | 11h 28m | 0 | 0 | 4 | 22 | 51 | 5 | 10 |
| careless 5 | 7h 09m | 0 | 1 | 4 | 19 | 49 | 5 | 14 |
| wins, always there | 1h 43m | 3 | - | - | 14 | 35 | 3 | 4350 |
| wins, semi-idle | 1h 43m | 3 | - | - | 22 | 33 | 4 | 2649 |
| wins, looks in | 3h 01m | 3 | - | - | 13 | 37 | 3 | 2397 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one looks in now and then, as above. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 27.1 | 29.9 | 8.4 | 15.6 |
| 2h | 1 | 3 | 0 | 101.9 | 81.7 | 25.8 | 47.0 |
| 4h | 2 | 5 | 3 | 305.8 | 305.8 | 85.8 | 105.6 |
| 8h | 3 | 5 | 14 | 784.9 | 784.9 | 126.4 | 226.4 |
| 12h | 3 | 12 | 28 | 1.3K | 1.2K | 392.3 | 340.9 |
| 24h | 3 | 12 | 53 | 3.0K | 2.8K | 730.9 | 406.1 |
| 48h | 3 | 14 | 71 | 7.8K | 7.8K | 1.3K | 1.4K |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 39m | 74 | 0 of 37 tiles |
| storage ×0.5 | 1h 39m | 83 | 5 of 45 tiles |
| good player | 1h 43m | 88 | 5 of 44 tiles |
| storage ×2 | 1h 50m | 88 | 5 of 43 tiles |
| storage ×4 | 1h 58m | 83 | 6 of 43 tiles |
| storage-heavy | 2h 45m | 82 | 6 of 41 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 38 min | 75 | 2155 | 4 | 101 |
| 1h | 1h 03m | 45 | 1825 | 4 | 96 |
| 2h | 2h | 23 | 1568 | 4 | 139 |
| 3h | 3h | 15 | 1235 | 9 | 165 |
| 4h | 4h | 11 | 986 | 10 | 163 |
| 6h | 6h | 8 | 814 | 19 | 188 |
| 8h | 8h | 6 | 664 | 22 | 196 |
| 12h | 12h | 4 | 467 | 42 | 196 |
| 24h | 24h | 2 | 231 | 68 | 163 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -4% time, storage-heavy takes +60% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 8h 48m, against 1h 39m for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 43m for the good player | yes |
| A player who looks in now and then wins after 4 to 7 days | 72h 38m | **no** |
| That takes 12 to 14 runs | 15 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 11h 18m, with 42 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 26% when early, 15% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 38 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 113 s | yes |
| The first hour is active: never 5 minutes without a purchase | 133 s | yes |
| A player who looks in now and then always has something to buy | purchases per visit: 45, 30, 3, 4, 37, 49, 6, 14, 1 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 8 of 44 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 2 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 1.6B | yes |
