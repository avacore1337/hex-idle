# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 36% (35 of 97 min) | 29% (88 of 306 min) | 3% (15 of 480 min) |
| 3 | Mason's yard | 1 | 1 | -5% (-3 of 62 min) | 4% (9 of 218 min) | 14% (66 of 465 min) |
| 3 | Cleared meadows | 3 | 67 | -20% (-3 of 16 min) | -43% (-32 of 76 min) | -28% (-36 of 130 min) |
| 3 | Woodland sawmills | 6 | 203 | 0% (0 of 15 min) | 13% (8 of 61 min) | -3% (-3 of 102 min) |
| 4 | Farmhands | 1 | 2 | -1% (-1 of 61 min) | 1% (2 of 214 min) | 2% (8 of 464 min) |
| 4 | Pit props | 1 | 2 | -4% (-2 of 62 min) | -1% (-3 of 213 min) | 0% (2 of 454 min) |
| 4 | Land rights | 1 | 2 | 12% (7 of 55 min) | 0% (1 of 216 min) | 2% (9 of 462 min) |
| 4 | Lumber mill | 1 | 2 | 3% (2 of 59 min) | 7% (15 of 207 min) | 6% (29 of 463 min) |
| 4 | Sharper axes | 1 | 1 | 5% (3 of 62 min) | 5% (11 of 218 min) | 0% (2 of 465 min) |
| 4 | Hidden shafts | 2 | 25 | 0% (0 of 23 min) | 0% (0 of 109 min) | 3% (6 of 178 min) |
| 4 | Barns | 3 | 67 | 0% (0 of 16 min) | 0% (0 of 76 min) | 0% (0 of 130 min) |
| 4 | Mountain quarries | 4 | 127 | 0% (0 of 11 min) | 0% (0 of 66 min) | 0% (0 of 162 min) |
| 4 | Town hall | 5 | 163 | 0% (0 of 11 min) | 3% (2 of 70 min) | -20% (-21 of 106 min) |
| 4 | Tree planting | 18 | 683 | 0% (0 of 13 min) | 4% (1 of 24 min) | -53% (-23 of 43 min) |
| 5 | Apprentices | 1 | 2 | 0% (0 of 59 min) | 1% (2 of 207 min) | 2% (9 of 463 min) |
| 5 | Carpenters | 1 | 2 | -2% (-1 of 62 min) | -1% (-3 of 220 min) | -1% (-3 of 460 min) |
| 5 | Volunteers | 1 | 1 | 0% (0 of 62 min) | 0% (0 of 218 min) | 7% (33 of 465 min) |
| 5 | Castle cellars | 1 | 2 | 0% (0 of 62 min) | 0% (0 of 220 min) | 0% (0 of 460 min) |
| 5 | Better ploughs | 1 | 1 | 1% (1 of 62 min) | 1% (3 of 218 min) | 0% (1 of 465 min) |
| 5 | Stronger picks | 1 | 1 | 0% (0 of 62 min) | 2% (4 of 218 min) | 2% (11 of 465 min) |
| 5 | Better chisels | 1 | 1 | 2% (1 of 62 min) | 3% (6 of 218 min) | 4% (18 of 465 min) |
| 5 | Taller shelves | 1 | 1 | 1% (0 of 62 min) | -1% (-2 of 218 min) | 1% (5 of 465 min) |
| 5 | Supplies | 1 | 1 | 12% (7 of 62 min) | 1% (1 of 218 min) | 1% (3 of 465 min) |
| 5 | Windmill | 1 | 2 | -10% (-6 of 61 min) | -7% (-14 of 214 min) | -1% (-6 of 464 min) |
| 5 | Wooded slopes | 1 | 2 | 0% (0 of 59 min) | 0% (0 of 207 min) | 0% (0 of 463 min) |
| 5 | Toothed saws | 2 | 25 | 8% (2 of 23 min) | 3% (3 of 109 min) | 5% (10 of 178 min) |
| 5 | Bellows | 2 | 25 | -5% (-1 of 23 min) | 4% (4 of 109 min) | 5% (9 of 178 min) |
| 5 | Lookouts | 2 | 25 | 0% (0 of 23 min) | 0% (0 of 109 min) | 1% (2 of 178 min) |
| 5 | Choirs | 2 | 25 | 0% (0 of 23 min) | 0% (0 of 109 min) | 0% (0 of 178 min) |
| 5 | Surveyors | 3 | 67 | 4% (1 of 16 min) | 1% (1 of 76 min) | -4% (-5 of 130 min) |
| 5 | Open skies | 4 | 127 | -9% (-1 of 11 min) | -13% (-9 of 66 min) | 25% (40 of 162 min) |
| 5 | Mountain mines | 5 | 163 | 0% (0 of 11 min) | -24% (-17 of 70 min) | -14% (-15 of 106 min) |
| 5 | Village churches | 6 | 203 | 0% (0 of 15 min) | 0% (0 of 61 min) | 0% (0 of 102 min) |
| 5 | Field stones | 8 | 283 | 0% (0 of 11 min) | -14% (-6 of 43 min) | 14% (10 of 77 min) |
| 6 | Stonemasons | 1 | 2 | 2% (1 of 61 min) | 1% (1 of 212 min) | 3% (12 of 447 min) |
| 6 | Smelter | 1 | 2 | -8% (-5 of 62 min) | 2% (4 of 213 min) | 13% (60 of 454 min) |
| 6 | Wider sails | 2 | 25 | -3% (-1 of 23 min) | 1% (1 of 109 min) | 5% (8 of 178 min) |
| 6 | Mountain paths | 2 | 25 | -3% (-1 of 23 min) | 10% (11 of 109 min) | -2% (-4 of 178 min) |
| 6 | Tavern | 2 | 25 | 0% (0 of 23 min) | -1% (-1 of 109 min) | 1% (2 of 178 min) |
| 6 | Rock cellars | 6 | 203 | 0% (0 of 15 min) | 0% (0 of 61 min) | 0% (0 of 102 min) |
| 6 | Hillside forges | 7 | 269 | 0% (0 of 11 min) | 0% (0 of 43 min) | 0% (0 of 88 min) |
| 6 | Bridge | 8 | 283 | 0% (0 of 11 min) | 0% (0 of 43 min) | 0% (0 of 77 min) |
| 6 | Hillside stores | 10 | 368 | 0% (0 of 14 min) | -3% (-2 of 46 min) | -6% (-4 of 68 min) |
| 6 | Mountain forges | 12 | 429 | 0% (0 of 14 min) | -28% (-14 of 49 min) | -1% (-1 of 87 min) |
| 6 | Watchtower | 14 | 576 | 0% (0 of 13 min) | 0% (0 of 34 min) | 0% (0 of 53 min) |
| 7 | Miners' lanterns | 6 | 203 | 8% (1 of 15 min) | 2% (1 of 61 min) | 0% (0 of 102 min) |
| 7 | Iron wedges | 6 | 203 | 1% (0 of 15 min) | 8% (5 of 61 min) | -3% (-3 of 102 min) |
| 7 | Seasoned foresters | 6 | 203 | -3% (-0 of 15 min) | 3% (2 of 61 min) | -13% (-13 of 102 min) |
| 7 | Castle vaults | 8 | 283 | 2% (0 of 11 min) | 2% (1 of 43 min) | 6% (5 of 77 min) |
| 7 | Gravel pits | 10 | 368 | 0% (0 of 14 min) | -33% (-15 of 46 min) | -38% (-26 of 68 min) |
| 7 | Twin saws | 10 | 393 | 0% (0 of 14 min) | 9% (4 of 43 min) | -10% (-6 of 61 min) |
| 7 | Double bellows | 10 | 380 | 1% (0 of 15 min) | 3% (1 of 39 min) | 5% (3 of 68 min) |
| 7 | Hedgerows | 15 | 590 | 0% (0 of 13 min) | 11% (4 of 34 min) | 10% (5 of 53 min) |
| 8 | Old foundations | 5 | 163 | -43% (-5 of 11 min) | -2% (-1 of 70 min) | -7% (-8 of 106 min) |
| 8 | Full holds | 6 | 203 | 20% (3 of 15 min) | 5% (3 of 61 min) | 2% (2 of 102 min) |
| 8 | Terraces | 6 | 209 | 0% (0 of 15 min) | 7% (5 of 62 min) | 0% (0 of 103 min) |
| 8 | Sorted stacks | 6 | 203 | 1% (0 of 15 min) | -5% (-3 of 61 min) | -4% (-4 of 102 min) |
| 8 | Master builders | 10 | 368 | 3% (0 of 14 min) | 19% (9 of 46 min) | -0% (-0 of 68 min) |
| 8 | Pilgrims | 10 | 368 | 0% (0 of 14 min) | 0% (0 of 46 min) | 0% (0 of 68 min) |
| 8 | Village fairs | 12 | 467 | 0% (0 of 14 min) | 0% (0 of 49 min) | 0% (0 of 87 min) |
| 8 | Hilltop chapels | 12 | 429 | 0% (0 of 14 min) | 0% (0 of 49 min) | 9% (8 of 87 min) |
| 8 | Forest caches | 18 | 683 | 0% (0 of 13 min) | 1% (0 of 24 min) | -7% (-3 of 43 min) |
| 8 | Field sawmills | 20 | 827 | 0% (0 of 12 min) | 0% (0 of 21 min) | 0% (0 of 55 min) |
| 8 | Mossy boulders | 20 | 827 | 0% (0 of 12 min) | -3% (-1 of 21 min) | 10% (5 of 55 min) |
| 8 | Slope sawmills | 25 | 1107 | 0% (0 of 10 min) | 0% (0 of 20 min) | -16% (-6 of 37 min) |
| 8 | Market | 30 | 1459 | 0% (0 of 9 min) | 0% (0 of 20 min) | 0% (0 of 33 min) |
| 9 | Crop rotation | 6 | 203 | 0% (0 of 15 min) | -1% (-1 of 61 min) | -0% (-0 of 102 min) |
| 9 | Honest scales | 8 | 313 | 0% (0 of 11 min) | 0% (0 of 43 min) | 0% (0 of 77 min) |
| 9 | Bell towers | 15 | 590 | 0% (0 of 13 min) | 0% (0 of 34 min) | 0% (0 of 53 min) |
| 9 | Ridge mills | 16 | 635 | 0% (0 of 13 min) | 6% (2 of 29 min) | -1% (-0 of 47 min) |
| 9 | Rich veins | 20 | 827 | 17% (2 of 12 min) | 7% (2 of 21 min) | 15% (8 of 55 min) |
| 9 | Deep quarries | 20 | 827 | 0% (0 of 12 min) | -1% (-0 of 21 min) | 29% (16 of 55 min) |
| 9 | Watermill | 25 | 1107 | 0% (0 of 10 min) | 1% (0 of 20 min) | -10% (-4 of 37 min) |
| 10 | Millraces | 10 | 393 | 0% (0 of 14 min) | 13% (5 of 35 min) | 10% (5 of 48 min) |
| 10 | Deep cellars | 20 | 827 | 0% (0 of 12 min) | -3% (-1 of 21 min) | 6% (3 of 55 min) |
| 10 | Great forests | 20 | 827 | 0% (0 of 12 min) | 5% (1 of 21 min) | 16% (9 of 55 min) |
| 10 | Miners' guild | 25 | 1107 | 0% (0 of 10 min) | -26% (-5 of 20 min) | -2% (-1 of 37 min) |
| 10 | Masons' guild | 25 | 1107 | 0% (0 of 10 min) | -20% (-4 of 20 min) | 2% (1 of 37 min) |
| 10 | Blast furnaces | 30 | 1459 | 0% (0 of 9 min) | 0% (0 of 20 min) | -1% (-0 of 33 min) |
| 10 | Sea chart | 40 | 1809 | 0% (0 of 8 min) | 0% (0 of 20 min) | 0% (0 of 35 min) |
| 10 | Cathedrals | 60 | 2524 | 0% (0 of 8 min) | 0% (0 of 19 min) | 2% (1 of 31 min) |
| 11 | Golden harvest | 20 | 827 | 0% (0 of 12 min) | -8% (-2 of 21 min) | 8% (5 of 55 min) |
| 11 | Foresters' guild | 25 | 1107 | 0% (0 of 10 min) | -4% (-1 of 20 min) | 2% (1 of 37 min) |
| 11 | Grand vaults | 30 | 1459 | 0% (0 of 9 min) | -19% (-4 of 20 min) | -16% (-5 of 33 min) |
| 11 | Giant saws | 30 | 1459 | 0% (0 of 9 min) | 1% (0 of 20 min) | -5% (-2 of 33 min) |
| 11 | Tower mills | 30 | 1459 | 0% (0 of 9 min) | -1% (-0 of 20 min) | -4% (-1 of 33 min) |
| 11 | Abbeys | 80 | 2934 | 0% (0 of 7 min) | 0% (0 of 17 min) | 0% (0 of 28 min) |
| 12 | Fishing docks | 10 and 300 gold | 421 | 0% (0 of 14 min) | 0% (0 of 46 min) | 0% (0 of 68 min) |
| 12 | Farmers' guild | 25 | 1107 | 0% (0 of 10 min) | 10% (2 of 20 min) | 17% (6 of 37 min) |
| 13 | Gold pans | 5 and 200 gold | 214 | 0% (0 of 12 min) | 0% (0 of 70 min) | 0% (0 of 112 min) |
| 13 | Deep shafts | 10 and 500 gold | 421 | 0% (0 of 14 min) | 0% (0 of 46 min) | 0% (0 of 68 min) |
| 13 | Treasure chambers | 25 and 2000 gold | 1246 | 0% (0 of 9 min) | 9% (2 of 19 min) | 5% (2 of 33 min) |
| 14 | Royal charter | 20 and 1000 gold | 946 | 8% (1 of 12 min) | 7% (2 of 21 min) | 19% (11 of 55 min) |
| 14 | Prospectors | 40 and 5000 gold | 2053 | 0% (0 of 8 min) | 3% (1 of 19 min) | 14% (5 of 33 min) |
