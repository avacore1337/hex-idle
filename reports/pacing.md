# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to map 2

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Can go to map 2 after | Runs | The first runs |
|---|---|---|---|
| always there | 12h 56m | 8 | 1h 18m: 4, 37 min: 4, 1h 23m: 5, 1h 50m: 6, 1h 39m: 7, 1h 48m: 11, 2h 12m: 10, 2h 09m: 15 |
| three visits a day | 41h 01m | 5 | 12h 01m: 15, 5h: 10, 8h: 13, 11h: 15, 5h: 10 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 55 min | 4 | 8 | 27 | 65 | 51 | 5 | 152 |
| good player | 1h 06m | 1 | 8 | 24 | 54 | 50 | 5 | 155 |
| storage-heavy | 2h 13m | 0 | 5 | 22 | 42 | 42 | 5 | 62 |
| casual | 12h 01m | 1 | 1 | 1 | 48 | 47 | 5 | 155 |
| careless 1 | 4h 12m | 0 | 2 | 10 | 10 | 49 | 5 | 22 |
| careless 2 | 12h 42m | 0 | 1 | 2 | 26 | 47 | 5 | 17 |
| careless 3 | 5h 47m | 1 | 1 | 14 | 37 | 48 | 5 | 18 |
| careless 4 | 4h 49m | 0 | 1 | 14 | 30 | 48 | 5 | 14 |
| careless 5 | 4h 30m | 0 | 1 | 9 | 10 | 50 | 5 | 18 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 1 | 0 | 64.9 | 64.9 | 23.8 | 29.0 |
| 2h | 2 | 3 | 0 | 105.3 | 105.3 | 41.6 | 52.6 |
| 4h | 2 | 3 | 3 | 157.9 | 157.9 | 56.2 | 87.5 |
| 8h | 3 | 7 | 8 | 207.0 | 207.0 | 81.0 | 117.0 |
| 12h | 3 | 7 | 14 | 256.5 | 256.5 | 91.8 | 122.4 |
| 24h | 3 | 7 | 29 | 315.0 | 315.0 | 102.0 | 136.8 |
| 48h | 3 | 7 | 44 | 379.5 | 379.5 | 125.4 | 151.2 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 55 min | 65 | 0 of 51 tiles |
| storage ×0.5 | 1h | 54 | 2 of 51 tiles |
| good player | 1h 06m | 54 | 3 of 50 tiles |
| storage ×2 | 1h 14m | 54 | 3 of 49 tiles |
| storage ×4 | 1h 37m | 46 | 3 of 48 tiles |
| storage-heavy | 2h 13m | 42 | 3 of 42 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 58 min | 49 | 514 | 4 | 14 |
| 1h | 1h 17m | 37 | 454 | 4 | 19 |
| 2h | 2h | 23 | 351 | 5 | 25 |
| 3h | 3h | 15 | 346 | 7 | 36 |
| 4h | 4h | 12 | 327 | 8 | 38 |
| 6h | 6h | 8 | 266 | 17 | 42 |
| 8h | 8h | 6 | 206 | 18 | 45 |
| 12h | 12h | 4 | 169 | 24 | 62 |
| 24h | 24h | 2 | 102 | 39 | 63 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -17% time, storage-heavy takes +102% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 4h 49m, against 55 min for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 06m for the good player | yes |
| A player who looks in three times a day can go to map 2 after 3 to 5 days | 41h 01m | **no** |
| That takes 8 to 12 runs | 5 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 1h 06m, with 4 relics | yes |
| Missing the best reset time by 20% costs less than 10% | 68% when early, 16% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 58 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 75 s | yes |
| The first hour is active: never 5 minutes without a purchase | 121 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 91, 79, 68, 80, 11 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 12 of 50 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 2 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 114.9M | yes |
