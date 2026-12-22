# Pacing report

Written by `cargo run --release -p hex-sim -- report`; don't edit it. Bots played map 1 for 48h of game time each. They follow simple rules, so read this as direction, not proof.

## One long run, without sailing

| Bot | 5 relics after | Relics at 1h | 4h | 12h | End | Tiles | Core level | Purchases in the first hour |
|---|---|---|---|---|---|---|---|---|
| production-heavy | 24 min | 7 | 16 | 71 | 168 | 44 | 4 | 350 |
| good player | 23 min | 7 | 12 | 56 | 162 | 41 | 4 | 330 |
| storage-heavy | 1h 18m | 2 | 8 | 32 | 115 | 32 | 4 | 118 |
| casual | 23 min | 7 | 7 | 7 | 99 | 35 | 4 | 330 |
| careless 1 | never | 0 | 2 | 2 | 3 | 41 | 3 | 152 |
| careless 2 | never | 0 | 0 | 1 | 1 | 42 | 3 | 174 |
| careless 3 | 21h 44m | 2 | 3 | 3 | 7 | 42 | 3 | 160 |
| careless 4 | 30h 38m | 2 | 3 | 3 | 5 | 46 | 4 | 159 |
| careless 5 | 2h 22m | 2 | 7 | 7 | 9 | 44 | 4 | 168 |

The good player buys what grows the economy fastest, and relics once they cost less than 15% of the time played. The two heavy ones ignore storage, or value it 16 times as much. The casual one plays for an hour, then looks in three times a day. The careless ones build the tutorial's warehouse and then buy at random.

## Where the good player's relics come from

| After | Core | Ruins | Churches | Timber/s | Stone/s | Metal/s |
|---|---|---|---|---|---|---|
| 1h | 1 | 6 | 0 | 91.2 | 94.7 | 36.5 |
| 2h | 1 | 6 | 0 | 144.0 | 121.6 | 45.6 |
| 4h | 1 | 6 | 5 | 206.4 | 144.2 | 60.5 |
| 8h | 3 | 14 | 27 | 284.9 | 177.4 | 72.9 |
| 12h | 3 | 14 | 39 | 298.4 | 199.1 | 79.4 |
| 24h | 3 | 14 | 79 | 311.9 | 218.0 | 95.0 |
| 48h | 3 | 14 | 145 | 372.6 | 250.2 | 101.0 |

## Is storage worth it?

The same player, valuing storage more and more.

| Bot | 5 relics after | Relics at the end | Warehouses at the end |
|---|---|---|---|
| production-heavy | 24 min | 168 | 0 of 44 tiles |
| storage ×0.5 | 21 min | 168 | 4 of 42 tiles |
| good player | 23 min | 162 | 4 of 41 tiles |
| storage ×2 | 27 min | 147 | 3 of 39 tiles |
| storage ×4 | 35 min | 128 | 3 of 37 tiles |
| storage-heavy | 1h 18m | 115 | 3 of 32 tiles |

## When to sail

The good player sails again and again, and buys the cheapest upgrades in between. Total over 48h.

| Planned run | Real average | Runs | Relics in all | First run | Last run |
|---|---|---|---|---|---|
| 30 min | 30 min | 96 | 1098 | 7 | 19 |
| 1h | 1h | 48 | 574 | 7 | 22 |
| 2h | 2h | 24 | 419 | 7 | 33 |
| 3h | 3h | 16 | 682 | 8 | 80 |
| 4h | 4h | 12 | 667 | 12 | 91 |
| 6h | 6h | 8 | 564 | 29 | 111 |
| 8h | 8h | 6 | 519 | 44 | 113 |
| 12h | 12h | 4 | 380 | 56 | 127 |
| 24h | 24h | 2 | 261 | 96 | 165 |

## Targets from `DESIGN.md`

| Target | Measured | Met |
|---|---|---|
| Mixed play is at least 15% faster than production-heavy and storage-heavy play | production-heavy takes +4% time, storage-heavy takes +239% time | **no** |
| Neither extreme gets stuck | neither did | yes |
| A careless player gets 5 relics within 4× the best time | 30h 38m, against 21 min for the best (storage ×0.5) | **no** |
| A first run gives 5 relics after 2 to 4 hours | 23 min for the good player | **no** |
| The best first reset comes after 2 to 4 hours and gives 5 to 8 relics | most relics per hour at 23 min, with 7 relics | **no** |
| Missing the best reset time by 20% costs less than 10% | 63% when early, 15% when late | **no** |
| Over many runs, the best reset time stays above 1 hour | runs of 30 min on average | **no** |
| The longest wait for a purchase is under 3 minutes in the first 30 minutes | 225 s | **no** |
| The first hour is active: never 5 minutes without a purchase | 229 s | yes |
| A player who looks in three times a day always has something to buy | purchases per visit: 38, 63, 18, 41, 26 | yes |
| No building type fills more than half the tiles in the best runs | quarry, on 11 of 41 tiles | yes |
| At least three of the first eight claims in run 4 are not among those in run 1 | 4 are new | yes |
| No amount can exceed 1e12 units | the most in store was 89.8M | yes |
