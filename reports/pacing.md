# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to map 2

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Can go to map 2 after | Runs | The first runs |
|---|---|---|---|
| always there | 13h 53m | 8 | 1h 36m: 4, 47 min: 4, 1h 39m: 5, 1h 45m: 7, 1h 46m: 7, 2h 05m: 12, 2h 07m: 12, 2h 08m: 12 |
| three visits a day | 49h 01m | 6 | 12h 01m: 15, 5h: 10, 8h: 11, 11h: 13, 5h: 10, 8h: 15 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 07m | 1 | 8 | 31 | 65 | 50 | 5 | 139 |
| good player | 1h 19m | 1 | 11 | 24 | 60 | 50 | 5 | 138 |
| storage-heavy | 2h 23m | 0 | 5 | 22 | 48 | 43 | 5 | 46 |
| casual | 12h 01m | 1 | 1 | 1 | 48 | 44 | 5 | 138 |
| careless 1 | 4h 58m | 0 | 1 | 9 | 27 | 51 | 5 | 22 |
| careless 2 | 10h | 0 | 1 | 4 | 22 | 46 | 5 | 16 |
| careless 3 | 8h 33m | 1 | 1 | 8 | 30 | 49 | 5 | 18 |
| careless 4 | 5h 45m | 0 | 1 | 9 | 10 | 49 | 5 | 14 |
| careless 5 | 4h 21m | 0 | 1 | 13 | 32 | 50 | 5 | 17 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 1 | 0 | 60.5 | 60.5 | 18.0 | 23.8 |
| 2h | 1 | 3 | 0 | 98.4 | 98.4 | 34.1 | 46.8 |
| 4h | 2 | 7 | 2 | 163.3 | 163.3 | 49.1 | 85.0 |
| 8h | 3 | 7 | 12 | 231.0 | 231.0 | 72.0 | 122.4 |
| 12h | 3 | 7 | 14 | 258.0 | 258.0 | 91.8 | 153.9 |
| 24h | 3 | 7 | 29 | 316.5 | 316.5 | 114.0 | 189.0 |
| 48h | 3 | 7 | 50 | 346.5 | 381.0 | 138.6 | 205.2 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 07m | 65 | 0 of 50 tiles |
| storage ×0.5 | 1h 13m | 54 | 3 of 51 tiles |
| good player | 1h 19m | 60 | 3 of 50 tiles |
| storage ×2 | 1h 32m | 60 | 3 of 49 tiles |
| storage ×4 | 1h 41m | 56 | 3 of 47 tiles |
| storage-heavy | 2h 23m | 48 | 3 of 43 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 50 min | 57 | 641 | 4 | 14 |
| 1h | 1h 13m | 39 | 530 | 4 | 21 |
| 2h | 2h | 24 | 418 | 4 | 35 |
| 3h | 3h | 16 | 373 | 5 | 36 |
| 4h | 4h | 12 | 334 | 7 | 43 |
| 6h | 6h | 8 | 301 | 20 | 48 |
| 8h | 8h | 6 | 216 | 22 | 45 |
| 12h | 12h | 4 | 177 | 24 | 58 |
| 24h | 24h | 2 | 102 | 39 | 63 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -15% time, storage-heavy takes +81% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 5h 45m, against 1h 07m for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 19m for the good player | yes |
| A player who looks in three times a day can go to map 2 after 3 to 5 days | 49h 01m | **no** |
| That takes 8 to 12 runs | 6 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 5h 39m, with 20 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 25% when early, 12% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 50 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 94 s | yes |
| The first hour is active: never 5 minutes without a purchase | 106 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 70, 69, 40, 125, 13 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 11 of 50 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 1 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 73.9M | yes |
