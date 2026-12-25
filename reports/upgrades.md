# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 38% (28 of 73 min) | 10% (13 of 125 min) | 26% (87 of 328 min) |
| 2 | Bridge | 15 | 735 | 0% (0 of 5 min) | -24% (-5 of 21 min) | -14% (-2 of 17 min) |
| 3 | Block and tackle | 2 | 20 | 1% (0 of 24 min) | 8% (7 of 94 min) | -2% (-4 of 212 min) |
| 3 | Cleared meadows | 3 | 62 | -10% (-1 of 15 min) | -5% (-3 of 72 min) | 3% (4 of 138 min) |
| 3 | Open skies | 4 | 95 | 0% (0 of 12 min) | 6% (4 of 74 min) | 16% (21 of 133 min) |
| 3 | Mountain pass | 40 | 2125 | 0% (0 of 5 min) | 0% (0 of 16 min) | 0% (0 of 15 min) |
| 4 | Farmhands | 1 | 4 | -4% (-2 of 45 min) | -1% (-2 of 112 min) | -2% (-6 of 277 min) |
| 4 | Lumber mill | 1 | 1 | 9% (4 of 45 min) | 11% (12 of 113 min) | -13% (-31 of 241 min) |
| 4 | Mason's yard | 1 | 1 | 6% (3 of 45 min) | 5% (5 of 113 min) | -17% (-42 of 241 min) |
| 4 | Windmill | 1 | 2 | -0% (-0 of 46 min) | -1% (-1 of 111 min) | -5% (-13 of 265 min) |
| 4 | Barns | 3 | 62 | 0% (0 of 15 min) | -1% (-1 of 72 min) | 3% (4 of 138 min) |
| 4 | Mountain quarries | 4 | 95 | 0% (0 of 12 min) | 6% (4 of 74 min) | 11% (15 of 133 min) |
| 4 | Woodland sawmills | 6 | 211 | 0% (0 of 10 min) | 6% (2 of 35 min) | 7% (4 of 53 min) |
| 4 | Rock cellars | 6 | 211 | -2% (-0 of 10 min) | -7% (-2 of 35 min) | -14% (-8 of 53 min) |
| 4 | Sea chart | 80 | 3800 | 0% (0 of 5 min) | 0% (0 of 14 min) | 0% (0 of 8 min) |
| 5 | Apprentices | 1 | 3 | 2% (1 of 42 min) | -11% (-12 of 109 min) | 3% (9 of 276 min) |
| 5 | Pit props | 1 | 3 | 0% (0 of 48 min) | 3% (3 of 116 min) | 4% (10 of 270 min) |
| 5 | Carpenters | 1 | 3 | -1% (-0 of 40 min) | -0% (-0 of 109 min) | 0% (0 of 239 min) |
| 5 | Volunteers | 1 | 2 | 0% (0 of 41 min) | -5% (-5 of 101 min) | 14% (39 of 272 min) |
| 5 | Better ploughs | 1 | 3 | 1% (1 of 46 min) | 1% (1 of 113 min) | 0% (1 of 278 min) |
| 5 | Stronger picks | 1 | 2 | -4% (-2 of 46 min) | -4% (-5 of 111 min) | -2% (-5 of 265 min) |
| 5 | Better chisels | 1 | 2 | 5% (2 of 42 min) | -4% (-4 of 107 min) | 1% (3 of 283 min) |
| 5 | Taller shelves | 1 | 2 | 1% (1 of 40 min) | -1% (-1 of 108 min) | -1% (-2 of 236 min) |
| 5 | Sharper axes | 1 | 2 | -1% (-1 of 41 min) | -8% (-8 of 101 min) | -1% (-4 of 272 min) |
| 5 | Smelter | 1 | 1 | -1% (-0 of 45 min) | 1% (1 of 113 min) | -10% (-23 of 241 min) |
| 5 | Supplies | 1 | 1 | 11% (5 of 45 min) | 4% (5 of 113 min) | 2% (5 of 241 min) |
| 5 | Toothed saws | 2 | 20 | 3% (1 of 24 min) | 8% (8 of 94 min) | -6% (-14 of 212 min) |
| 5 | Bellows | 2 | 20 | 0% (0 of 24 min) | 7% (7 of 94 min) | 5% (10 of 212 min) |
| 5 | Wider sails | 2 | 20 | 0% (0 of 24 min) | -3% (-2 of 94 min) | -9% (-20 of 212 min) |
| 5 | Lookouts | 2 | 20 | 8% (2 of 24 min) | 1% (1 of 94 min) | 9% (20 of 212 min) |
| 5 | Mountain paths | 2 | 20 | 6% (1 of 24 min) | 15% (14 of 94 min) | 6% (12 of 212 min) |
| 5 | Tavern | 2 | 20 | 0% (0 of 24 min) | 6% (6 of 94 min) | 8% (18 of 212 min) |
| 5 | Town hall | 5 | 143 | 3% (0 of 12 min) | 18% (10 of 57 min) | 22% (23 of 106 min) |
| 5 | Village churches | 6 | 211 | 0% (0 of 10 min) | 2% (1 of 35 min) | 2% (1 of 53 min) |
| 5 | Field stones | 8 | 313 | 0% (0 of 7 min) | 0% (0 of 25 min) | -1% (-0 of 39 min) |
| 6 | Stonemasons | 1 | 3 | -1% (-0 of 40 min) | 0% (0 of 112 min) | -6% (-16 of 280 min) |
| 6 | Castle cellars | 1 | 3 | 3% (1 of 40 min) | 1% (1 of 109 min) | -0% (-1 of 239 min) |
| 6 | Land rights | 1 | 2 | 12% (5 of 40 min) | 4% (4 of 108 min) | -0% (-0 of 236 min) |
| 6 | Wooded slopes | 1 | 3 | 1% (1 of 42 min) | 4% (4 of 109 min) | 7% (19 of 276 min) |
| 6 | Hidden shafts | 2 | 20 | -3% (-1 of 24 min) | 1% (1 of 94 min) | 3% (5 of 212 min) |
| 6 | Choirs | 2 | 20 | 0% (0 of 24 min) | 0% (0 of 94 min) | 1% (2 of 212 min) |
| 6 | Mountain mines | 5 | 143 | 0% (0 of 12 min) | 2% (1 of 57 min) | 3% (3 of 106 min) |
| 6 | Hillside forges | 7 | 285 | 0% (0 of 7 min) | 0% (0 of 25 min) | 4% (2 of 44 min) |
| 6 | Hillside stores | 10 | 470 | 0% (0 of 5 min) | 0% (0 of 16 min) | 0% (0 of 26 min) |
| 6 | Mountain forges | 12 | 541 | 0% (0 of 6 min) | 0% (0 of 24 min) | 0% (0 of 22 min) |
| 6 | Watchtower | 14 | 721 | 0% (0 of 5 min) | 0% (0 of 21 min) | 0% (0 of 17 min) |
| 6 | Tree planting | 18 | 843 | -4% (-0 of 5 min) | -13% (-3 of 21 min) | 0% (0 of 19 min) |
| 7 | Surveyors | 3 | 62 | 5% (1 of 15 min) | 0% (0 of 72 min) | 14% (20 of 138 min) |
| 7 | Castle vaults | 3 | 68 | 1% (0 of 14 min) | 2% (1 of 72 min) | 11% (15 of 134 min) |
| 7 | Own judgement | 3 | 71 | 0% (0 of 15 min) | 0% (0 of 72 min) | 0% (0 of 109 min) |
| 7 | Spyglass | 3 | 71 | 0% (0 of 15 min) | 0% (0 of 72 min) | 2% (2 of 109 min) |
| 7 | Scouts | 5 | 143 | 0% (0 of 12 min) | 0% (0 of 57 min) | 23% (24 of 106 min) |
| 7 | Miners' lanterns | 6 | 211 | 0% (0 of 10 min) | 1% (0 of 35 min) | 2% (1 of 53 min) |
| 7 | Iron wedges | 6 | 211 | 0% (0 of 10 min) | 7% (3 of 35 min) | 7% (4 of 53 min) |
| 7 | Seasoned foresters | 6 | 211 | 2% (0 of 10 min) | 5% (2 of 35 min) | -1% (-1 of 53 min) |
| 7 | Gravel pits | 10 | 470 | 0% (0 of 5 min) | -8% (-1 of 16 min) | -5% (-1 of 26 min) |
| 7 | Twin saws | 10 | 495 | 4% (0 of 5 min) | -8% (-1 of 16 min) | -1% (-0 of 26 min) |
| 7 | Double bellows | 10 | 482 | 7% (0 of 5 min) | 6% (1 of 16 min) | 4% (1 of 26 min) |
| 7 | Hedgerows | 15 | 735 | -4% (-0 of 5 min) | 5% (1 of 21 min) | 0% (0 of 17 min) |
| 8 | Good boots | 2 | 27 | 0% (0 of 22 min) | 0% (0 of 93 min) | 2% (3 of 139 min) |
| 8 | Sharp spades | 2 | 27 | 0% (0 of 22 min) | 0% (0 of 93 min) | 2% (3 of 139 min) |
| 8 | Full holds | 6 | 211 | 20% (2 of 10 min) | 6% (2 of 35 min) | -1% (-1 of 53 min) |
| 8 | Terraces | 6 | 217 | -2% (-0 of 10 min) | -16% (-6 of 35 min) | -13% (-7 of 54 min) |
| 8 | Sorted stacks | 6 | 211 | -2% (-0 of 10 min) | 2% (1 of 35 min) | 1% (0 of 53 min) |
| 8 | Master builders | 10 | 470 | 4% (0 of 5 min) | -4% (-1 of 16 min) | 2% (1 of 26 min) |
| 8 | Stone cranes | 10 | 470 | 7% (0 of 5 min) | -14% (-2 of 16 min) | 2% (0 of 26 min) |
| 8 | Pilgrims | 10 | 470 | -30% (-2 of 5 min) | -35% (-5 of 16 min) | 12% (3 of 26 min) |
| 8 | Village fairs | 12 | 579 | 0% (0 of 6 min) | 0% (0 of 24 min) | 0% (0 of 22 min) |
| 8 | Hilltop chapels | 12 | 541 | 0% (0 of 6 min) | 2% (0 of 24 min) | 1% (0 of 22 min) |
| 8 | Forest caches | 18 | 843 | 0% (0 of 5 min) | -10% (-2 of 21 min) | -2% (-0 of 19 min) |
| 8 | Field sawmills | 20 | 969 | 0% (0 of 5 min) | 3% (1 of 23 min) | -1% (-0 of 18 min) |
| 8 | Mossy boulders | 20 | 969 | 0% (0 of 5 min) | 0% (0 of 23 min) | -5% (-1 of 18 min) |
| 8 | Slope sawmills | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | 0% (0 of 15 min) |
| 8 | Market | 30 | 1865 | 0% (0 of 5 min) | 0% (0 of 16 min) | 0% (0 of 13 min) |
| 8 | Standard plans | 30 | 1865 | 0% (0 of 5 min) | -6% (-1 of 16 min) | -25% (-3 of 13 min) |
| 9 | Rumours | 3 | 83 | 0% (0 of 15 min) | 0% (0 of 72 min) | -1% (-1 of 81 min) |
| 9 | Crop rotation | 6 | 211 | 0% (0 of 10 min) | 0% (0 of 35 min) | -3% (-1 of 53 min) |
| 9 | Honest scales | 8 | 343 | 0% (0 of 7 min) | 0% (0 of 25 min) | 0% (0 of 39 min) |
| 9 | Mining towns | 10 | 490 | 0% (0 of 5 min) | -25% (-4 of 15 min) | -8% (-2 of 24 min) |
| 9 | Bell towers | 15 | 735 | 0% (0 of 5 min) | 0% (0 of 21 min) | 0% (0 of 17 min) |
| 9 | Rich veins | 20 | 969 | 4% (0 of 5 min) | -1% (-0 of 23 min) | 5% (1 of 18 min) |
| 9 | Deep quarries | 20 | 969 | 0% (0 of 5 min) | 5% (1 of 23 min) | 7% (1 of 18 min) |
| 9 | Old maps | 25 | 1465 | 0% (0 of 5 min) | 2% (0 of 19 min) | -3% (-0 of 15 min) |
| 9 | Watermill | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | 0% (0 of 15 min) |
| 10 | Trails | 8 | 334 | 0% (0 of 7 min) | 2% (0 of 25 min) | 8% (3 of 35 min) |
| 10 | Millraces | 10 | 495 | 0% (0 of 5 min) | 0% (0 of 16 min) | 0% (0 of 26 min) |
| 10 | Quarry towns | 10 | 490 | 0% (0 of 5 min) | 0% (0 of 17 min) | 0% (0 of 26 min) |
| 10 | Forest villages | 10 | 490 | 0% (0 of 6 min) | 0% (0 of 19 min) | 2% (1 of 28 min) |
| 10 | Second scout | 12 | 541 | 0% (0 of 6 min) | 0% (0 of 24 min) | 13% (3 of 22 min) |
| 10 | Ridge mills | 16 | 795 | 0% (0 of 5 min) | 0% (0 of 25 min) | 0% (0 of 20 min) |
| 10 | Deep cellars | 20 | 969 | 0% (0 of 5 min) | 0% (0 of 23 min) | 0% (0 of 18 min) |
| 10 | Great forests | 20 | 969 | 0% (0 of 5 min) | 2% (0 of 23 min) | 1% (0 of 18 min) |
| 10 | Miners' guild | 25 | 1465 | 0% (0 of 5 min) | 5% (1 of 19 min) | -1% (-0 of 15 min) |
| 10 | Masons' guild | 25 | 1465 | 0% (0 of 5 min) | 2% (0 of 19 min) | 1% (0 of 15 min) |
| 10 | Blast furnaces | 40 | 2125 | 0% (0 of 5 min) | -2% (-0 of 16 min) | 9% (1 of 15 min) |
| 10 | Master carvers | 40 | 2125 | 0% (0 of 5 min) | -2% (-0 of 16 min) | -4% (-1 of 15 min) |
| 10 | Cathedrals | 60 | 3210 | 0% (0 of 5 min) | 3% (0 of 14 min) | 25% (3 of 12 min) |
| 11 | Storage yards | 6 | 245 | 0% (0 of 10 min) | 0% (0 of 36 min) | 0% (0 of 57 min) |
| 11 | Climbing gear | 8 | 334 | 0% (0 of 7 min) | 0% (0 of 25 min) | -2% (-1 of 35 min) |
| 11 | Large packs | 8 | 334 | 0% (0 of 7 min) | 0% (0 of 25 min) | -6% (-2 of 35 min) |
| 11 | Grand vaults | 10 | 496 | 0% (0 of 5 min) | -13% (-2 of 16 min) | 2% (1 of 26 min) |
| 11 | Golden harvest | 20 | 969 | 0% (0 of 5 min) | 2% (0 of 23 min) | -1% (-0 of 18 min) |
| 11 | Parishes | 20 | 1029 | 0% (0 of 5 min) | 0% (0 of 24 min) | -1% (-0 of 19 min) |
| 11 | Swift horses | 20 | 994 | 0% (0 of 5 min) | -3% (-1 of 23 min) | 1% (0 of 18 min) |
| 11 | Foresters' guild | 25 | 1465 | 0% (0 of 5 min) | 7% (1 of 19 min) | -4% (-1 of 15 min) |
| 11 | Third scout | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | 0% (0 of 15 min) |
| 11 | Giant saws | 40 | 2125 | 0% (0 of 5 min) | -5% (-1 of 16 min) | 3% (0 of 15 min) |
| 11 | Tower mills | 40 | 2125 | 0% (0 of 5 min) | 14% (2 of 16 min) | 15% (2 of 15 min) |
| 11 | Abbeys | 80 | 3800 | 0% (0 of 5 min) | 0% (0 of 14 min) | 0% (0 of 8 min) |
| 12 | Farming villages | 10 | 490 | 4% (0 of 5 min) | -3% (-1 of 17 min) | -1% (-0 of 26 min) |
| 12 | Deep digging | 20 | 994 | 0% (0 of 5 min) | 0% (0 of 23 min) | 0% (0 of 18 min) |
| 12 | Farmers' guild | 25 | 1465 | 0% (0 of 5 min) | -2% (-0 of 19 min) | -8% (-1 of 15 min) |
