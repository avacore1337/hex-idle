# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## From the first run to winning

These players sail when relics come in more slowly than before, and buy the cheapest upgrades until they can save for the Sea chart. Each run is its length and its relics.

| Player | Wins after | Runs | The first runs |
|---|---|---|---|
| always there | 23h 25m | 29 | 1h 10m: 4, 42 min: 4, 1h 17m: 5, 1h 25m: 6, 53 min: 7, 1h 13m: 8, 1h 11m: 10, 1h 05m: 9, 56 min: 11, 52 min: 10, 47 min: 11, 47 min: 11 |
| three visits a day | 180h 01m | 17 | 12h 01m: 7, 5h 04m: 4, 8h 10m: 5, 15h 46m: 9, 8h: 12, 11h: 14, 5h: 9, 8h: 12, 11h: 21, 5h: 17, 8h: 20, 11h 14m: 21 |

## One long run, without sailing

| Bot | 4 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 1h | 4 | 10 | 30 | 68 | 52 | 5 | 144 |
| good player | 1h 08m | 3 | 10 | 27 | 57 | 50 | 5 | 154 |
| storage-heavy | 2h 03m | 3 | 8 | 23 | 55 | 43 | 5 | 97 |
| casual | 12h 01m | 3 | 3 | 3 | 31 | 33 | 5 | 154 |
| careless 1 | 5h 59m | 0 | 1 | 7 | 31 | 49 | 5 | 7 |
| careless 2 | 8h 17m | 0 | 3 | 4 | 26 | 48 | 5 | 17 |
| careless 3 | 4h 13m | 0 | 1 | 11 | 37 | 47 | 5 | 9 |
| careless 4 | 9h 49m | 0 | 0 | 4 | 30 | 47 | 5 | 10 |
| careless 5 | 5h 09m | 0 | 1 | 13 | 38 | 50 | 5 | 14 |
| wins, always there | 1h 08m | 3 | - | - | 10 | 34 | 3 | 6265 |
| wins, three visits a day | 12h 01m | 3 | 3 | 3 | 38 | 30 | 4 | 1925 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then pick things at random, every other time something that gives relics, and save up to 10 minutes for each.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s | Food/s |
|---|---|---|---|---|---|---|---|
| 1h | 0 | 3 | 0 | 69.3 | 69.3 | 15.8 | 36.3 |
| 2h | 2 | 3 | 0 | 124.2 | 124.2 | 34.2 | 36.4 |
| 4h | 2 | 5 | 3 | 183.6 | 183.6 | 47.9 | 48.9 |
| 8h | 3 | 10 | 13 | 231.0 | 231.0 | 67.2 | 64.6 |
| 12h | 3 | 10 | 14 | 265.5 | 262.5 | 70.0 | 78.5 |
| 24h | 3 | 10 | 29 | 327.0 | 327.0 | 44.8 | 68.5 |
| 48h | 3 | 10 | 44 | 382.5 | 261.7 | 67.1 | 69.2 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 4 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 1h | 68 | 0 of 52 tiles |
| storage ×0.5 | 1h 06m | 57 | 4 of 52 tiles |
| good player | 1h 08m | 57 | 4 of 50 tiles |
| storage ×2 | 1h 15m | 58 | 4 of 50 tiles |
| storage ×4 | 1h 29m | 57 | 5 of 48 tiles |
| storage-heavy | 2h 03m | 55 | 5 of 43 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 38 min | 75 | 1269 | 4 | 31 |
| 1h | 1h 02m | 46 | 802 | 4 | 46 |
| 2h | 2h | 23 | 492 | 4 | 43 |
| 3h | 3h | 15 | 406 | 9 | 50 |
| 4h | 4h | 11 | 333 | 10 | 50 |
| 6h | 6h | 8 | 296 | 21 | 59 |
| 8h | 8h | 6 | 257 | 25 | 61 |
| 12h | 12h | 4 | 162 | 27 | 55 |
| 24h | 24h | 2 | 108 | 42 | 66 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes -12% time, storage-heavy takes +81% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 4 relics within 4× the best time | 5h 59m, against 1h for the best (production-heavy) | **no** |
| The first reset is possible after 60 to 120 minutes | 1h 08m for the good player | yes |
| A player who looks in three times a day wins after 4 to 7 days | 180h 01m | **no** |
| That takes 12 to 14 runs | 17 runs | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 5h 45m, with 24 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 27% when early, 13% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 38 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 109 s | yes |
| The first hour is active: never 5 minutes without a purchase | 138 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 31, 4, 19, 33, 21 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 12 of 50 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 2 are new | **no** |
| No amount can exceed 1e12 units | the most in store was 122.2M | yes |
