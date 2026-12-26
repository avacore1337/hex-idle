# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 35% (23 of 67 min) | 17% (21 of 119 min) | 23% (69 of 305 min) |
| 3 | Block and tackle | 2 | 20 | -6% (-1 of 21 min) | 0% (0 of 84 min) | 3% (6 of 175 min) |
| 3 | Cleared meadows | 3 | 62 | -7% (-1 of 15 min) | 1% (0 of 76 min) | 5% (6 of 134 min) |
| 3 | Open skies | 4 | 95 | 0% (0 of 12 min) | -2% (-1 of 60 min) | 12% (15 of 127 min) |
| 3 | Bridge | 15 | 708 | 0% (0 of 5 min) | -34% (-8 of 23 min) | 1% (0 of 20 min) |
| 3 | Sea chart | 80 | 3773 | 0% (0 of 6 min) | 0% (0 of 13 min) | 0% (0 of 9 min) |
| 4 | Farmhands | 1 | 4 | -5% (-2 of 43 min) | -3% (-3 of 108 min) | 1% (3 of 275 min) |
| 4 | Lumber mill | 1 | 1 | -0% (-0 of 44 min) | -9% (-9 of 98 min) | -11% (-27 of 236 min) |
| 4 | Mason's yard | 1 | 1 | 3% (1 of 44 min) | -6% (-6 of 98 min) | -10% (-25 of 236 min) |
| 4 | Windmill | 1 | 2 | 3% (1 of 45 min) | -3% (-3 of 103 min) | -10% (-24 of 252 min) |
| 4 | Barns | 3 | 62 | 0% (0 of 15 min) | 0% (0 of 76 min) | 0% (0 of 134 min) |
| 4 | Woodland sawmills | 6 | 202 | 0% (0 of 11 min) | 1% (0 of 37 min) | 3% (2 of 57 min) |
| 4 | Mountain pass | 40 | 2098 | 0% (0 of 5 min) | 0% (0 of 14 min) | 0% (0 of 11 min) |
| 5 | Apprentices | 1 | 3 | 1% (0 of 41 min) | 0% (0 of 106 min) | -1% (-1 of 239 min) |
| 5 | Pit props | 1 | 3 | -2% (-1 of 45 min) | 2% (3 of 106 min) | 1% (2 of 259 min) |
| 5 | Carpenters | 1 | 3 | 5% (2 of 38 min) | 0% (0 of 93 min) | 1% (1 of 233 min) |
| 5 | Volunteers | 1 | 2 | 0% (0 of 44 min) | -2% (-2 of 107 min) | 8% (21 of 263 min) |
| 5 | Better ploughs | 1 | 3 | 1% (1 of 44 min) | -1% (-1 of 107 min) | 0% (1 of 276 min) |
| 5 | Stronger picks | 1 | 2 | -0% (-0 of 45 min) | -3% (-3 of 103 min) | -3% (-8 of 252 min) |
| 5 | Better chisels | 1 | 2 | 8% (3 of 42 min) | 0% (0 of 104 min) | 2% (4 of 260 min) |
| 5 | Taller shelves | 1 | 2 | -1% (-0 of 38 min) | 0% (0 of 93 min) | -1% (-2 of 231 min) |
| 5 | Sharper axes | 1 | 2 | 7% (3 of 44 min) | 1% (1 of 107 min) | 9% (23 of 263 min) |
| 5 | Smelter | 1 | 1 | -3% (-1 of 44 min) | -6% (-5 of 98 min) | -7% (-16 of 236 min) |
| 5 | Supplies | 1 | 1 | 12% (5 of 44 min) | 5% (5 of 98 min) | 2% (5 of 236 min) |
| 5 | Toothed saws | 2 | 20 | -1% (-0 of 21 min) | 0% (0 of 84 min) | 1% (1 of 175 min) |
| 5 | Bellows | 2 | 20 | -5% (-1 of 21 min) | -5% (-4 of 84 min) | 6% (10 of 175 min) |
| 5 | Wider sails | 2 | 20 | -13% (-3 of 21 min) | -2% (-2 of 84 min) | -7% (-12 of 175 min) |
| 5 | Lookouts | 2 | 20 | 0% (0 of 21 min) | 0% (0 of 84 min) | 0% (0 of 175 min) |
| 5 | Mountain paths | 2 | 20 | 1% (0 of 21 min) | 4% (4 of 84 min) | 9% (15 of 175 min) |
| 5 | Tavern | 2 | 20 | 0% (0 of 21 min) | 1% (1 of 84 min) | -1% (-2 of 175 min) |
| 5 | Town hall | 5 | 139 | 2% (0 of 12 min) | -7% (-3 of 48 min) | 10% (9 of 94 min) |
| 5 | Village churches | 6 | 202 | 0% (0 of 11 min) | 2% (1 of 37 min) | 2% (1 of 57 min) |
| 5 | Field stones | 8 | 298 | 11% (1 of 8 min) | 13% (3 of 23 min) | 13% (5 of 38 min) |
| 6 | Stonemasons | 1 | 3 | 1% (0 of 39 min) | 0% (0 of 104 min) | -5% (-13 of 256 min) |
| 6 | Castle cellars | 1 | 3 | 11% (4 of 38 min) | 5% (4 of 93 min) | 2% (6 of 233 min) |
| 6 | Land rights | 1 | 2 | 10% (4 of 38 min) | 6% (6 of 93 min) | 3% (6 of 231 min) |
| 6 | Wooded slopes | 1 | 3 | 0% (0 of 41 min) | 0% (0 of 106 min) | 0% (0 of 239 min) |
| 6 | Hidden shafts | 2 | 20 | 0% (0 of 21 min) | 0% (0 of 84 min) | 0% (0 of 175 min) |
| 6 | Choirs | 2 | 20 | 0% (0 of 21 min) | 0% (0 of 84 min) | 0% (0 of 175 min) |
| 6 | Hillside forges | 7 | 270 | -3% (-0 of 7 min) | -4% (-1 of 22 min) | -1% (-0 of 38 min) |
| 6 | Hillside stores | 10 | 455 | 0% (0 of 6 min) | 3% (1 of 18 min) | -1% (-0 of 25 min) |
| 6 | Watchtower | 14 | 694 | 0% (0 of 5 min) | 0% (0 of 23 min) | 0% (0 of 20 min) |
| 6 | Tree planting | 18 | 816 | 0% (0 of 5 min) | -1% (-0 of 27 min) | -2% (-0 of 17 min) |
| 7 | Surveyors | 3 | 62 | 4% (1 of 15 min) | 2% (1 of 76 min) | -13% (-17 of 134 min) |
| 7 | Castle vaults | 3 | 68 | 1% (0 of 15 min) | 6% (5 of 79 min) | -4% (-5 of 123 min) |
| 7 | Own judgement | 3 | 71 | 0% (0 of 15 min) | 0% (0 of 76 min) | 0% (0 of 109 min) |
| 7 | Spyglass | 3 | 71 | 0% (0 of 15 min) | 0% (0 of 76 min) | 0% (0 of 109 min) |
| 7 | Scouts | 5 | 139 | 0% (0 of 12 min) | 0% (0 of 48 min) | 14% (14 of 94 min) |
| 7 | Miners' lanterns | 6 | 202 | 0% (0 of 11 min) | 4% (2 of 37 min) | 5% (3 of 57 min) |
| 7 | Iron wedges | 6 | 202 | 4% (0 of 11 min) | 11% (4 of 37 min) | 8% (5 of 57 min) |
| 7 | Seasoned foresters | 6 | 202 | 4% (0 of 11 min) | 5% (2 of 37 min) | 2% (1 of 57 min) |
| 7 | Gravel pits | 10 | 455 | -3% (-0 of 6 min) | 5% (1 of 18 min) | -24% (-6 of 25 min) |
| 7 | Twin saws | 10 | 480 | 0% (0 of 6 min) | 2% (0 of 18 min) | -6% (-1 of 25 min) |
| 7 | Double bellows | 10 | 455 | 7% (0 of 6 min) | 4% (1 of 18 min) | 2% (0 of 25 min) |
| 7 | Hedgerows | 15 | 708 | -4% (-0 of 5 min) | -10% (-2 of 23 min) | 3% (1 of 20 min) |
| 8 | Good boots | 2 | 27 | 0% (0 of 21 min) | 0% (0 of 84 min) | 9% (14 of 144 min) |
| 8 | Sharp spades | 2 | 27 | 0% (0 of 21 min) | 0% (0 of 84 min) | 8% (12 of 144 min) |
| 8 | Full holds | 6 | 202 | 25% (3 of 11 min) | -6% (-2 of 37 min) | 4% (2 of 57 min) |
| 8 | Terraces | 6 | 208 | 2% (0 of 11 min) | 9% (3 of 37 min) | 2% (1 of 57 min) |
| 8 | Sorted stacks | 6 | 202 | 0% (0 of 11 min) | 5% (2 of 37 min) | 6% (4 of 57 min) |
| 8 | Master builders | 10 | 455 | 7% (0 of 6 min) | -2% (-0 of 18 min) | 1% (0 of 25 min) |
| 8 | Stone cranes | 10 | 455 | 10% (1 of 6 min) | 5% (1 of 18 min) | 1% (0 of 25 min) |
| 8 | Pilgrims | 10 | 455 | -28% (-2 of 6 min) | -38% (-7 of 18 min) | 10% (2 of 25 min) |
| 8 | Village fairs | 12 | 574 | 0% (0 of 6 min) | 0% (0 of 20 min) | 0% (0 of 25 min) |
| 8 | Hilltop chapels | 12 | 536 | -6% (-0 of 6 min) | 2% (0 of 20 min) | 0% (0 of 25 min) |
| 8 | Forest caches | 18 | 816 | 0% (0 of 5 min) | 1% (0 of 27 min) | -3% (-1 of 17 min) |
| 8 | Field sawmills | 20 | 942 | 0% (0 of 5 min) | -2% (-0 of 24 min) | 2% (0 of 17 min) |
| 8 | Mossy boulders | 20 | 942 | 0% (0 of 5 min) | 0% (0 of 24 min) | 1% (0 of 17 min) |
| 8 | Slope sawmills | 25 | 1438 | 0% (0 of 5 min) | 0% (0 of 18 min) | 0% (0 of 15 min) |
| 8 | Market | 30 | 1838 | 0% (0 of 5 min) | 0% (0 of 19 min) | 0% (0 of 14 min) |
| 8 | Standard plans | 30 | 1838 | 0% (0 of 5 min) | 6% (1 of 19 min) | 9% (1 of 14 min) |
| 9 | Rumours | 3 | 83 | 0% (0 of 15 min) | 0% (0 of 76 min) | 0% (0 of 77 min) |
| 9 | Crop rotation | 6 | 202 | -2% (-0 of 11 min) | 0% (0 of 37 min) | -0% (-0 of 57 min) |
| 9 | Honest scales | 8 | 328 | 0% (0 of 8 min) | 0% (0 of 23 min) | 0% (0 of 38 min) |
| 9 | Mining towns | 10 | 475 | 0% (0 of 5 min) | 0% (0 of 18 min) | 1% (0 of 25 min) |
| 9 | Bell towers | 15 | 708 | 0% (0 of 5 min) | 0% (0 of 23 min) | 0% (0 of 20 min) |
| 9 | Rich veins | 20 | 942 | 16% (1 of 5 min) | -7% (-2 of 24 min) | 1% (0 of 17 min) |
| 9 | Deep quarries | 20 | 942 | 0% (0 of 5 min) | 1% (0 of 24 min) | 2% (0 of 17 min) |
| 9 | Old maps | 25 | 1438 | 0% (0 of 5 min) | -2% (-0 of 18 min) | 5% (1 of 15 min) |
| 9 | Watermill | 25 | 1438 | 0% (0 of 5 min) | -4% (-1 of 18 min) | 3% (0 of 15 min) |
| 10 | Trails | 8 | 319 | 0% (0 of 8 min) | 4% (1 of 23 min) | 2% (1 of 34 min) |
| 10 | Millraces | 10 | 480 | 0% (0 of 6 min) | 0% (0 of 18 min) | 0% (0 of 26 min) |
| 10 | Quarry towns | 10 | 475 | 0% (0 of 5 min) | 0% (0 of 17 min) | 0% (0 of 25 min) |
| 10 | Forest villages | 10 | 475 | 0% (0 of 6 min) | 1% (0 of 21 min) | 0% (0 of 27 min) |
| 10 | Second scout | 12 | 536 | 0% (0 of 6 min) | 0% (0 of 20 min) | 10% (2 of 25 min) |
| 10 | Ridge mills | 16 | 768 | 0% (0 of 5 min) | -1% (-0 of 29 min) | 0% (0 of 19 min) |
| 10 | Deep cellars | 20 | 942 | 0% (0 of 5 min) | 0% (0 of 24 min) | 0% (0 of 17 min) |
| 10 | Great forests | 20 | 942 | 0% (0 of 5 min) | 22% (5 of 24 min) | 4% (1 of 17 min) |
| 10 | Miners' guild | 25 | 1438 | 0% (0 of 5 min) | 4% (1 of 18 min) | 0% (0 of 15 min) |
| 10 | Masons' guild | 25 | 1438 | 0% (0 of 5 min) | -2% (-0 of 18 min) | -3% (-0 of 15 min) |
| 10 | Blast furnaces | 40 | 2098 | 0% (0 of 5 min) | 4% (1 of 14 min) | 5% (1 of 11 min) |
| 10 | Master carvers | 40 | 2098 | 0% (0 of 5 min) | -10% (-1 of 14 min) | -14% (-2 of 11 min) |
| 10 | Cathedrals | 60 | 3183 | -8% (-0 of 5 min) | 8% (1 of 14 min) | 4% (0 of 10 min) |
| 11 | Storage yards | 6 | 236 | 0% (0 of 10 min) | -1% (-0 of 32 min) | 0% (0 of 51 min) |
| 11 | Climbing gear | 8 | 319 | 0% (0 of 8 min) | 0% (0 of 23 min) | 2% (1 of 34 min) |
| 11 | Large packs | 8 | 319 | 0% (0 of 8 min) | 0% (0 of 23 min) | -9% (-3 of 34 min) |
| 11 | Grand vaults | 10 | 481 | 0% (0 of 6 min) | 1% (0 of 18 min) | 0% (0 of 25 min) |
| 11 | Golden harvest | 20 | 942 | 0% (0 of 5 min) | -10% (-2 of 24 min) | -5% (-1 of 17 min) |
| 11 | Parishes | 20 | 1002 | 0% (0 of 5 min) | 1% (0 of 24 min) | -2% (-0 of 17 min) |
| 11 | Swift horses | 20 | 967 | 0% (0 of 5 min) | 6% (1 of 24 min) | -2% (-0 of 17 min) |
| 11 | Foresters' guild | 25 | 1438 | 8% (0 of 5 min) | -9% (-2 of 18 min) | -3% (-0 of 15 min) |
| 11 | Third scout | 25 | 1438 | 0% (0 of 5 min) | -4% (-1 of 18 min) | 3% (0 of 15 min) |
| 11 | Giant saws | 40 | 2098 | 0% (0 of 5 min) | -6% (-1 of 14 min) | -14% (-2 of 11 min) |
| 11 | Tower mills | 40 | 2098 | 0% (0 of 5 min) | -4% (-1 of 14 min) | -4% (-0 of 11 min) |
| 11 | Abbeys | 80 | 3773 | 0% (0 of 6 min) | 0% (0 of 13 min) | 4% (0 of 9 min) |
| 12 | Farming villages | 10 | 475 | -3% (-0 of 6 min) | 0% (0 of 18 min) | 0% (0 of 25 min) |
| 12 | Deep digging | 20 | 967 | 0% (0 of 5 min) | 0% (0 of 24 min) | 0% (0 of 17 min) |
| 12 | Farmers' guild | 25 | 1438 | 0% (0 of 5 min) | 0% (0 of 18 min) | -9% (-1 of 15 min) |
