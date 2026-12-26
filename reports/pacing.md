# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Wins after | Runs | The first runs |
|---|---|---|---|
| always there | 25h 03m | 28 | 1h 09m: 4, 44 min: 4, 1h 20m: 5, 1h 23m: 6, 1h 13m: 7, 1h 31m: 9, 1h 34m: 10, 1h 33m: 9, 50 min: 9, 52 min: 11, 50 min: 11, 56 min: 13 |
| three visits a day | 121h 01m | 14 | 12h 01m: 8, 5h 05m: 5, 8h: 5, 15h 55m: 12, 8h: 18, 11h: 23, 5h: 19, 8h: 23, 11h: 25, 5h: 25, 8h: 26, 11h: 27 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 56 min | 4 | 10 | 28 | 65 | 51 | 5 | 146 |
| good player | 1h 07m | 3 | 10 | 24 | 57 | 51 | 5 | 153 |
| storage-heavy | 2h 04m | 1 | 8 | 23 | 48 | 43 | 5 | 73 |
| casual | 12h 01m | 3 | 3 | 3 | 34 | 32 | 5 | 153 |
| careless 1 | 14h 47m | 0 | 0 | 2 | 25 | 49 | 5 | 6 |
| careless 2 | 15h 30m | 0 | 3 | 3 | 24 | 46 | 5 | 17 |
| careless 3 | 6h 15m | 0 | 3 | 4 | 24 | 43 | 5 | 9 |
| careless 4 | 9h 49m | 0 | 0 | 4 | 27 | 47 | 5 | 11 |
| careless 5 | 5h 13m | 0 | 3 | 7 | 26 | 47 | 5 | 14 |
| wins, always there | 1h 07m | 3 | - | - | 10 | 31 | 3 | 5839 |
| wins, three visits a day | 12h 01m | 3 | 3 | 3 | 25 | 32 | 3 | 1707 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 69.3 | 67.1 | 19.8 | 29.0 |
| 2h | 2 | 3 | 0 | 110.7 | 110.7 | 41.6 | 52.6 |
| 4h | 2 | 5 | 3 | 163.3 | 163.3 | 56.2 | 72.9 |
| 8h | 3 | 7 | 12 | 231.0 | 231.0 | 79.9 | 60.7 |
| 12h | 3 | 7 | 14 | 256.5 | 256.5 | 95.2 | 98.0 |
| 24h | 3 | 7 | 23 | 315.0 | 314.4 | 67.1 | 62.9 |
| 48h | 3 | 10 | 44 | 379.5 | 348.0 | 98.4 | 74.6 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 56 min | 65 | 0 of 51 tiles |
| storage ×0.5 | 1h 02m | 57 | 3 of 51 tiles |
| good player | 1h 07m | 57 | 4 of 51 tiles |
| storage ×2 | 1h 13m | 63 | 4 of 50 tiles |
| storage ×4 | 1h 28m | 60 | 4 of 48 tiles |
| storage-heavy | 2h 04m | 48 | 4 of 43 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 45 min | 63 | 857 | 4 | 27 |
| 1h | 1h 08m | 42 | 609 | 4 | 25 |
| 2h | 2h | 23 | 455 | 5 | 45 |
| 3h | 3h | 16 | 419 | 9 | 50 |
| 4h | 4h | 12 | 395 | 10 | 51 |
| 6h | 6h | 8 | 297 | 20 | 49 |
| 8h | 8h | 6 | 249 | 22 | 68 |
| 12h | 12h | 4 | 173 | 24 | 48 |
| 24h | 24h | 2 | 105 | 39 | 66 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -16% time, storage-heavy takes +85% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 9h 49m, against 56 min for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 07m for the good player | yes |
| A player who looks in three times a day wins after 4 to 7 days | 121h 01m | yes |
| That takes 12 to 14 runs | 14 runs | yes |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 2h 13m, with 8 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 37% when early, 16% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 45 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 109 s | yes |
| The first hour is active: never 5 minutes without a purchase | 109 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 8, 25, 21, 12, 1 | yes |
| No building type fills more than half the tiles in the best runs | mine, on 12 of 51 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 4 are new | yes |
| No amount can exceed 1e12 units | the most in store was 17.4M | yes |
