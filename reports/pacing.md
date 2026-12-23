# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to map 2

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Can go to map 2 after | Runs | The first runs |
|---|---|---|---|
| always there | 34h 36m | 12 | 1h 43m: 6, 46 min: 6, 9h 37m: 28, 1h 21m: 10, 1h 21m: 14, 1h 22m: 14, 2h 36m: 25, 2h 40m: 22, 3h 03m: 26, 4h 41m: 31, 2h 43m: 25, 2h 43m: 25 |
| three visits a day | 108h 01m | 8 | 25h 01m: 31, 16h: 29, 19h: 48, 5h 06m: 22, 7h 55m: 14, 11h 04m: 27, 4h 57m: 15, 18h 58m: 49 |

## One long run, without sailing

| Bot | 5 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 21m | 1 | 6 | 17 | 71 | 42 | 5 | 209 |
| good player | 1h 30m | 1 | 6 | 16 | 59 | 40 | 5 | 203 |
| storage-heavy | 2h 57m | 0 | 6 | 14 | 46 | 32 | 5 | 81 |
| casual | 12h 01m | 1 | 1 | 1 | 54 | 38 | 5 | 203 |
| careless 1 | 7h 38m | 0 | 1 | 6 | 21 | 49 | 5 | 25 |
| careless 2 | 4h 44m | 0 | 1 | 10 | 37 | 51 | 5 | 13 |
| careless 3 | 10h 17m | 0 | 1 | 6 | 10 | 42 | 4 | 14 |
| careless 4 | 7h 42m | 0 | 1 | 6 | 17 | 51 | 5 | 14 |
| careless 5 | 7h 44m | 0 | 1 | 6 | 21 | 46 | 5 | 15 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 1 | 0 | 32.3 | 17.0 | 8.2 | 17.4 |
| 2h | 3 | 3 | 0 | 71.3 | 35.6 | 15.0 | 25.9 |
| 4h | 3 | 3 | 0 | 86.4 | 51.8 | 23.0 | 36.7 |
| 8h | 7 | 7 | 0 | 139.3 | 75.8 | 35.0 | 48.6 |
| 12h | 7 | 7 | 2 | 153.9 | 83.8 | 37.9 | 61.2 |
| 24h | 14 | 7 | 15 | 187.2 | 125.2 | 53.6 | 74.5 |
| 48h | 14 | 7 | 38 | 202.5 | 136.5 | 58.0 | 94.5 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 5 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 21m | 71 | 0 of 42 tiles |
| storage ×0.5 | 1h 25m | 64 | 4 of 41 tiles |
| good player | 1h 30m | 59 | 4 of 40 tiles |
| storage ×2 | 1h 51m | 55 | 4 of 39 tiles |
| storage ×4 | 2h 01m | 54 | 4 of 36 tiles |
| storage-heavy | 2h 57m | 46 | 4 of 32 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 1h 53m | 25 | 485 | 4 | 21 |
| 1h | 1h 54m | 25 | 485 | 4 | 21 |
| 2h | 2h 19m | 20 | 453 | 6 | 43 |
| 3h | 3h 05m | 15 | 342 | 6 | 53 |
| 4h | 4h | 12 | 355 | 6 | 68 |
| 6h | 6h | 8 | 284 | 6 | 53 |
| 8h | 8h | 6 | 241 | 14 | 54 |
| 12h | 12h | 4 | 189 | 16 | 70 |
| 24h | 24h | 2 | 124 | 35 | 89 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -10% time, storage-heavy takes +97% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 5 relics within 4× the best time | 7h 42m, against 1h 21m for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 29m for the good player | yes |
| A player who looks in three times a day can go to map 2 after 3 to 5 days | 108h 01m | yes |
| That takes 8 to 12 runs | 8 runs | yes |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 1h 30m, with 6 relics | yes |
| Missing the best reset time by 20% costs less than 10% | 79% when early, 17% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 1h 54m on average | yes |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 111 s | yes |
| The first hour is active: never 5 minutes without a purchase | 145 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 244, 135, 69, 51, 75 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 9 of 40 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 2 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 735.9M | yes |
