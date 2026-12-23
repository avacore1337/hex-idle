# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to map 2

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Can go to map 2 after | Runs | The first runs |
|---|---|---|---|
| always there | 40h 56m | 15 | 2h 47m: 6, 1h 49m: 6, 3h 13m: 10, 1h 47m: 10, 1h 27m: 14, 1h 36m: 14, 2h 12m: 15, 3h 19m: 18, 2h 51m: 19, 2h 53m: 25, 2h 46m: 25, 3h 11m: 25 |
| three visits a day | 121h 01m | 11 | 12h 01m: 10, 29h: 51, 8h: 14, 11h: 15, 5h: 14, 8h: 15, 11h: 27, 5h 06m: 17, 8h 02m: 24, 10h 59m: 24, 12h 53m: 32 |

## One long run, without sailing

| Bot | 5 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 27m | 1 | 6 | 17 | 71 | 42 | 5 | 201 |
| good player | 1h 38m | 1 | 6 | 15 | 55 | 39 | 5 | 179 |
| storage-heavy | 3h 18m | 0 | 6 | 10 | 34 | 29 | 5 | 61 |
| casual | 12h 01m | 1 | 1 | 1 | 54 | 38 | 5 | 179 |
| careless 1 | 6h 17m | 0 | 0 | 10 | 42 | 51 | 5 | 18 |
| careless 2 | 7h | 0 | 1 | 10 | 22 | 51 | 5 | 13 |
| careless 3 | 6h 01m | 0 | 1 | 10 | 17 | 51 | 5 | 13 |
| careless 4 | 9h 26m | 0 | 0 | 6 | 21 | 50 | 5 | 14 |
| careless 5 | 8h 56m | 0 | 1 | 6 | 21 | 49 | 5 | 13 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 1 | 0 | 27.1 | 18.8 | 7.1 | 15.4 |
| 2h | 3 | 3 | 0 | 56.9 | 33.1 | 13.8 | 22.5 |
| 4h | 3 | 3 | 0 | 69.8 | 53.3 | 23.9 | 34.6 |
| 8h | 7 | 7 | 0 | 102.9 | 71.8 | 33.0 | 52.5 |
| 12h | 7 | 7 | 1 | 112.6 | 86.6 | 40.8 | 55.4 |
| 24h | 14 | 7 | 14 | 139.5 | 106.3 | 50.4 | 79.4 |
| 48h | 14 | 7 | 34 | 152.1 | 130.9 | 60.5 | 86.9 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 5 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 27m | 71 | 0 of 42 tiles |
| storage ×0.5 | 1h 33m | 59 | 4 of 40 tiles |
| good player | 1h 38m | 55 | 4 of 39 tiles |
| storage ×2 | 1h 47m | 55 | 4 of 38 tiles |
| storage ×4 | 2h 08m | 49 | 3 of 34 tiles |
| storage-heavy | 3h 18m | 34 | 4 of 29 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 2h 30m | 19 | 360 | 4 | 25 |
| 1h | 2h 30m | 19 | 360 | 4 | 25 |
| 2h | 2h 35m | 18 | 342 | 6 | 21 |
| 3h | 3h 09m | 15 | 282 | 6 | 34 |
| 4h | 4h | 12 | 305 | 6 | 47 |
| 6h | 6h | 8 | 268 | 14 | 41 |
| 8h | 8h | 6 | 222 | 14 | 53 |
| 12h | 12h | 4 | 183 | 15 | 75 |
| 24h | 24h | 2 | 148 | 35 | 113 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -11% time, storage-heavy takes +102% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 5 relics within 4× the best time | 7h, against 1h 27m for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 36m for the good player | yes |
| A player who looks in three times a day can go to map 2 after 3 to 5 days | 121h 01m | **no** |
| That takes 8 to 12 runs | 11 runs | yes |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 1h 38m, with 6 relics | yes |
| Missing the best reset time by 20% costs less than 10% | 79% when early, 16% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 2h 30m on average | yes |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 87 s | yes |
| The first hour is active: never 5 minutes without a purchase | 165 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 226, 120, 83, 39, 56 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 9 of 39 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 2 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 601.1M | yes |
