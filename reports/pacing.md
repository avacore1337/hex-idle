# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## One long run, without sailing

| Bot | 5 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 23 min | 9 | 18 | 73 | 170 | 44 | 4 | 350 |
| good player | 22 min | 9 | 14 | 58 | 164 | 41 | 4 | 330 |
| storage-heavy | 1h 17m | 2 | 10 | 34 | 117 | 32 | 4 | 118 |
| casual | 22 min | 9 | 9 | 9 | 90 | 28 | 4 | 330 |
| careless 1 | 13h 47m | 0 | 2 | 2 | 5 | 41 | 3 | 152 |
| careless 2 | never | 0 | 0 | 3 | 3 | 42 | 3 | 174 |
| careless 3 | 1h 28m | 2 | 5 | 5 | 9 | 42 | 3 | 160 |
| careless 4 | 1h 41m | 2 | 5 | 5 | 7 | 46 | 4 | 159 |
| careless 5 | 1h 28m | 2 | 9 | 9 | 11 | 44 | 4 | 168 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then buy at random.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s |
|---|---|---|---|---|---|---|
| 1h | 3 | 6 | 0 | 91.2 | 94.7 | 36.5 |
| 2h | 3 | 6 | 0 | 144.0 | 121.6 | 45.6 |
| 4h | 3 | 6 | 5 | 206.4 | 144.2 | 60.5 |
| 8h | 5 | 14 | 27 | 284.9 | 177.4 | 72.9 |
| 12h | 5 | 14 | 39 | 298.4 | 199.1 | 79.4 |
| 24h | 5 | 14 | 79 | 311.9 | 218.0 | 95.0 |
| 48h | 5 | 14 | 145 | 372.6 | 250.2 | 101.0 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 5 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 23 min | 170 | 0 of 44 tiles |
| storage ×0.5 | 20 min | 170 | 4 of 42 tiles |
| good player | 22 min | 164 | 4 of 41 tiles |
| storage ×2 | 26 min | 149 | 3 of 39 tiles |
| storage ×4 | 35 min | 130 | 3 of 37 tiles |
| storage-heavy | 1h 17m | 117 | 3 of 32 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 40 min | 70 | 1323 | 9 | 21 |
| 1h | 1h | 47 | 1306 | 9 | 50 |
| 2h | 2h | 24 | 1196 | 9 | 81 |
| 3h | 3h | 16 | 1061 | 10 | 103 |
| 4h | 4h | 12 | 970 | 14 | 122 |
| 6h | 6h | 8 | 759 | 31 | 137 |
| 8h | 8h | 6 | 660 | 46 | 162 |
| 12h | 12h | 4 | 504 | 58 | 188 |
| 24h | 24h | 2 | 282 | 98 | 184 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes +5% time, storage-heavy takes +250% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 5 relics within 4× the best time | 1h 41m, against 20 min for the best (storage ×0.5) | **no** |
| The first reset is possible after 60 to 120 minutes | 22 min for the good player | **no** |
| The best first reset comes after 60 to 120 minutes and gives 3 to 9 relics | most relics per hour at 23 min, with 9 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 72% when early, 15% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 40 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 225 s | **no** |
| The first hour is active: never 5 minutes without a purchase | 229 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 9, 35, 4, 29, 2 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 11 of 41 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 3 are new | yes |
| No amount can exceed 1e12 units | the most in store was 89.8M | yes |
