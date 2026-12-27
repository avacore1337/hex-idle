# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Wins after | Runs | The first runs |
|---|---|---|---|
| always there | 22h 17m | 28 | 1h 11m: 4, 43 min: 4, 1h 20m: 5, 1h 26m: 7, 44 min: 7, 43 min: 8, 1h 35m: 10, 52 min: 9, 51 min: 10, 50 min: 10, 52 min: 11, 45 min: 11 |
| three visits a day | 156h 06m | 18 | 12h 01m: 8, 5h: 4, 8h: 5, 11h: 7, 5h: 10, 8h: 11, 11h: 14, 5h: 11, 8h: 19, 11h: 20, 5h: 16, 19h: 27 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h | 4 | 11 | 31 | 68 | 52 | 5 | 144 |
| good player | 1h 09m | 3 | 11 | 28 | 58 | 50 | 5 | 154 |
| storage-heavy | 2h 05m | 3 | 8 | 22 | 51 | 45 | 5 | 90 |
| casual | 12h 01m | 3 | 3 | 3 | 31 | 33 | 5 | 154 |
| careless 1 | 7h 40m | 0 | 1 | 6 | 30 | 48 | 5 | 7 |
| careless 2 | 8h 17m | 0 | 3 | 4 | 27 | 49 | 5 | 17 |
| careless 3 | 4h 13m | 0 | 1 | 14 | 37 | 50 | 5 | 9 |
| careless 4 | 9h 49m | 0 | 0 | 4 | 33 | 47 | 5 | 10 |
| careless 5 | 5h 09m | 0 | 1 | 15 | 31 | 50 | 5 | 14 |
| wins, always there | 1h 09m | 3 | - | - | 10 | 34 | 3 | 5928 |
| wins, three visits a day | 12h 01m | 3 | 3 | 3 | 24 | 35 | 3 | 2360 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 69.3 | 69.3 | 15.8 | 36.3 |
| 2h | 2 | 3 | 0 | 118.8 | 118.8 | 35.6 | 47.8 |
| 4h | 2 | 5 | 4 | 183.6 | 183.6 | 45.2 | 49.7 |
| 8h | 3 | 10 | 13 | 231.0 | 231.0 | 74.4 | 67.2 |
| 12h | 3 | 10 | 15 | 265.5 | 262.5 | 72.0 | 81.1 |
| 24h | 3 | 10 | 30 | 315.0 | 315.0 | 69.4 | 86.8 |
| 48h | 3 | 10 | 45 | 379.5 | 323.8 | 79.5 | 84.2 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h | 68 | 0 of 52 tiles |
| storage ×0.5 | 1h 06m | 58 | 4 of 52 tiles |
| good player | 1h 09m | 58 | 4 of 50 tiles |
| storage ×2 | 1h 15m | 61 | 4 of 50 tiles |
| storage ×4 | 1h 28m | 59 | 5 of 47 tiles |
| storage-heavy | 2h 05m | 51 | 6 of 45 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 41 min | 70 | 1171 | 4 | 33 |
| 1h | 1h 04m | 44 | 762 | 4 | 48 |
| 2h | 2h | 23 | 495 | 4 | 46 |
| 3h | 3h | 15 | 418 | 9 | 51 |
| 4h | 4h | 12 | 399 | 10 | 53 |
| 6h | 6h | 8 | 299 | 21 | 58 |
| 8h | 8h | 6 | 235 | 26 | 55 |
| 12h | 12h | 4 | 175 | 28 | 66 |
| 24h | 24h | 2 | 107 | 40 | 67 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -13% time, storage-heavy takes +81% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 7h 40m, against 1h for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 09m for the good player | yes |
| A player who looks in three times a day wins after 4 to 7 days | 156h 06m | yes |
| That takes 12 to 14 runs | 18 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 5h 51m, with 24 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 37% when early, 13% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 41 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 109 s | yes |
| The first hour is active: never 5 minutes without a purchase | 138 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 35, 3, 12, 29, 10 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 12 of 50 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 2 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 27.7M | yes |
