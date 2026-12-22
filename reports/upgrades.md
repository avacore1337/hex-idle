# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 45% (41 of 91 min) | 33% (133 of 396 min) | 16% (77 of 480 min) |
| 3 | Cleared meadows | 3 | 61 | 9% (1 of 15 min) | -13% (-16 of 116 min) | -18% (-29 of 160 min) |
| 4 | Farmhands | 1 | 2 | 0% (0 of 48 min) | 1% (2 of 259 min) | -1% (-3 of 401 min) |
| 4 | Pit props | 1 | 2 | 0% (0 of 46 min) | -1% (-1 of 262 min) | -7% (-26 of 391 min) |
| 4 | Land rights | 1 | 2 | 10% (4 of 44 min) | -1% (-1 of 264 min) | -0% (-0 of 399 min) |
| 4 | Lumber mill | 1 | 2 | 15% (6 of 40 min) | 14% (36 of 248 min) | 3% (10 of 381 min) |
| 4 | Sharper axes | 1 | 1 | 20% (10 of 50 min) | 6% (16 of 264 min) | 5% (22 of 403 min) |
| 4 | Mountain quarries | 2 | 23 | 0% (0 of 19 min) | 0% (0 of 133 min) | 0% (0 of 307 min) |
| 4 | Tree planting | 3 | 61 | 13% (2 of 15 min) | -24% (-28 of 116 min) | -29% (-47 of 160 min) |
| 5 | Apprentices | 1 | 2 | 0% (0 of 40 min) | -0% (-1 of 248 min) | -3% (-12 of 381 min) |
| 5 | Carpenters | 1 | 2 | 1% (0 of 51 min) | -1% (-3 of 263 min) | -0% (-1 of 406 min) |
| 5 | Volunteers | 1 | 1 | 0% (0 of 50 min) | 0% (0 of 264 min) | 8% (34 of 403 min) |
| 5 | Castle cellars | 1 | 2 | 0% (0 of 51 min) | -0% (-0 of 263 min) | 0% (0 of 406 min) |
| 5 | Better ploughs | 1 | 1 | 5% (2 of 50 min) | 2% (4 of 264 min) | 0% (2 of 403 min) |
| 5 | Stronger picks | 1 | 1 | 8% (4 of 50 min) | 1% (2 of 264 min) | 3% (12 of 403 min) |
| 5 | Better chisels | 1 | 1 | 11% (6 of 50 min) | 3% (9 of 264 min) | 4% (15 of 403 min) |
| 5 | Taller shelves | 1 | 1 | -0% (-0 of 50 min) | 0% (1 of 264 min) | -1% (-3 of 403 min) |
| 5 | Supplies | 1 | 1 | 13% (7 of 50 min) | -0% (-1 of 264 min) | 1% (4 of 403 min) |
| 5 | Windmill | 1 | 2 | -4% (-2 of 48 min) | 5% (13 of 259 min) | -20% (-79 of 401 min) |
| 5 | Toothed saws | 2 | 23 | 1% (0 of 19 min) | -0% (-1 of 133 min) | 20% (61 of 307 min) |
| 5 | Bellows | 2 | 23 | 9% (2 of 19 min) | -7% (-9 of 133 min) | -9% (-29 of 307 min) |
| 5 | Lookouts | 2 | 23 | 0% (0 of 19 min) | -5% (-6 of 133 min) | 34% (105 of 307 min) |
| 5 | Choirs | 2 | 23 | 0% (0 of 19 min) | 0% (0 of 133 min) | 0% (0 of 307 min) |
| 5 | Surveyors | 3 | 61 | 1% (0 of 15 min) | 1% (1 of 116 min) | 0% (1 of 160 min) |
| 5 | Village churches | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 116 min) | 0% (0 of 160 min) |
| 5 | Field stones | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 116 min) | 0% (0 of 160 min) |
| 5 | Mountain mines | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 116 min) | 0% (0 of 160 min) |
| 6 | Stonemasons | 1 | 2 | 0% (0 of 45 min) | 0% (0 of 255 min) | 0% (1 of 388 min) |
| 6 | Smelter | 1 | 2 | -40% (-18 of 46 min) | 3% (9 of 262 min) | -23% (-89 of 391 min) |
| 6 | Wider sails | 2 | 23 | 1% (0 of 19 min) | 3% (4 of 133 min) | 2% (6 of 307 min) |
| 6 | Hillside stores | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 116 min) | 0% (0 of 160 min) |
| 6 | Mountain forges | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 70 min) | 0% (0 of 94 min) |
| 7 | Gravel pits | 6 | 197 | 16% (2 of 15 min) | -1% (-0 of 79 min) | 38% (63 of 163 min) |
| 7 | Hedgerows | 6 | 197 | 0% (0 of 16 min) | 0% (0 of 87 min) | 0% (0 of 180 min) |
| 7 | Miners' lanterns | 6 | 191 | 3% (0 of 16 min) | 0% (0 of 87 min) | -3% (-5 of 186 min) |
| 7 | Iron wedges | 6 | 191 | 3% (0 of 16 min) | 9% (8 of 87 min) | 13% (23 of 186 min) |
| 7 | Seasoned foresters | 6 | 191 | -1% (-0 of 16 min) | 1% (1 of 87 min) | 3% (6 of 186 min) |
| 7 | Castle vaults | 8 | 299 | 0% (0 of 11 min) | -17% (-8 of 49 min) | -5% (-4 of 78 min) |
| 7 | Twin saws | 10 | 376 | 0% (0 of 15 min) | 3% (1 of 42 min) | -7% (-4 of 59 min) |
| 7 | Double bellows | 10 | 376 | -3% (-0 of 15 min) | -6% (-3 of 42 min) | -2% (-1 of 59 min) |
| 8 | Old foundations | 5 | 161 | -32% (-4 of 11 min) | -16% (-15 of 94 min) | -13% (-19 of 141 min) |
| 8 | Full holds | 6 | 191 | 22% (3 of 16 min) | 2% (2 of 87 min) | 3% (5 of 186 min) |
| 8 | Terraces | 6 | 197 | -13% (-2 of 16 min) | -6% (-5 of 87 min) | -13% (-23 of 179 min) |
| 8 | Sorted stacks | 6 | 191 | 0% (0 of 16 min) | 0% (0 of 87 min) | 0% (0 of 186 min) |
| 8 | Mossy boulders | 7 | 257 | 7% (1 of 11 min) | 34% (24 of 70 min) | 11% (10 of 94 min) |
| 8 | Forest caches | 7 | 257 | 0% (0 of 11 min) | -12% (-8 of 70 min) | -6% (-6 of 94 min) |
| 8 | Slope sawmills | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 70 min) | 0% (0 of 94 min) |
| 8 | Market | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 70 min) | 0% (0 of 94 min) |
| 8 | Hilltop chapels | 8 | 309 | 0% (0 of 11 min) | 0% (0 of 49 min) | 0% (0 of 78 min) |
| 8 | Master builders | 10 | 376 | 4% (1 of 15 min) | 13% (5 of 42 min) | -3% (-2 of 59 min) |
| 8 | Pilgrims | 10 | 376 | 0% (0 of 15 min) | 0% (0 of 42 min) | 0% (0 of 59 min) |
| 9 | Crop rotation | 6 | 191 | 0% (0 of 16 min) | 1% (1 of 87 min) | 4% (7 of 186 min) |
| 9 | Watermill | 6 | 197 | 0% (0 of 16 min) | 10% (9 of 87 min) | 19% (35 of 179 min) |
| 9 | Honest scales | 8 | 299 | 0% (0 of 11 min) | 0% (0 of 49 min) | 0% (0 of 78 min) |
| 9 | Bell towers | 15 | 580 | 0% (0 of 13 min) | 0% (0 of 27 min) | 0% (0 of 42 min) |
| 9 | Rich veins | 20 | 800 | 17% (2 of 12 min) | 6% (1 of 22 min) | 4% (1 of 30 min) |
| 9 | Deep quarries | 20 | 800 | 0% (0 of 12 min) | 4% (1 of 22 min) | -5% (-1 of 30 min) |
| 10 | Millraces | 10 | 376 | 0% (0 of 15 min) | 3% (1 of 42 min) | 5% (3 of 59 min) |
| 10 | Deep cellars | 20 | 800 | 0% (0 of 12 min) | 0% (0 of 22 min) | -22% (-7 of 30 min) |
| 10 | Great forests | 20 | 800 | 0% (0 of 12 min) | -1% (-0 of 22 min) | -1% (-0 of 30 min) |
| 10 | Miners' guild | 25 | 1040 | 0% (0 of 10 min) | -10% (-2 of 21 min) | -7% (-2 of 34 min) |
| 10 | Masons' guild | 25 | 1040 | 0% (0 of 10 min) | -25% (-5 of 21 min) | -38% (-13 of 34 min) |
| 10 | Blast furnaces | 30 | 1290 | 0% (0 of 9 min) | -10% (-2 of 21 min) | -5% (-2 of 34 min) |
| 10 | Sea chart | 40 | 1560 | 0% (0 of 9 min) | 0% (0 of 17 min) | 0% (0 of 28 min) |
| 10 | Cathedrals | 60 | 2275 | 0% (0 of 8 min) | 0% (0 of 13 min) | 7% (2 of 24 min) |
| 11 | Golden harvest | 20 | 800 | 0% (0 of 12 min) | 0% (0 of 22 min) | -1% (-0 of 30 min) |
| 11 | Foresters' guild | 25 | 1040 | 0% (0 of 10 min) | -3% (-1 of 21 min) | -6% (-2 of 34 min) |
| 11 | Grand vaults | 30 | 1290 | 4% (0 of 9 min) | 10% (2 of 21 min) | 12% (4 of 34 min) |
| 11 | Giant saws | 30 | 1290 | 4% (0 of 9 min) | -7% (-1 of 21 min) | -3% (-1 of 34 min) |
| 11 | Tower mills | 30 | 1290 | 0% (0 of 9 min) | -6% (-1 of 21 min) | -5% (-2 of 34 min) |
| 11 | Abbeys | 80 | 2685 | 0% (0 of 7 min) | 0% (0 of 12 min) | 0% (0 of 21 min) |
| 12 | Farmers' guild | 25 | 1040 | 0% (0 of 10 min) | -4% (-1 of 21 min) | -7% (-2 of 34 min) |
