# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 37% (27 of 73 min) | 10% (12 of 125 min) | 27% (89 of 331 min) |
| 2 | Bridge | 15 | 735 | 0% (0 of 5 min) | -62% (-11 of 18 min) | -12% (-2 of 20 min) |
| 3 | Block and tackle | 2 | 20 | 1% (0 of 28 min) | 7% (7 of 98 min) | -9% (-18 of 201 min) |
| 3 | Cleared meadows | 3 | 62 | -9% (-2 of 19 min) | -16% (-12 of 74 min) | -10% (-12 of 128 min) |
| 3 | Open skies | 4 | 95 | 0% (0 of 15 min) | -7% (-5 of 70 min) | 6% (8 of 131 min) |
| 3 | Mountain pass | 40 | 2125 | 0% (0 of 5 min) | 0% (0 of 16 min) | 0% (0 of 15 min) |
| 4 | Farmhands | 1 | 4 | -3% (-1 of 46 min) | -1% (-1 of 112 min) | -1% (-2 of 280 min) |
| 4 | Lumber mill | 1 | 1 | 8% (4 of 46 min) | 6% (7 of 113 min) | -9% (-23 of 242 min) |
| 4 | Mason's yard | 1 | 1 | 7% (3 of 46 min) | 4% (5 of 113 min) | -17% (-42 of 242 min) |
| 4 | Windmill | 1 | 2 | 0% (0 of 46 min) | -1% (-1 of 112 min) | -6% (-17 of 264 min) |
| 4 | Barns | 3 | 62 | 0% (0 of 19 min) | 0% (0 of 74 min) | 0% (0 of 128 min) |
| 4 | Mountain quarries | 4 | 95 | 0% (0 of 15 min) | 0% (0 of 70 min) | -3% (-4 of 131 min) |
| 4 | Woodland sawmills | 6 | 211 | -2% (-0 of 13 min) | -5% (-2 of 43 min) | 4% (3 of 66 min) |
| 4 | Rock cellars | 6 | 211 | 0% (0 of 13 min) | -10% (-4 of 43 min) | -4% (-3 of 66 min) |
| 4 | Sea chart | 80 | 3800 | 0% (0 of 5 min) | 0% (0 of 13 min) | 0% (0 of 9 min) |
| 5 | Apprentices | 1 | 3 | 0% (0 of 43 min) | -11% (-12 of 110 min) | 3% (9 of 277 min) |
| 5 | Pit props | 1 | 3 | 1% (0 of 49 min) | 3% (3 of 115 min) | 3% (9 of 271 min) |
| 5 | Carpenters | 1 | 3 | 1% (0 of 41 min) | -0% (-0 of 109 min) | 0% (0 of 239 min) |
| 5 | Volunteers | 1 | 2 | 0% (0 of 42 min) | -5% (-5 of 106 min) | 11% (29 of 265 min) |
| 5 | Better ploughs | 1 | 3 | 0% (0 of 46 min) | 1% (1 of 113 min) | 0% (1 of 281 min) |
| 5 | Stronger picks | 1 | 2 | -5% (-2 of 46 min) | -3% (-4 of 112 min) | -3% (-7 of 264 min) |
| 5 | Better chisels | 1 | 2 | 6% (2 of 43 min) | -4% (-4 of 108 min) | 1% (3 of 283 min) |
| 5 | Taller shelves | 1 | 2 | 0% (0 of 41 min) | -1% (-1 of 108 min) | -1% (-2 of 237 min) |
| 5 | Sharper axes | 1 | 2 | -1% (-0 of 42 min) | -4% (-4 of 106 min) | -5% (-12 of 265 min) |
| 5 | Smelter | 1 | 1 | -0% (-0 of 46 min) | 1% (1 of 113 min) | -9% (-22 of 242 min) |
| 5 | Supplies | 1 | 1 | 10% (5 of 46 min) | 4% (5 of 113 min) | 2% (5 of 242 min) |
| 5 | Toothed saws | 2 | 20 | 3% (1 of 28 min) | 5% (5 of 98 min) | -14% (-29 of 201 min) |
| 5 | Bellows | 2 | 20 | -2% (-1 of 28 min) | 0% (0 of 98 min) | 7% (14 of 201 min) |
| 5 | Wider sails | 2 | 20 | 0% (0 of 28 min) | -2% (-2 of 98 min) | -12% (-25 of 201 min) |
| 5 | Lookouts | 2 | 20 | 3% (1 of 28 min) | -1% (-1 of 98 min) | 2% (5 of 201 min) |
| 5 | Mountain paths | 2 | 20 | 5% (1 of 28 min) | 13% (13 of 98 min) | -3% (-5 of 201 min) |
| 5 | Tavern | 2 | 20 | -1% (-0 of 28 min) | 6% (6 of 98 min) | 4% (9 of 201 min) |
| 5 | Town hall | 5 | 143 | -1% (-0 of 15 min) | 16% (10 of 63 min) | 15% (16 of 101 min) |
| 5 | Village churches | 6 | 211 | 0% (0 of 13 min) | -1% (-0 of 43 min) | 1% (1 of 66 min) |
| 5 | Field stones | 8 | 313 | 3% (0 of 7 min) | 3% (1 of 30 min) | 3% (1 of 46 min) |
| 6 | Stonemasons | 1 | 3 | -0% (-0 of 40 min) | 1% (1 of 112 min) | -6% (-16 of 281 min) |
| 6 | Castle cellars | 1 | 3 | 2% (1 of 41 min) | 1% (1 of 109 min) | 1% (2 of 239 min) |
| 6 | Land rights | 1 | 2 | 13% (5 of 41 min) | 3% (3 of 108 min) | 0% (0 of 237 min) |
| 6 | Wooded slopes | 1 | 3 | 2% (1 of 43 min) | 2% (2 of 110 min) | 4% (11 of 277 min) |
| 6 | Hidden shafts | 2 | 20 | -2% (-1 of 28 min) | -1% (-1 of 98 min) | -5% (-11 of 201 min) |
| 6 | Choirs | 2 | 20 | 0% (0 of 28 min) | 0% (0 of 98 min) | 1% (3 of 201 min) |
| 6 | Mountain mines | 5 | 143 | 0% (0 of 15 min) | -3% (-2 of 63 min) | -10% (-10 of 101 min) |
| 6 | Hillside forges | 7 | 285 | 0% (0 of 7 min) | -1% (-0 of 30 min) | 1% (0 of 49 min) |
| 6 | Hillside stores | 10 | 470 | 0% (0 of 5 min) | 0% (0 of 15 min) | 0% (0 of 28 min) |
| 6 | Mountain forges | 12 | 541 | 0% (0 of 7 min) | 0% (0 of 22 min) | 0% (0 of 24 min) |
| 6 | Watchtower | 14 | 721 | 0% (0 of 5 min) | 0% (0 of 18 min) | 0% (0 of 20 min) |
| 6 | Tree planting | 18 | 843 | -4% (-0 of 5 min) | -9% (-2 of 27 min) | -4% (-1 of 22 min) |
| 7 | Surveyors | 3 | 62 | 2% (0 of 19 min) | -2% (-2 of 74 min) | -10% (-13 of 128 min) |
| 7 | Castle vaults | 3 | 68 | -1% (-0 of 18 min) | -3% (-2 of 73 min) | 0% (0 of 127 min) |
| 7 | Own judgement | 3 | 71 | 0% (0 of 19 min) | 0% (0 of 74 min) | 0% (0 of 104 min) |
| 7 | Spyglass | 3 | 71 | 0% (0 of 19 min) | 0% (0 of 74 min) | 1% (1 of 104 min) |
| 7 | Scouts | 5 | 143 | 0% (0 of 15 min) | 0% (0 of 63 min) | 18% (18 of 101 min) |
| 7 | Miners' lanterns | 6 | 211 | -5% (-1 of 13 min) | -2% (-1 of 43 min) | -1% (-0 of 66 min) |
| 7 | Iron wedges | 6 | 211 | 0% (0 of 13 min) | 7% (3 of 43 min) | 4% (3 of 66 min) |
| 7 | Seasoned foresters | 6 | 211 | 2% (0 of 13 min) | 3% (1 of 43 min) | 3% (2 of 66 min) |
| 7 | Gravel pits | 10 | 470 | 0% (0 of 5 min) | -16% (-2 of 15 min) | -14% (-4 of 28 min) |
| 7 | Twin saws | 10 | 495 | 4% (0 of 5 min) | -3% (-0 of 15 min) | 2% (1 of 28 min) |
| 7 | Double bellows | 10 | 482 | 7% (0 of 5 min) | -7% (-1 of 15 min) | 0% (0 of 28 min) |
| 7 | Hedgerows | 15 | 735 | -4% (-0 of 5 min) | -19% (-3 of 18 min) | 5% (1 of 20 min) |
| 8 | Good boots | 2 | 27 | 0% (0 of 27 min) | 0% (0 of 98 min) | 0% (0 of 142 min) |
| 8 | Sharp spades | 2 | 27 | 0% (0 of 27 min) | 0% (0 of 98 min) | 0% (0 of 142 min) |
| 8 | Full holds | 6 | 211 | 38% (5 of 13 min) | 10% (4 of 43 min) | 6% (4 of 66 min) |
| 8 | Terraces | 6 | 217 | -10% (-1 of 13 min) | -30% (-13 of 42 min) | -25% (-16 of 66 min) |
| 8 | Sorted stacks | 6 | 211 | 0% (0 of 13 min) | 0% (0 of 43 min) | 0% (0 of 66 min) |
| 8 | Master builders | 10 | 470 | 4% (0 of 5 min) | 1% (0 of 15 min) | 5% (1 of 28 min) |
| 8 | Stone cranes | 10 | 470 | 7% (0 of 5 min) | -3% (-0 of 15 min) | 1% (0 of 28 min) |
| 8 | Pilgrims | 10 | 470 | -30% (-2 of 5 min) | 0% (0 of 15 min) | 1% (0 of 28 min) |
| 8 | Village fairs | 12 | 579 | 0% (0 of 7 min) | 0% (0 of 22 min) | 0% (0 of 24 min) |
| 8 | Hilltop chapels | 12 | 541 | 0% (0 of 7 min) | 0% (0 of 22 min) | 0% (0 of 24 min) |
| 8 | Forest caches | 18 | 843 | 0% (0 of 5 min) | -2% (-1 of 27 min) | 0% (0 of 22 min) |
| 8 | Field sawmills | 20 | 969 | 0% (0 of 5 min) | 2% (0 of 25 min) | 2% (0 of 21 min) |
| 8 | Mossy boulders | 20 | 969 | 0% (0 of 5 min) | -6% (-1 of 25 min) | -5% (-1 of 21 min) |
| 8 | Slope sawmills | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | 0% (0 of 15 min) |
| 8 | Market | 30 | 1865 | 0% (0 of 5 min) | 0% (0 of 16 min) | 0% (0 of 13 min) |
| 8 | Standard plans | 30 | 1865 | 0% (0 of 5 min) | -16% (-3 of 16 min) | -17% (-2 of 13 min) |
| 9 | Rumours | 3 | 83 | 0% (0 of 19 min) | 0% (0 of 74 min) | 0% (0 of 90 min) |
| 9 | Crop rotation | 6 | 211 | 0% (0 of 13 min) | 1% (1 of 43 min) | 0% (0 of 66 min) |
| 9 | Honest scales | 8 | 343 | 0% (0 of 7 min) | 0% (0 of 30 min) | 0% (0 of 46 min) |
| 9 | Mining towns | 10 | 490 | 0% (0 of 5 min) | -33% (-5 of 16 min) | 0% (0 of 27 min) |
| 9 | Bell towers | 15 | 735 | 0% (0 of 5 min) | 0% (0 of 18 min) | 0% (0 of 20 min) |
| 9 | Rich veins | 20 | 969 | 4% (0 of 5 min) | -2% (-1 of 25 min) | 5% (1 of 21 min) |
| 9 | Deep quarries | 20 | 969 | 0% (0 of 5 min) | 8% (2 of 25 min) | 8% (2 of 21 min) |
| 9 | Old maps | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | -7% (-1 of 15 min) |
| 9 | Watermill | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | 0% (0 of 15 min) |
| 10 | Trails | 8 | 334 | 0% (0 of 7 min) | 0% (0 of 30 min) | 6% (3 of 42 min) |
| 10 | Millraces | 10 | 495 | 0% (0 of 5 min) | 0% (0 of 15 min) | 0% (0 of 28 min) |
| 10 | Quarry towns | 10 | 490 | 0% (0 of 5 min) | -5% (-1 of 16 min) | 1% (0 of 27 min) |
| 10 | Forest villages | 10 | 490 | 0% (0 of 6 min) | -7% (-1 of 21 min) | -3% (-1 of 31 min) |
| 10 | Second scout | 12 | 541 | 0% (0 of 7 min) | 0% (0 of 22 min) | 4% (1 of 24 min) |
| 10 | Ridge mills | 16 | 795 | 0% (0 of 5 min) | 0% (0 of 28 min) | 0% (0 of 22 min) |
| 10 | Deep cellars | 20 | 969 | 0% (0 of 5 min) | 0% (0 of 25 min) | 0% (0 of 21 min) |
| 10 | Great forests | 20 | 969 | 0% (0 of 5 min) | 1% (0 of 25 min) | 4% (1 of 21 min) |
| 10 | Miners' guild | 25 | 1465 | 0% (0 of 5 min) | -2% (-0 of 19 min) | -3% (-0 of 15 min) |
| 10 | Masons' guild | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | -3% (-0 of 15 min) |
| 10 | Blast furnaces | 40 | 2125 | 0% (0 of 5 min) | -1% (-0 of 16 min) | 9% (1 of 15 min) |
| 10 | Master carvers | 40 | 2125 | 0% (0 of 5 min) | -1% (-0 of 16 min) | -4% (-1 of 15 min) |
| 10 | Cathedrals | 60 | 3210 | 0% (0 of 5 min) | 13% (2 of 14 min) | 15% (2 of 12 min) |
| 11 | Storage yards | 6 | 245 | 0% (0 of 14 min) | 0% (0 of 42 min) | 0% (0 of 58 min) |
| 11 | Climbing gear | 8 | 334 | 0% (0 of 7 min) | 0% (0 of 30 min) | 4% (2 of 42 min) |
| 11 | Large packs | 8 | 334 | 0% (0 of 7 min) | 0% (0 of 30 min) | -4% (-2 of 42 min) |
| 11 | Grand vaults | 10 | 496 | 0% (0 of 5 min) | -16% (-2 of 15 min) | 4% (1 of 28 min) |
| 11 | Golden harvest | 20 | 969 | 0% (0 of 5 min) | -1% (-0 of 25 min) | -1% (-0 of 21 min) |
| 11 | Parishes | 20 | 1029 | 0% (0 of 5 min) | -2% (-1 of 26 min) | 0% (0 of 21 min) |
| 11 | Swift horses | 20 | 994 | 0% (0 of 5 min) | 9% (2 of 25 min) | -2% (-0 of 19 min) |
| 11 | Foresters' guild | 25 | 1465 | 0% (0 of 5 min) | 6% (1 of 19 min) | -8% (-1 of 15 min) |
| 11 | Third scout | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | 0% (0 of 15 min) |
| 11 | Giant saws | 40 | 2125 | 0% (0 of 5 min) | 1% (0 of 16 min) | -3% (-0 of 15 min) |
| 11 | Tower mills | 40 | 2125 | 0% (0 of 5 min) | 16% (3 of 16 min) | 15% (2 of 15 min) |
| 11 | Abbeys | 80 | 3800 | 0% (0 of 5 min) | 0% (0 of 13 min) | 0% (0 of 9 min) |
| 12 | Farming villages | 10 | 490 | 4% (0 of 5 min) | -8% (-1 of 16 min) | -4% (-1 of 29 min) |
| 12 | Deep digging | 20 | 994 | 0% (0 of 5 min) | 0% (0 of 25 min) | 0% (0 of 19 min) |
| 12 | Farmers' guild | 25 | 1465 | 0% (0 of 5 min) | 0% (0 of 19 min) | -7% (-1 of 15 min) |
