# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 8 players. Differences of a few percent can be chance. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 40 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 42% (10 of 23 min) | 30% (96 of 321 min) | 27% (116 of 428 min) |
| 1 | Volunteers | 1 | 1 | 0% (0 of 13 min) | -1% (-3 of 226 min) | 9% (27 of 312 min) |
| 1 | Stronger picks | 1 | 1 | 2% (0 of 13 min) | 1% (2 of 226 min) | 2% (6 of 312 min) |
| 1 | Better chisels | 1 | 1 | 12% (2 of 13 min) | 3% (7 of 226 min) | 10% (30 of 312 min) |
| 1 | Taller shelves | 1 | 1 | -4% (-0 of 13 min) | 1% (3 of 226 min) | -1% (-4 of 312 min) |
| 1 | Sharper axes | 1 | 1 | 3% (0 of 13 min) | 2% (5 of 226 min) | -1% (-3 of 312 min) |
| 1 | Supplies | 1 | 1 | 20% (3 of 13 min) | -1% (-2 of 226 min) | 1% (4 of 312 min) |
| 2 | Apprentices | 1 | 2 | -9% (-1 of 13 min) | -0% (-0 of 221 min) | -1% (-2 of 314 min) |
| 2 | Pit props | 1 | 2 | -11% (-1 of 13 min) | -1% (-2 of 224 min) | -3% (-9 of 306 min) |
| 2 | Stonemasons | 1 | 2 | 3% (0 of 12 min) | -1% (-3 of 219 min) | 1% (2 of 282 min) |
| 2 | Carpenters | 1 | 2 | -5% (-1 of 14 min) | -5% (-11 of 223 min) | -1% (-2 of 316 min) |
| 2 | Castle cellars | 1 | 2 | 2% (0 of 14 min) | 0% (0 of 223 min) | 0% (0 of 316 min) |
| 2 | Land rights | 1 | 2 | -4% (-0 of 11 min) | 3% (6 of 228 min) | 2% (5 of 308 min) |
| 2 | Lumber mill | 1 | 2 | -16% (-2 of 13 min) | 14% (32 of 221 min) | 2% (6 of 314 min) |
| 2 | Smelter | 1 | 2 | -16% (-2 of 13 min) | 9% (20 of 224 min) | -29% (-90 of 306 min) |
| 2 | Lookouts | 2 | 19 | 0% (0 of 9 min) | -1% (-1 of 125 min) | 27% (70 of 260 min) |
| 2 | Choirs | 2 | 19 | 0% (0 of 9 min) | 0% (0 of 125 min) | 0% (1 of 260 min) |
| 2 | Mountain quarries | 2 | 19 | 0% (0 of 9 min) | 0% (0 of 125 min) | 0% (0 of 260 min) |
| 2 | Village churches | 3 | 51 | 0% (0 of 8 min) | -2% (-2 of 113 min) | 3% (6 of 175 min) |
| 3 | Toothed saws | 2 | 19 | -3% (-0 of 9 min) | 2% (3 of 125 min) | 1% (2 of 260 min) |
| 3 | Bellows | 2 | 19 | 4% (0 of 9 min) | -6% (-7 of 125 min) | 16% (43 of 260 min) |
| 3 | Surveyors | 3 | 51 | 2% (0 of 8 min) | 1% (1 of 113 min) | 1% (2 of 175 min) |
| 3 | Field stones | 3 | 51 | 6% (0 of 8 min) | 4% (4 of 113 min) | 11% (20 of 175 min) |
| 3 | Hedgerows | 3 | 51 | -2% (-0 of 8 min) | -3% (-3 of 113 min) | 4% (7 of 175 min) |
| 3 | Hillside stores | 3 | 51 | 0% (0 of 8 min) | 0% (0 of 113 min) | 0% (0 of 175 min) |
| 3 | Mountain mines | 3 | 51 | 0% (0 of 8 min) | -2% (-2 of 113 min) | 5% (9 of 175 min) |
| 3 | Tree planting | 3 | 51 | -13% (-1 of 8 min) | -8% (-9 of 113 min) | -1% (-2 of 175 min) |
| 3 | Old foundations | 4 | 114 | -48% (-3 of 6 min) | 9% (9 of 101 min) | 1% (1 of 146 min) |
| 3 | Gravel pits | 4 | 114 | 2% (0 of 6 min) | 3% (3 of 101 min) | 2% (3 of 146 min) |
| 3 | Full holds | 6 | 166 | 11% (1 of 8 min) | 1% (1 of 82 min) | 1% (1 of 124 min) |
| 3 | Iron wedges | 6 | 166 | 2% (0 of 8 min) | 11% (9 of 82 min) | 6% (8 of 124 min) |
| 3 | Sorted stacks | 6 | 166 | 0% (0 of 8 min) | 1% (1 of 82 min) | 1% (1 of 124 min) |
| 3 | Pilgrims | 10 | 261 | 0% (0 of 6 min) | 0% (0 of 92 min) | 0% (0 of 92 min) |
| 3 | Bell towers | 15 | 390 | 0% (0 of 6 min) | 0% (0 of 83 min) | 0% (0 of 83 min) |
| 4 | Miners' lanterns | 6 | 166 | 2% (0 of 8 min) | -0% (-0 of 82 min) | -1% (-1 of 124 min) |
| 4 | Seasoned foresters | 6 | 166 | -3% (-0 of 8 min) | 2% (2 of 82 min) | 1% (1 of 124 min) |
| 4 | Master builders | 10 | 261 | 2% (0 of 6 min) | 40% (36 of 92 min) | 7% (7 of 92 min) |
| 4 | Rich veins | 20 | 508 | 2% (0 of 5 min) | -1% (-1 of 43 min) | -1% (-1 of 79 min) |
| 4 | Deep quarries | 20 | 508 | -12% (-1 of 5 min) | 6% (3 of 43 min) | 3% (3 of 79 min) |
| 4 | Deep cellars | 20 | 508 | -2% (-0 of 5 min) | 0% (0 of 43 min) | 2% (1 of 79 min) |
| 4 | Great forests | 20 | 508 | -12% (-1 of 5 min) | -4% (-2 of 43 min) | -2% (-1 of 79 min) |
| 4 | Cathedrals | 60 | 1169 | 0% (0 of 4 min) | -84% (-28 of 34 min) | -1% (-1 of 49 min) |
