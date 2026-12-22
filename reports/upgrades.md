# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 8 players. Differences of a few percent can be chance. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 40 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 42% (10 of 23 min) | 30% (96 of 321 min) | 27% (116 of 428 min) |
| 2 | Volunteers | 1 | 1 | 0% (0 of 13 min) | -1% (-3 of 226 min) | 9% (27 of 312 min) |
| 2 | Stronger picks | 1 | 1 | 2% (0 of 13 min) | 1% (2 of 226 min) | 2% (6 of 312 min) |
| 2 | Better chisels | 1 | 1 | 12% (2 of 13 min) | 3% (7 of 226 min) | 10% (30 of 312 min) |
| 2 | Taller shelves | 1 | 1 | -4% (-0 of 13 min) | 1% (3 of 226 min) | -1% (-4 of 312 min) |
| 2 | Sharper axes | 1 | 1 | 3% (0 of 13 min) | 2% (5 of 226 min) | -1% (-3 of 312 min) |
| 2 | Supplies | 1 | 1 | 20% (3 of 13 min) | -1% (-2 of 226 min) | 1% (4 of 312 min) |
| 3 | Apprentices | 1 | 2 | -9% (-1 of 13 min) | -0% (-0 of 221 min) | -1% (-2 of 314 min) |
| 3 | Pit props | 1 | 2 | -11% (-1 of 13 min) | -1% (-2 of 224 min) | -3% (-9 of 306 min) |
| 3 | Stonemasons | 1 | 2 | 3% (0 of 12 min) | -1% (-3 of 219 min) | 1% (2 of 282 min) |
| 3 | Carpenters | 1 | 2 | -5% (-1 of 14 min) | -5% (-11 of 223 min) | -1% (-2 of 316 min) |
| 3 | Castle cellars | 1 | 2 | 2% (0 of 14 min) | 0% (0 of 223 min) | 0% (0 of 316 min) |
| 3 | Land rights | 1 | 2 | -4% (-0 of 11 min) | 3% (6 of 228 min) | 2% (5 of 308 min) |
| 3 | Lumber mill | 1 | 2 | -16% (-2 of 13 min) | 14% (32 of 221 min) | 2% (6 of 314 min) |
| 3 | Smelter | 1 | 2 | -16% (-2 of 13 min) | 9% (20 of 224 min) | -29% (-90 of 306 min) |
| 3 | Lookouts | 2 | 19 | 0% (0 of 9 min) | -1% (-1 of 125 min) | 27% (70 of 260 min) |
| 3 | Choirs | 2 | 19 | 0% (0 of 9 min) | 0% (0 of 125 min) | 0% (1 of 260 min) |
| 3 | Mountain quarries | 2 | 19 | 0% (0 of 9 min) | 0% (0 of 125 min) | 0% (0 of 260 min) |
| 3 | Village churches | 3 | 51 | 0% (0 of 8 min) | -2% (-2 of 113 min) | 3% (6 of 175 min) |
| 4 | Toothed saws | 2 | 19 | -3% (-0 of 9 min) | 2% (3 of 125 min) | 1% (2 of 260 min) |
| 4 | Bellows | 2 | 19 | 4% (0 of 9 min) | -6% (-7 of 125 min) | 16% (43 of 260 min) |
| 4 | Surveyors | 3 | 51 | 2% (0 of 8 min) | 1% (1 of 113 min) | 1% (2 of 175 min) |
| 4 | Field stones | 3 | 51 | 6% (0 of 8 min) | 4% (4 of 113 min) | 11% (20 of 175 min) |
| 4 | Hillside stores | 3 | 51 | 0% (0 of 8 min) | 0% (0 of 113 min) | 0% (0 of 175 min) |
| 4 | Mountain mines | 3 | 51 | 0% (0 of 8 min) | -2% (-2 of 113 min) | 5% (9 of 175 min) |
| 4 | Tree planting | 3 | 51 | -13% (-1 of 8 min) | -8% (-9 of 113 min) | -1% (-2 of 175 min) |
| 4 | Iron wedges | 6 | 176 | 0% (0 of 8 min) | 8% (7 of 92 min) | 11% (14 of 130 min) |
| 4 | Sorted stacks | 6 | 176 | 0% (0 of 8 min) | 0% (0 of 92 min) | 0% (0 of 130 min) |
| 4 | Pilgrims | 10 | 281 | 0% (0 of 6 min) | -9% (-8 of 93 min) | -3% (-3 of 98 min) |
| 4 | Bell towers | 15 | 410 | 0% (0 of 6 min) | 0% (0 of 83 min) | 12% (12 of 95 min) |
| 4 | Sea chart | 40 | 927 | 0% (0 of 4 min) | 0% (0 of 35 min) | 0% (0 of 56 min) |
| 5 | Hedgerows | 3 | 54 | -6% (-0 of 9 min) | -6% (-7 of 123 min) | -6% (-10 of 177 min) |
| 5 | Old foundations | 4 | 114 | -48% (-3 of 6 min) | 9% (9 of 101 min) | 1% (1 of 146 min) |
| 5 | Gravel pits | 4 | 114 | 2% (0 of 6 min) | 3% (3 of 101 min) | 2% (3 of 146 min) |
| 5 | Mossy boulders | 5 | 146 | 0% (0 of 8 min) | 2% (1 of 84 min) | 13% (17 of 134 min) |
| 5 | Forest caches | 5 | 146 | 0% (0 of 8 min) | -2% (-1 of 84 min) | 4% (5 of 134 min) |
| 5 | Full holds | 6 | 176 | 12% (1 of 8 min) | 1% (1 of 92 min) | 1% (1 of 130 min) |
| 5 | Miners' lanterns | 6 | 176 | 0% (0 of 8 min) | 4% (4 of 92 min) | 5% (6 of 130 min) |
| 5 | Seasoned foresters | 6 | 176 | 0% (0 of 8 min) | 8% (7 of 92 min) | 8% (11 of 130 min) |
| 5 | Hilltop chapels | 8 | 244 | 0% (0 of 7 min) | -7% (-6 of 87 min) | -3% (-3 of 98 min) |
| 5 | Rich veins | 20 | 536 | 2% (0 of 5 min) | 1% (0 of 45 min) | 1% (0 of 81 min) |
| 5 | Deep quarries | 20 | 536 | -5% (-0 of 5 min) | -31% (-14 of 45 min) | 12% (10 of 81 min) |
| 5 | Deep cellars | 20 | 536 | 0% (0 of 5 min) | 0% (0 of 45 min) | -0% (-0 of 81 min) |
| 5 | Great forests | 20 | 536 | -10% (-0 of 5 min) | 2% (1 of 45 min) | 2% (2 of 81 min) |
| 5 | Cathedrals | 60 | 1237 | 0% (0 of 4 min) | -96% (-31 of 32 min) | 2% (1 of 52 min) |
| 6 | Slope sawmills | 5 | 152 | 0% (0 of 8 min) | 4% (3 of 84 min) | 2% (3 of 133 min) |
| 6 | Mountain forges | 5 | 152 | 0% (0 of 8 min) | 0% (0 of 84 min) | 0% (0 of 134 min) |
| 6 | Master builders | 10 | 281 | 0% (0 of 6 min) | 41% (38 of 93 min) | 12% (12 of 98 min) |
