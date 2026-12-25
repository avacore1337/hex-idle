# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Wins after | Runs | The first runs |
|---|---|---|---|
| always there | 25h 51m | 27 | 1h 08m: 4, 42 min: 4, 1h 29m: 5, 1h 28m: 6, 1h 24m: 8, 1h 27m: 10, 56 min: 9, 1h 34m: 9, 1h 21m: 9, 1h 24m: 9, 58 min: 14, 53 min: 11 |
| three visits a day | 108h 01m | 13 | 12h 01m: 15, 5h: 10, 8h: 15, 11h: 18, 5h: 18, 8h: 23, 11h: 23, 5h: 22, 8h: 29, 11h: 24, 5h: 29, 8h: 24 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 57 min | 4 | 10 | 27 | 65 | 51 | 5 | 146 |
| good player | 1h 06m | 3 | 10 | 24 | 63 | 50 | 5 | 150 |
| storage-heavy | 2h 07m | 1 | 7 | 23 | 48 | 45 | 5 | 83 |
| casual | 12h 01m | 3 | 3 | 3 | 51 | 48 | 5 | 150 |
| careless 1 | 6h 54m | 0 | 1 | 10 | 27 | 49 | 5 | 6 |
| careless 2 | 7h 16m | 0 | 3 | 4 | 29 | 45 | 5 | 17 |
| careless 3 | 5h 58m | 0 | 3 | 4 | 24 | 44 | 5 | 9 |
| careless 4 | 9h 42m | 0 | 0 | 4 | 27 | 47 | 5 | 11 |
| careless 5 | 6h 57m | 0 | 3 | 6 | 19 | 49 | 5 | 15 |
| wins, always there | 1h 06m | 3 | - | - | 11 | 34 | 3 | 5895 |
| wins, three visits a day | 12h 01m | 3 | 3 | 3 | 20 | 33 | 3 | 1743 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 64.9 | 62.7 | 19.8 | 29.0 |
| 2h | 2 | 3 | 0 | 105.3 | 105.3 | 41.6 | 52.6 |
| 4h | 2 | 5 | 3 | 149.8 | 147.2 | 56.2 | 83.4 |
| 8h | 3 | 7 | 12 | 204.0 | 204.0 | 81.0 | 107.1 |
| 12h | 3 | 7 | 14 | 256.5 | 256.5 | 84.0 | 107.1 |
| 24h | 3 | 10 | 30 | 286.5 | 315.0 | 112.2 | 136.8 |
| 48h | 3 | 10 | 50 | 367.5 | 348.0 | 125.4 | 151.2 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 57 min | 65 | 0 of 51 tiles |
| storage ×0.5 | 1h 02m | 57 | 3 of 52 tiles |
| good player | 1h 06m | 63 | 3 of 50 tiles |
| storage ×2 | 1h 16m | 57 | 3 of 49 tiles |
| storage ×4 | 1h 34m | 49 | 4 of 48 tiles |
| storage-heavy | 2h 07m | 48 | 7 of 45 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 44 min | 64 | 843 | 4 | 32 |
| 1h | 1h 07m | 42 | 545 | 4 | 24 |
| 2h | 2h | 23 | 408 | 5 | 39 |
| 3h | 3h | 16 | 414 | 9 | 49 |
| 4h | 4h | 12 | 352 | 10 | 51 |
| 6h | 6h | 8 | 284 | 20 | 58 |
| 8h | 8h | 6 | 215 | 22 | 42 |
| 12h | 12h | 4 | 156 | 24 | 43 |
| 24h | 24h | 2 | 108 | 42 | 66 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -14% time, storage-heavy takes +92% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 6h 57m, against 57 min for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 06m for the good player | yes |
| A player who looks in three times a day wins after 4 to 7 days | 108h 01m | yes |
| That takes 12 to 14 runs | 13 runs | yes |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 1h 06m, with 4 relics | yes |
| Missing the best reset time by 20% costs less than 10% | 100% when early, 16% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 44 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 109 s | yes |
| The first hour is active: never 5 minutes without a purchase | 144 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 103, 73, 87, 55, 26 | yes |
| No building type fills more than half the tiles in the best runs | lumberjack, on 12 of 50 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 3 are new | yes |
| No amount can exceed 1e12 units | the most in store was 105.5M | yes |
