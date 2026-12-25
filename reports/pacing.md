# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Wins after | Runs | The first runs |
|---|---|---|---|
| always there | 44h 53m | 30 | 1h 09m: 4, 39 min: 4, 1h 33m: 5, 1h 31m: 6, 1h 50m: 7, 2h 12m: 8, 2h 26m: 10, 2h 34m: 10, 2h 07m: 9, 2h 06m: 10, 1h 21m: 9, 1h 38m: 10 |
| three visits a day | 145h 01m | 18 | 12h 01m: 15, 5h: 8, 8h: 9, 11h: 12, 5h: 8, 8h: 13, 11h: 18, 5h 01m: 11, 7h 59m: 18, 11h: 18, 5h 01m: 11, 7h 59m: 20 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 56 min | 4 | 9 | 26 | 65 | 52 | 5 | 151 |
| good player | 1h 06m | 1 | 8 | 22 | 60 | 50 | 5 | 155 |
| storage-heavy | 2h 03m | 1 | 5 | 20 | 42 | 42 | 5 | 83 |
| casual | 12h 01m | 1 | 1 | 1 | 51 | 48 | 5 | 155 |
| careless 1 | 6h 54m | 0 | 1 | 10 | 27 | 49 | 5 | 6 |
| careless 2 | 7h 16m | 0 | 3 | 4 | 29 | 45 | 5 | 17 |
| careless 3 | 5h 58m | 0 | 3 | 4 | 24 | 44 | 5 | 9 |
| careless 4 | 9h 42m | 0 | 0 | 4 | 27 | 47 | 5 | 11 |
| careless 5 | 6h 57m | 0 | 3 | 6 | 19 | 49 | 5 | 15 |
| wins, always there | 1h 06m | 1 | - | - | 10 | 40 | 4 | 7209 |
| wins, three visits a day | 12h 01m | 1 | 1 | 1 | 18 | 32 | 4 | 2221 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 1 | 0 | 70.4 | 69.3 | 19.8 | 29.0 |
| 2h | 2 | 3 | 0 | 105.3 | 105.3 | 41.6 | 52.6 |
| 4h | 2 | 3 | 3 | 167.4 | 163.3 | 56.2 | 72.9 |
| 8h | 3 | 5 | 12 | 226.5 | 210.0 | 81.0 | 107.1 |
| 12h | 3 | 5 | 14 | 282.0 | 256.5 | 98.4 | 116.1 |
| 24h | 3 | 7 | 29 | 315.0 | 315.0 | 112.2 | 153.9 |
| 48h | 3 | 7 | 50 | 348.0 | 373.5 | 125.4 | 170.1 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 56 min | 65 | 0 of 52 tiles |
| storage ×0.5 | 1h 01m | 54 | 2 of 51 tiles |
| good player | 1h 06m | 60 | 2 of 50 tiles |
| storage ×2 | 1h 15m | 54 | 3 of 49 tiles |
| storage ×4 | 1h 36m | 49 | 4 of 48 tiles |
| storage-heavy | 2h 03m | 42 | 3 of 42 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 58 min | 49 | 453 | 4 | 10 |
| 1h | 1h 16m | 37 | 431 | 4 | 19 |
| 2h | 2h 01m | 23 | 357 | 5 | 29 |
| 3h | 3h | 15 | 295 | 7 | 38 |
| 4h | 4h 02m | 11 | 262 | 8 | 48 |
| 6h | 6h | 7 | 194 | 15 | 38 |
| 8h | 8h 03m | 5 | 169 | 20 | 38 |
| 12h | 12h | 4 | 155 | 24 | 54 |
| 24h | 24h | 2 | 102 | 39 | 63 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -15% time, storage-heavy takes +86% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 6h 57m, against 56 min for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 06m for the good player | yes |
| A player who looks in three times a day wins after 3 to 5 days | 145h 01m | **no** |
| That takes 8 to 12 runs | 18 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 12 min, with 1 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 100% when early, 14% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 58 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 75 s | yes |
| The first hour is active: never 5 minutes without a purchase | 121 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 99, 63, 69, 81, 25 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 12 of 50 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 3 are new | yes |
| No amount can exceed 1e12 units | the most in store was 106.6M | yes |
