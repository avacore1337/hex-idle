# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 45% (41 of 91 min) | 33% (133 of 396 min) | 16% (77 of 480 min) |
| 3 | Cleared meadows | 3 | 61 | 5% (1 of 15 min) | 1% (1 of 117 min) | -5% (-8 of 161 min) |
| 4 | Farmhands | 1 | 2 | 1% (0 of 48 min) | 0% (1 of 259 min) | -0% (-1 of 401 min) |
| 4 | Pit props | 1 | 2 | 0% (0 of 46 min) | -1% (-2 of 262 min) | -5% (-20 of 391 min) |
| 4 | Land rights | 1 | 2 | 10% (4 of 44 min) | -1% (-1 of 264 min) | -0% (-0 of 399 min) |
| 4 | Lumber mill | 1 | 2 | 15% (6 of 40 min) | 14% (36 of 248 min) | 3% (10 of 381 min) |
| 4 | Sharper axes | 1 | 1 | 20% (10 of 50 min) | 6% (16 of 264 min) | 5% (22 of 403 min) |
| 4 | Mountain quarries | 2 | 23 | 0% (0 of 18 min) | 0% (0 of 132 min) | 0% (0 of 312 min) |
| 4 | Tree planting | 3 | 61 | 16% (2 of 15 min) | -17% (-20 of 117 min) | -21% (-34 of 161 min) |
| 5 | Apprentices | 1 | 2 | 1% (1 of 40 min) | 0% (1 of 248 min) | -11% (-41 of 381 min) |
| 5 | Carpenters | 1 | 2 | 2% (1 of 51 min) | -1% (-4 of 263 min) | 1% (3 of 406 min) |
| 5 | Volunteers | 1 | 1 | 0% (0 of 50 min) | 0% (0 of 264 min) | 8% (34 of 403 min) |
| 5 | Castle cellars | 1 | 2 | 0% (0 of 51 min) | -0% (-0 of 263 min) | 0% (0 of 406 min) |
| 5 | Better ploughs | 1 | 1 | 5% (2 of 50 min) | 2% (4 of 264 min) | 0% (2 of 403 min) |
| 5 | Stronger picks | 1 | 1 | 8% (4 of 50 min) | 1% (2 of 264 min) | 3% (12 of 403 min) |
| 5 | Better chisels | 1 | 1 | 11% (6 of 50 min) | 3% (9 of 264 min) | 4% (15 of 403 min) |
| 5 | Taller shelves | 1 | 1 | -0% (-0 of 50 min) | 0% (1 of 264 min) | -1% (-3 of 403 min) |
| 5 | Supplies | 1 | 1 | 13% (7 of 50 min) | -0% (-1 of 264 min) | 1% (4 of 403 min) |
| 5 | Windmill | 1 | 2 | -4% (-2 of 48 min) | 5% (13 of 259 min) | -20% (-79 of 401 min) |
| 5 | Toothed saws | 2 | 23 | -1% (-0 of 18 min) | -7% (-9 of 132 min) | -1% (-3 of 312 min) |
| 5 | Bellows | 2 | 23 | 3% (1 of 18 min) | -8% (-10 of 132 min) | -2% (-6 of 312 min) |
| 5 | Lookouts | 2 | 23 | 0% (0 of 18 min) | -5% (-6 of 132 min) | 36% (113 of 312 min) |
| 5 | Choirs | 2 | 23 | 0% (0 of 18 min) | 0% (0 of 132 min) | 0% (0 of 312 min) |
| 5 | Surveyors | 3 | 61 | 4% (1 of 15 min) | 2% (3 of 117 min) | 3% (5 of 161 min) |
| 5 | Village churches | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 117 min) | 0% (0 of 161 min) |
| 5 | Field stones | 3 | 61 | 0% (0 of 15 min) | -3% (-4 of 117 min) | -7% (-12 of 161 min) |
| 5 | Mountain mines | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 117 min) | 0% (0 of 161 min) |
| 6 | Stonemasons | 1 | 2 | 0% (0 of 45 min) | -1% (-3 of 255 min) | -2% (-10 of 388 min) |
| 6 | Smelter | 1 | 2 | -40% (-18 of 46 min) | 3% (9 of 262 min) | -23% (-89 of 391 min) |
| 6 | Wider sails | 2 | 23 | 0% (0 of 18 min) | 5% (6 of 132 min) | 4% (12 of 312 min) |
| 6 | Hillside stores | 3 | 61 | 0% (0 of 15 min) | 0% (0 of 117 min) | 0% (0 of 161 min) |
| 6 | Mountain forges | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 65 min) | 0% (0 of 86 min) |
| 7 | Gravel pits | 6 | 197 | 10% (1 of 13 min) | 9% (8 of 82 min) | 3% (3 of 113 min) |
| 7 | Hedgerows | 6 | 197 | 0% (0 of 14 min) | 0% (0 of 89 min) | 0% (0 of 127 min) |
| 7 | Miners' lanterns | 6 | 191 | 6% (1 of 14 min) | 1% (1 of 90 min) | 1% (1 of 125 min) |
| 7 | Iron wedges | 6 | 191 | 4% (1 of 14 min) | 8% (7 of 90 min) | 10% (13 of 125 min) |
| 7 | Seasoned foresters | 6 | 191 | 0% (0 of 14 min) | 1% (1 of 90 min) | -1% (-2 of 125 min) |
| 7 | Castle vaults | 8 | 299 | -6% (-1 of 10 min) | -1% (-1 of 45 min) | -11% (-6 of 58 min) |
| 7 | Twin saws | 10 | 376 | 0% (0 of 14 min) | 7% (3 of 47 min) | -58% (-39 of 66 min) |
| 7 | Double bellows | 10 | 376 | 0% (0 of 14 min) | -0% (-0 of 47 min) | -4% (-3 of 66 min) |
| 8 | Old foundations | 5 | 161 | -48% (-5 of 10 min) | -33% (-22 of 68 min) | -68% (-75 of 110 min) |
| 8 | Full holds | 6 | 191 | 14% (2 of 14 min) | 0% (0 of 90 min) | 1% (1 of 125 min) |
| 8 | Terraces | 6 | 197 | 0% (0 of 14 min) | -4% (-4 of 89 min) | -51% (-64 of 125 min) |
| 8 | Sorted stacks | 6 | 191 | 0% (0 of 14 min) | 0% (0 of 90 min) | 0% (0 of 125 min) |
| 8 | Mossy boulders | 7 | 257 | 7% (1 of 11 min) | 24% (15 of 65 min) | 19% (16 of 86 min) |
| 8 | Forest caches | 7 | 257 | 0% (0 of 11 min) | -12% (-8 of 65 min) | -10% (-8 of 86 min) |
| 8 | Slope sawmills | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 65 min) | -3% (-2 of 86 min) |
| 8 | Market | 7 | 257 | 0% (0 of 11 min) | 0% (0 of 65 min) | 0% (0 of 86 min) |
| 8 | Hilltop chapels | 8 | 309 | 0% (0 of 10 min) | 0% (0 of 45 min) | 0% (0 of 58 min) |
| 8 | Master builders | 10 | 376 | -3% (-0 of 14 min) | 17% (8 of 47 min) | 5% (3 of 66 min) |
| 8 | Pilgrims | 10 | 376 | 0% (0 of 14 min) | 0% (0 of 47 min) | 0% (0 of 66 min) |
| 9 | Crop rotation | 6 | 191 | 0% (0 of 14 min) | 1% (1 of 90 min) | 0% (0 of 125 min) |
| 9 | Watermill | 6 | 197 | 0% (0 of 14 min) | 42% (37 of 89 min) | 39% (49 of 125 min) |
| 9 | Honest scales | 8 | 299 | 0% (0 of 10 min) | 0% (0 of 45 min) | 0% (0 of 58 min) |
| 9 | Bell towers | 15 | 580 | 0% (0 of 13 min) | 0% (0 of 24 min) | 0% (0 of 32 min) |
| 9 | Rich veins | 20 | 800 | 17% (2 of 12 min) | 6% (1 of 22 min) | 6% (2 of 31 min) |
| 9 | Deep quarries | 20 | 800 | 0% (0 of 12 min) | 4% (1 of 22 min) | -8% (-2 of 31 min) |
| 10 | Millraces | 10 | 376 | 0% (0 of 14 min) | 5% (2 of 47 min) | 7% (5 of 66 min) |
| 10 | Deep cellars | 20 | 800 | 0% (0 of 12 min) | 3% (1 of 22 min) | 4% (1 of 31 min) |
| 10 | Great forests | 20 | 800 | 0% (0 of 12 min) | -10% (-2 of 22 min) | -13% (-4 of 31 min) |
| 10 | Miners' guild | 25 | 1040 | 6% (1 of 10 min) | -1% (-0 of 21 min) | -14% (-5 of 33 min) |
| 10 | Masons' guild | 25 | 1040 | 0% (0 of 10 min) | -21% (-4 of 21 min) | -33% (-11 of 33 min) |
| 10 | Blast furnaces | 30 | 1290 | 0% (0 of 9 min) | -6% (-1 of 21 min) | -7% (-3 of 35 min) |
| 10 | Sea chart | 40 | 1560 | 0% (0 of 8 min) | 0% (0 of 17 min) | 0% (0 of 28 min) |
| 10 | Cathedrals | 60 | 2275 | 0% (0 of 8 min) | 0% (0 of 17 min) | 8% (2 of 26 min) |
| 11 | Golden harvest | 20 | 800 | 0% (0 of 12 min) | 0% (0 of 22 min) | 1% (0 of 31 min) |
| 11 | Foresters' guild | 25 | 1040 | 0% (0 of 10 min) | -1% (-0 of 21 min) | -9% (-3 of 33 min) |
| 11 | Grand vaults | 30 | 1290 | 0% (0 of 9 min) | -1% (-0 of 21 min) | 3% (1 of 35 min) |
| 11 | Giant saws | 30 | 1290 | 0% (0 of 9 min) | -1% (-0 of 21 min) | 2% (1 of 35 min) |
| 11 | Tower mills | 30 | 1290 | 0% (0 of 9 min) | -2% (-0 of 21 min) | 6% (2 of 35 min) |
| 11 | Abbeys | 80 | 2685 | 0% (0 of 7 min) | 0% (0 of 15 min) | 0% (0 of 22 min) |
| 12 | Fishing docks | 10 and 300 gold | 429 | 0% (0 of 14 min) | 0% (0 of 47 min) | 0% (0 of 66 min) |
| 12 | Farmers' guild | 25 | 1040 | 0% (0 of 10 min) | 16% (3 of 21 min) | 20% (7 of 33 min) |
| 13 | Gold pans | 5 and 200 gold | 212 | 0% (0 of 12 min) | 0% (0 of 88 min) | 0% (0 of 183 min) |
| 13 | Deep shafts | 10 and 500 gold | 429 | 0% (0 of 14 min) | 0% (0 of 47 min) | 0% (0 of 66 min) |
| 13 | Treasure chambers | 25 and 2000 gold | 1179 | 0% (0 of 9 min) | 5% (1 of 20 min) | -12% (-4 of 32 min) |
| 14 | Royal charter | 20 and 1000 gold | 919 | 8% (1 of 12 min) | 3% (1 of 22 min) | -16% (-5 of 31 min) |
| 14 | Prospectors | 40 and 5000 gold | 1804 | 0% (0 of 8 min) | 1% (0 of 16 min) | 1% (0 of 27 min) |
