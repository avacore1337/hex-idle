# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to map 2

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Can go to map 2 after | Runs | The first runs |
|---|---|---|---|
| always there | 15h 17m | 9 | 1h 32m: 4, 45 min: 4, 1h 20m: 5, 1h 33m: 6, 1h 24m: 7, 2h 27m: 10, 1h 54m: 11, 2h 11m: 10, 2h 11m: 10 |
| three visits a day | 41h 01m | 5 | 12h 01m: 15, 5h: 10, 8h: 15, 11h: 15, 5h: 10 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 18m | 2 | 8 | 28 | 65 | 51 | 5 | 145 |
| good player | 1h 15m | 1 | 7 | 24 | 60 | 50 | 5 | 148 |
| storage-heavy | 2h 17m | 0 | 5 | 22 | 48 | 43 | 5 | 53 |
| casual | 12h 01m | 1 | 1 | 1 | 48 | 46 | 5 | 148 |
| careless 1 | 4h 56m | 0 | 1 | 9 | 26 | 51 | 5 | 22 |
| careless 2 | 17h 24m | 0 | 1 | 1 | 17 | 41 | 4 | 16 |
| careless 3 | 9h 32m | 1 | 1 | 4 | 21 | 46 | 5 | 18 |
| careless 4 | 5h 44m | 0 | 1 | 9 | 25 | 50 | 5 | 14 |
| careless 5 | 5h 14m | 0 | 1 | 9 | 26 | 48 | 5 | 17 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 1 | 0 | 70.4 | 70.4 | 15.8 | 26.4 |
| 2h | 1 | 3 | 0 | 105.6 | 106.8 | 37.0 | 46.8 |
| 4h | 2 | 3 | 2 | 143.1 | 183.6 | 56.2 | 85.0 |
| 8h | 3 | 7 | 12 | 205.5 | 256.5 | 72.0 | 122.4 |
| 12h | 3 | 7 | 14 | 258.0 | 280.5 | 91.8 | 152.1 |
| 24h | 3 | 7 | 29 | 285.0 | 373.5 | 114.0 | 170.1 |
| 48h | 3 | 7 | 50 | 346.5 | 385.5 | 126.0 | 207.0 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 18m | 65 | 0 of 51 tiles |
| storage ×0.5 | 1h 21m | 54 | 3 of 52 tiles |
| good player | 1h 15m | 60 | 3 of 50 tiles |
| storage ×2 | 1h 24m | 54 | 4 of 49 tiles |
| storage ×4 | 1h 36m | 50 | 3 of 47 tiles |
| storage-heavy | 2h 17m | 48 | 4 of 43 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 1h | 47 | 460 | 4 | 11 |
| 1h | 1h 17m | 37 | 425 | 4 | 18 |
| 2h | 2h 01m | 23 | 361 | 4 | 34 |
| 3h | 3h | 16 | 372 | 5 | 36 |
| 4h | 4h | 12 | 314 | 7 | 37 |
| 6h | 6h | 8 | 259 | 17 | 42 |
| 8h | 8h | 6 | 222 | 22 | 45 |
| 12h | 12h | 4 | 140 | 24 | 39 |
| 24h | 24h | 2 | 102 | 39 | 63 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes +4% time, storage-heavy takes +83% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 5h 44m, against 1h 15m for the best (good player) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 15m for the good player | yes |
| A player who looks in three times a day can go to map 2 after 3 to 5 days | 41h 01m | **no** |
| That takes 8 to 12 runs | 5 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 5h 59m, with 20 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 50% when early, 12% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 1h on average | yes |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 94 s | yes |
| The first hour is active: never 5 minutes without a purchase | 94 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 73, 68, 54, 120, 13 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 12 of 50 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 1 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 74.5M | yes |
