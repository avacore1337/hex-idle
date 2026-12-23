# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to map 2

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Can go to map 2 after | Runs | The first runs |
|---|---|---|---|
| always there | 40h 35m | 14 | 1h 41m: 4, 2h 04m: 5, 3h 33m: 10, 1h 45m: 10, 2h 34m: 11, 2h 51m: 13, 2h 35m: 16, 2h 41m: 17, 3h 15m: 19, 4h 09m: 21, 3h 35m: 20, 3h 22m: 20 |
| three visits a day | 185h 14m | 13 | 12h 01m: 10, 5h 02m: 10, 7h 58m: 10, 11h: 15, 5h 02m: 15, 7h 59m: 15, 10h 59m: 16, 5h 19m: 17, 24h: 22, 24h: 22, 24h: 25, 42h 41m: 25 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h 21m | 2 | 7 | 26 | 66 | 52 | 5 | 146 |
| good player | 1h 21m | 1 | 5 | 21 | 65 | 49 | 5 | 138 |
| storage-heavy | 2h 39m | 0 | 4 | 16 | 43 | 40 | 5 | 42 |
| casual | 12h 01m | 1 | 1 | 1 | 60 | 47 | 5 | 138 |
| careless 1 | 6h 41m | 0 | 0 | 5 | 10 | 49 | 5 | 18 |
| careless 2 | 8h 12m | 0 | 1 | 9 | 26 | 49 | 5 | 12 |
| careless 3 | 35h 12m | 0 | 1 | 1 | 4 | 35 | 3 | 12 |
| careless 4 | 5h 11m | 0 | 1 | 4 | 24 | 49 | 5 | 15 |
| careless 5 | 4h 03m | 0 | 2 | 9 | 24 | 49 | 5 | 11 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 1 | 0 | 36.3 | 29.4 | 9.5 | 14.3 |
| 2h | 1 | 3 | 0 | 56.2 | 44.7 | 19.0 | 28.1 |
| 4h | 2 | 3 | 0 | 98.0 | 68.4 | 29.5 | 53.5 |
| 8h | 3 | 7 | 5 | 123.3 | 106.3 | 48.6 | 73.4 |
| 12h | 3 | 7 | 11 | 154.8 | 111.3 | 55.1 | 82.1 |
| 24h | 3 | 7 | 28 | 171.0 | 152.9 | 68.4 | 90.7 |
| 48h | 3 | 7 | 55 | 207.9 | 159.2 | 83.2 | 99.4 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h 21m | 66 | 0 of 52 tiles |
| storage ×0.5 | 1h 25m | 65 | 3 of 51 tiles |
| good player | 1h 21m | 65 | 3 of 49 tiles |
| storage ×2 | 1h 42m | 61 | 3 of 47 tiles |
| storage ×4 | 1h 47m | 56 | 3 of 45 tiles |
| storage-heavy | 2h 39m | 43 | 3 of 40 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 2h 47m | 17 | 281 | 4 | 23 |
| 1h | 2h 47m | 17 | 281 | 4 | 23 |
| 2h | 2h 52m | 16 | 258 | 4 | 23 |
| 3h | 3h 09m | 15 | 256 | 5 | 33 |
| 4h | 4h | 12 | 268 | 5 | 35 |
| 6h | 6h | 8 | 226 | 11 | 36 |
| 8h | 8h | 6 | 202 | 15 | 43 |
| 12h | 12h | 4 | 180 | 21 | 62 |
| 24h | 24h | 2 | 112 | 38 | 74 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes +0% time, storage-heavy takes +96% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 6h 41m, against 1h 21m for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 21m for the good player | yes |
| A player who looks in three times a day can go to map 2 after 3 to 5 days | 185h 14m | **no** |
| That takes 8 to 12 runs | 13 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 1h 21m, with 4 relics | yes |
| Missing the best reset time by 20% costs less than 10% | 68% when early, 16% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 2h 47m on average | yes |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 94 s | yes |
| The first hour is active: never 5 minutes without a purchase | 223 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 128, 85, 88, 50, 3 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 12 of 49 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 2 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 465.4M | yes |
