# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 45% (43 of 95 min) | 32% (128 of 395 min) | 14% (67 of 480 min) |
| 3 | Cleared meadows | 3 | 61 | 4% (1 of 15 min) | 3% (4 of 121 min) | -2% (-3 of 168 min) |
| 4 | Farmhands | 1 | 2 | 0% (0 of 51 min) | 0% (0 of 264 min) | 1% (3 of 412 min) |
| 4 | Pit props | 1 | 2 | 0% (0 of 50 min) | -2% (-6 of 263 min) | -6% (-24 of 403 min) |
| 4 | Land rights | 1 | 2 | 6% (3 of 46 min) | -1% (-3 of 271 min) | 5% (21 of 420 min) |
| 4 | Lumber mill | 1 | 2 | 18% (8 of 43 min) | 16% (41 of 256 min) | 1% (2 of 389 min) |
| 4 | Sharper axes | 1 | 1 | 17% (9 of 52 min) | 4% (11 of 267 min) | 6% (24 of 413 min) |
| 4 | Mountain quarries | 2 | 23 | 0% (0 of 19 min) | 0% (0 of 138 min) | 0% (0 of 323 min) |
| 4 | Tree planting | 3 | 61 | 18% (3 of 15 min) | -10% (-12 of 121 min) | -18% (-30 of 168 min) |
| 5 | Apprentices | 1 | 2 | 2% (1 of 43 min) | -0% (-0 of 256 min) | -9% (-35 of 389 min) |
| 5 | Carpenters | 1 | 2 | -3% (-2 of 52 min) | 0% (1 of 274 min) | -2% (-8 of 412 min) |
| 5 | Volunteers | 1 | 1 | 0% (0 of 52 min) | 0% (0 of 267 min) | 7% (30 of 413 min) |
| 5 | Castle cellars | 1 | 2 | 0% (0 of 52 min) | -0% (-0 of 274 min) | 0% (0 of 412 min) |
| 5 | Better ploughs | 1 | 1 | 2% (1 of 52 min) | 1% (3 of 267 min) | 0% (0 of 413 min) |
| 5 | Stronger picks | 1 | 1 | 5% (3 of 52 min) | 1% (4 of 267 min) | 2% (9 of 413 min) |
| 5 | Better chisels | 1 | 1 | 8% (4 of 52 min) | 2% (6 of 267 min) | 5% (19 of 413 min) |
| 5 | Taller shelves | 1 | 1 | 0% (0 of 52 min) | -3% (-7 of 267 min) | 0% (1 of 413 min) |
| 5 | Supplies | 1 | 1 | 13% (7 of 52 min) | -2% (-4 of 267 min) | -2% (-7 of 413 min) |
| 5 | Windmill | 1 | 2 | -5% (-3 of 51 min) | 3% (8 of 264 min) | -16% (-68 of 412 min) |
| 5 | Toothed saws | 2 | 23 | 0% (0 of 19 min) | -2% (-3 of 138 min) | 0% (0 of 323 min) |
| 5 | Bellows | 2 | 23 | 2% (0 of 19 min) | -6% (-9 of 138 min) | -5% (-15 of 323 min) |
| 5 | Lookouts | 2 | 23 | 0% (0 of 19 min) | -1% (-2 of 138 min) | 37% (119 of 323 min) |
| 5 | Choirs | 2 | 23 | 0% (0 of 19 min) | 0% (0 of 138 min) | 0% (0 of 323 min) |
| 5 | Surveyors | 3 | 61 | 4% (1 of 15 min) | 4% (5 of 121 min) | 4% (7 of 168 min) |
| 5 | Village churches | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 121 min) | 0% (0 of 168 min) |
| 5 | Field stones | 3 | 61 | 0% (0 of 15 min) | -2% (-3 of 121 min) | -5% (-8 of 168 min) |
| 5 | Mountain mines | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 121 min) | 0% (0 of 168 min) |
| 6 | Stonemasons | 1 | 2 | 7% (3 of 48 min) | -4% (-9 of 261 min) | -1% (-5 of 393 min) |
| 6 | Smelter | 1 | 2 | -37% (-18 of 50 min) | -0% (-0 of 263 min) | -19% (-77 of 403 min) |
| 6 | Wider sails | 2 | 23 | 0% (0 of 19 min) | 3% (4 of 138 min) | -1% (-2 of 323 min) |
| 6 | Hillside stores | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 121 min) | 0% (0 of 168 min) |
| 6 | Mountain forges | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 72 min) | 0% (0 of 94 min) |
| 7 | Gravel pits | 6 | 197 | 9% (1 of 13 min) | 12% (11 of 87 min) | 4% (4 of 116 min) |
| 7 | Hedgerows | 6 | 197 | 0% (0 of 14 min) | 0% (0 of 94 min) | 0% (0 of 146 min) |
| 7 | Miners' lanterns | 6 | 191 | 6% (1 of 14 min) | 1% (1 of 95 min) | 1% (1 of 147 min) |
| 7 | Iron wedges | 6 | 191 | 6% (1 of 14 min) | 9% (8 of 95 min) | 21% (31 of 147 min) |
| 7 | Seasoned foresters | 6 | 191 | 1% (0 of 14 min) | 1% (1 of 95 min) | 0% (1 of 147 min) |
| 7 | Castle vaults | 8 | 299 | -2% (-0 of 10 min) | 1% (0 of 47 min) | 0% (0 of 63 min) |
| 7 | Twin saws | 10 | 376 | 1% (0 of 15 min) | 7% (3 of 51 min) | -36% (-26 of 71 min) |
| 7 | Double bellows | 10 | 376 | 0% (0 of 15 min) | 7% (3 of 51 min) | 4% (3 of 71 min) |
| 8 | Old foundations | 5 | 161 | -50% (-5 of 10 min) | -30% (-22 of 71 min) | -63% (-72 of 115 min) |
| 8 | Full holds | 6 | 191 | 14% (2 of 14 min) | 2% (2 of 95 min) | 1% (2 of 147 min) |
| 8 | Terraces | 6 | 197 | 0% (0 of 14 min) | -1% (-1 of 94 min) | -44% (-64 of 146 min) |
| 8 | Sorted stacks | 6 | 191 | 3% (0 of 14 min) | 0% (0 of 95 min) | 13% (19 of 147 min) |
| 8 | Mossy boulders | 7 | 257 | 4% (0 of 11 min) | 27% (20 of 72 min) | 16% (15 of 94 min) |
| 8 | Forest caches | 7 | 257 | 2% (0 of 11 min) | 10% (7 of 72 min) | 3% (3 of 94 min) |
| 8 | Slope sawmills | 7 | 257 | 0% (0 of 11 min) | 2% (1 of 72 min) | 0% (0 of 94 min) |
| 8 | Market | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 72 min) | 0% (0 of 94 min) |
| 8 | Hilltop chapels | 8 | 309 | 0% (0 of 10 min) | 0% (0 of 47 min) | 0% (0 of 63 min) |
| 8 | Master builders | 10 | 376 | 1% (0 of 15 min) | 18% (9 of 51 min) | 0% (0 of 71 min) |
| 8 | Pilgrims | 10 | 376 | 0% (0 of 15 min) | 0% (0 of 51 min) | 0% (0 of 71 min) |
| 9 | Crop rotation | 6 | 191 | 0% (0 of 14 min) | 1% (1 of 95 min) | 0% (0 of 147 min) |
| 9 | Watermill | 6 | 197 | 0% (0 of 14 min) | 40% (38 of 94 min) | 47% (69 of 146 min) |
| 9 | Honest scales | 8 | 299 | 0% (0 of 10 min) | 0% (0 of 47 min) | 0% (0 of 63 min) |
| 9 | Bell towers | 15 | 580 | 0% (0 of 13 min) | 0% (0 of 27 min) | 6% (2 of 42 min) |
| 9 | Rich veins | 20 | 800 | 17% (2 of 12 min) | 7% (2 of 22 min) | 5% (2 of 30 min) |
| 9 | Deep quarries | 20 | 800 | 0% (0 of 12 min) | 3% (1 of 22 min) | -1% (-0 of 30 min) |
| 10 | Millraces | 10 | 376 | 0% (0 of 15 min) | 3% (2 of 51 min) | 6% (4 of 71 min) |
| 10 | Deep cellars | 20 | 800 | 0% (0 of 12 min) | -3% (-1 of 22 min) | -2% (-1 of 30 min) |
| 10 | Great forests | 20 | 800 | 0% (0 of 12 min) | -13% (-3 of 22 min) | -14% (-4 of 30 min) |
| 10 | Miners' guild | 25 | 1040 | 8% (1 of 10 min) | -11% (-2 of 20 min) | -13% (-5 of 38 min) |
| 10 | Masons' guild | 25 | 1040 | 0% (0 of 10 min) | -19% (-4 of 20 min) | -13% (-5 of 38 min) |
| 10 | Blast furnaces | 30 | 1290 | 0% (0 of 9 min) | -2% (-0 of 20 min) | -3% (-1 of 33 min) |
| 10 | Sea chart | 40 | 1560 | 0% (0 of 8 min) | 0% (0 of 17 min) | 0% (0 of 28 min) |
| 10 | Cathedrals | 60 | 2604 | 0% (0 of 7 min) | 0% (0 of 15 min) | 9% (2 of 24 min) |
| 11 | Golden harvest | 20 | 800 | 0% (0 of 12 min) | -3% (-1 of 22 min) | -5% (-2 of 30 min) |
| 11 | Foresters' guild | 25 | 1040 | 0% (0 of 10 min) | 4% (1 of 20 min) | 26% (10 of 38 min) |
| 11 | Grand vaults | 30 | 1290 | 2% (0 of 9 min) | -4% (-1 of 20 min) | -4% (-1 of 33 min) |
| 11 | Giant saws | 30 | 1290 | 0% (0 of 9 min) | -1% (-0 of 20 min) | -1% (-0 of 33 min) |
| 11 | Tower mills | 30 | 1290 | 0% (0 of 9 min) | 2% (0 of 20 min) | 1% (0 of 33 min) |
| 11 | Abbeys | 80 | 3144 | 0% (0 of 6 min) | 0% (0 of 14 min) | 0% (0 of 20 min) |
| 12 | Fishing docks | 10 | 429 | 0% (0 of 15 min) | 0% (0 of 51 min) | 0% (0 of 71 min) |
| 12 | Farmers' guild | 25 | 1040 | 0% (0 of 10 min) | 9% (2 of 20 min) | 25% (10 of 38 min) |
| 13 | Gold pans | 5 | 212 | 0% (0 of 12 min) | 0% (0 of 91 min) | 0% (0 of 189 min) |
| 13 | Deep shafts | 10 | 429 | 0% (0 of 15 min) | 0% (0 of 51 min) | 0% (0 of 71 min) |
| 13 | Treasure chambers | 25 | 1179 | 0% (0 of 9 min) | -2% (-0 of 18 min) | 0% (0 of 36 min) |
| 14 | Royal charter | 20 | 919 | 8% (1 of 12 min) | 5% (1 of 22 min) | -7% (-2 of 30 min) |
| 14 | Prospectors | 40 | 1804 | 0% (0 of 8 min) | -1% (-0 of 17 min) | -2% (-1 of 28 min) |
