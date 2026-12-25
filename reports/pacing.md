# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Wins after | Runs | The first runs |
|---|---|---|---|
| always there | 24h 47m | 27 | 1h 09m: 4, 40 min: 4, 1h 30m: 5, 1h 33m: 6, 1h 19m: 8, 1h 26m: 9, 51 min: 9, 1h 28m: 9, 1h 06m: 9, 1h 09m: 13, 58 min: 14, 46 min: 11 |
| three visits a day | 161h 01m | 13 | 12h 01m: 8, 5h 18m: 7, 24h: 18, 24h: 31, 31h 42m: 36, 11h: 16, 5h: 16, 8h: 20, 11h: 21, 5h: 20, 8h: 25, 11h: 23 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 56 min | 4 | 10 | 27 | 65 | 51 | 5 | 146 |
| good player | 1h 07m | 3 | 10 | 24 | 57 | 51 | 5 | 153 |
| storage-heavy | 2h 04m | 1 | 8 | 22 | 55 | 44 | 5 | 73 |
| casual | 12h 01m | 3 | 3 | 3 | 34 | 32 | 5 | 153 |
| careless 1 | 6h 07m | 0 | 1 | 10 | 31 | 50 | 5 | 6 |
| careless 2 | 8h 03m | 0 | 3 | 4 | 25 | 48 | 5 | 17 |
| careless 3 | 8h 11m | 0 | 3 | 9 | 23 | 47 | 5 | 9 |
| careless 4 | 9h 49m | 0 | 0 | 4 | 27 | 45 | 5 | 11 |
| careless 5 | 5h 13m | 0 | 3 | 7 | 26 | 46 | 5 | 14 |
| wins, always there | 1h 07m | 3 | - | - | 13 | 34 | 3 | 5761 |
| wins, three visits a day | 12h 01m | 3 | 3 | 3 | 20 | 35 | 4 | 1413 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 69.3 | 67.1 | 19.8 | 29.0 |
| 2h | 2 | 3 | 0 | 108.0 | 108.0 | 41.6 | 52.6 |
| 4h | 2 | 5 | 3 | 160.7 | 160.7 | 56.2 | 70.4 |
| 8h | 3 | 7 | 12 | 225.0 | 222.0 | 81.0 | 75.9 |
| 12h | 3 | 7 | 14 | 256.5 | 256.5 | 60.7 | 52.8 |
| 24h | 3 | 10 | 30 | 286.5 | 315.0 | 94.7 | 89.2 |
| 48h | 3 | 10 | 44 | 379.5 | 379.5 | 113.0 | 74.7 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 56 min | 65 | 0 of 51 tiles |
| storage ×0.5 | 1h 02m | 57 | 3 of 52 tiles |
| good player | 1h 07m | 57 | 3 of 51 tiles |
| storage ×2 | 1h 13m | 57 | 4 of 49 tiles |
| storage ×4 | 1h 28m | 53 | 5 of 47 tiles |
| storage-heavy | 2h 04m | 55 | 5 of 44 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 44 min | 64 | 866 | 4 | 28 |
| 1h | 1h 06m | 43 | 617 | 4 | 29 |
| 2h | 2h | 23 | 412 | 5 | 42 |
| 3h | 3h | 15 | 339 | 8 | 49 |
| 4h | 4h | 12 | 359 | 10 | 48 |
| 6h | 6h | 8 | 273 | 20 | 52 |
| 8h | 8h | 6 | 215 | 22 | 42 |
| 12h | 12h | 4 | 183 | 24 | 62 |
| 24h | 24h | 2 | 108 | 42 | 66 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -16% time, storage-heavy takes +85% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 8h 03m, against 56 min for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 07m for the good player | yes |
| A player who looks in three times a day wins after 4 to 7 days | 161h 01m | yes |
| That takes 12 to 14 runs | 13 runs | yes |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 5h 27m, with 20 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 37% when early, 12% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 44 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 109 s | yes |
| The first hour is active: never 5 minutes without a purchase | 109 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 8, 25, 21, 12, 1 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 12 of 51 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 3 are new | yes |
| No amount can exceed 1e12 units | the most in store was 15.7M | yes |
