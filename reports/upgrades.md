# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 43% (28 of 64 min) | 19% (22 of 120 min) | 24% (74 of 311 min) |
| 2 | Sea chart | 20 | 856 | 0% (0 of 5 min) | 0% (0 of 12 min) | 0% (0 of 26 min) |
| 3 | Block and tackle | 2 | 20 | 7% (1 of 21 min) | 1% (1 of 80 min) | 5% (8 of 178 min) |
| 3 | Cleared meadows | 3 | 62 | 3% (0 of 14 min) | -19% (-14 of 74 min) | -13% (-16 of 119 min) |
| 4 | Farmhands | 1 | 3 | 1% (0 of 37 min) | 0% (0 of 102 min) | 1% (1 of 243 min) |
| 4 | Land rights | 1 | 2 | 6% (2 of 31 min) | -1% (-1 of 91 min) | 2% (6 of 237 min) |
| 4 | Lumber mill | 1 | 1 | -4% (-1 of 36 min) | -5% (-5 of 97 min) | 2% (5 of 237 min) |
| 4 | Mason's yard | 1 | 1 | -1% (-0 of 36 min) | -8% (-8 of 97 min) | -2% (-6 of 237 min) |
| 4 | Windmill | 1 | 1 | -1% (-0 of 36 min) | 1% (1 of 97 min) | -3% (-6 of 237 min) |
| 4 | Hidden shafts | 2 | 20 | -4% (-1 of 21 min) | -0% (-0 of 80 min) | -2% (-3 of 178 min) |
| 4 | Barns | 3 | 62 | 0% (0 of 14 min) | 0% (0 of 74 min) | 0% (0 of 119 min) |
| 4 | Open skies | 4 | 95 | 0% (0 of 10 min) | 5% (3 of 72 min) | 1% (1 of 106 min) |
| 4 | Mountain quarries | 4 | 95 | 0% (0 of 10 min) | 2% (1 of 72 min) | -5% (-5 of 106 min) |
| 4 | Town hall | 5 | 143 | -12% (-1 of 10 min) | 31% (19 of 62 min) | 12% (11 of 94 min) |
| 4 | Woodland sawmills | 6 | 188 | 0% (0 of 10 min) | -2% (-1 of 32 min) | 6% (4 of 74 min) |
| 4 | Tree planting | 18 | 730 | -4% (-0 of 5 min) | -5% (-1 of 13 min) | -2% (-0 of 27 min) |
| 5 | Apprentices | 1 | 3 | 2% (1 of 35 min) | 2% (2 of 103 min) | -5% (-10 of 225 min) |
| 5 | Pit props | 1 | 3 | -3% (-1 of 39 min) | 2% (2 of 107 min) | 4% (8 of 238 min) |
| 5 | Carpenters | 1 | 2 | -1% (-0 of 36 min) | 1% (1 of 97 min) | -2% (-5 of 238 min) |
| 5 | Volunteers | 1 | 1 | 0% (0 of 36 min) | 0% (0 of 97 min) | 4% (10 of 237 min) |
| 5 | Castle cellars | 1 | 2 | 2% (1 of 36 min) | 1% (1 of 97 min) | 0% (0 of 238 min) |
| 5 | Better ploughs | 1 | 2 | 0% (0 of 37 min) | -5% (-5 of 96 min) | -0% (-0 of 243 min) |
| 5 | Stronger picks | 1 | 2 | -1% (-0 of 39 min) | -1% (-1 of 106 min) | -1% (-3 of 234 min) |
| 5 | Better chisels | 1 | 2 | 3% (1 of 37 min) | 1% (1 of 105 min) | 2% (4 of 243 min) |
| 5 | Taller shelves | 1 | 1 | -1% (-0 of 36 min) | 0% (0 of 97 min) | -0% (-1 of 237 min) |
| 5 | Sharper axes | 1 | 2 | 7% (3 of 38 min) | -0% (-0 of 102 min) | 3% (6 of 232 min) |
| 5 | Smelter | 1 | 1 | -7% (-2 of 36 min) | -9% (-9 of 97 min) | 1% (3 of 237 min) |
| 5 | Supplies | 1 | 1 | 14% (5 of 36 min) | 7% (6 of 97 min) | 0% (0 of 237 min) |
| 5 | Toothed saws | 2 | 20 | 7% (1 of 21 min) | 0% (0 of 80 min) | 2% (4 of 178 min) |
| 5 | Bellows | 2 | 20 | 9% (2 of 21 min) | 1% (1 of 80 min) | 17% (31 of 178 min) |
| 5 | Wider sails | 2 | 20 | 5% (1 of 21 min) | -5% (-4 of 80 min) | 3% (6 of 178 min) |
| 5 | Lookouts | 2 | 20 | 0% (0 of 21 min) | 0% (0 of 80 min) | 0% (0 of 178 min) |
| 5 | Choirs | 2 | 20 | 0% (0 of 21 min) | 0% (0 of 80 min) | 0% (0 of 178 min) |
| 5 | Surveyors | 3 | 62 | 0% (0 of 14 min) | 3% (2 of 74 min) | 5% (6 of 119 min) |
| 5 | Village churches | 6 | 188 | 0% (0 of 10 min) | 2% (1 of 32 min) | -2% (-2 of 74 min) |
| 5 | Field stones | 8 | 276 | 8% (0 of 5 min) | 6% (2 of 25 min) | 20% (10 of 53 min) |
| 6 | Stonemasons | 1 | 3 | 2% (1 of 36 min) | -6% (-6 of 105 min) | 0% (0 of 239 min) |
| 6 | Wooded slopes | 1 | 3 | 0% (0 of 35 min) | -2% (-2 of 103 min) | 1% (3 of 225 min) |
| 6 | Mountain paths | 2 | 20 | 6% (1 of 21 min) | -8% (-7 of 80 min) | -2% (-4 of 178 min) |
| 6 | Tavern | 2 | 20 | 0% (0 of 21 min) | 3% (3 of 80 min) | 8% (15 of 178 min) |
| 6 | Mountain mines | 5 | 143 | 0% (0 of 10 min) | 12% (7 of 62 min) | -17% (-16 of 94 min) |
| 6 | Rock cellars | 6 | 188 | 0% (0 of 10 min) | 0% (0 of 32 min) | 0% (0 of 74 min) |
| 6 | Hillside forges | 7 | 262 | 0% (0 of 5 min) | 6% (2 of 28 min) | 7% (4 of 60 min) |
| 6 | Bridge | 8 | 276 | 0% (0 of 5 min) | 0% (0 of 25 min) | 0% (0 of 53 min) |
| 6 | Hillside stores | 10 | 433 | 0% (0 of 4 min) | 0% (0 of 17 min) | 1% (0 of 34 min) |
| 6 | Mountain forges | 12 | 504 | 0% (0 of 4 min) | -2% (-0 of 17 min) | -1% (-0 of 30 min) |
| 6 | Watchtower | 14 | 639 | 0% (0 of 5 min) | 0% (0 of 14 min) | 0% (0 of 27 min) |
| 7 | Castle vaults | 3 | 68 | 3% (0 of 14 min) | -1% (-0 of 74 min) | 3% (3 of 119 min) |
| 7 | Gold pans | 5 and 200 gold | 163 | 0% (0 of 10 min) | 0% (0 of 62 min) | 0% (0 of 94 min) |
| 7 | Miners' lanterns | 6 | 188 | -2% (-0 of 10 min) | 2% (1 of 32 min) | 3% (2 of 74 min) |
| 7 | Iron wedges | 6 | 188 | 8% (1 of 10 min) | 3% (1 of 32 min) | 12% (9 of 74 min) |
| 7 | Seasoned foresters | 6 | 188 | -4% (-0 of 10 min) | 11% (3 of 32 min) | 8% (6 of 74 min) |
| 7 | Fishing docks | 10 and 300 gold | 466 | 0% (0 of 4 min) | 0% (0 of 17 min) | 0% (0 of 34 min) |
| 7 | Gravel pits | 10 | 433 | -5% (-0 of 4 min) | -14% (-2 of 17 min) | -5% (-2 of 34 min) |
| 7 | Twin saws | 10 | 458 | 0% (0 of 4 min) | -2% (-0 of 17 min) | -2% (-1 of 34 min) |
| 7 | Double bellows | 10 | 445 | -5% (-0 of 4 min) | 1% (0 of 17 min) | 1% (0 of 34 min) |
| 7 | Hedgerows | 15 | 653 | 8% (0 of 5 min) | 0% (0 of 14 min) | -2% (-1 of 27 min) |
| 8 | Full holds | 6 | 188 | 34% (3 of 10 min) | 10% (3 of 32 min) | 14% (10 of 74 min) |
| 8 | Terraces | 6 | 194 | 8% (1 of 10 min) | 13% (4 of 32 min) | 34% (25 of 73 min) |
| 8 | Sorted stacks | 6 | 188 | 0% (0 of 10 min) | 0% (0 of 32 min) | 0% (0 of 74 min) |
| 8 | Master builders | 10 | 433 | 0% (0 of 4 min) | 3% (1 of 17 min) | -2% (-1 of 34 min) |
| 8 | Deep shafts | 10 and 500 gold | 466 | 0% (0 of 4 min) | 0% (0 of 17 min) | 0% (0 of 34 min) |
| 8 | Stone cranes | 10 | 433 | 0% (0 of 4 min) | 5% (1 of 17 min) | 2% (1 of 34 min) |
| 8 | Pilgrims | 10 | 433 | -15% (-1 of 4 min) | 0% (0 of 17 min) | 10% (3 of 34 min) |
| 8 | Village fairs | 12 | 542 | 0% (0 of 4 min) | 0% (0 of 17 min) | 0% (0 of 30 min) |
| 8 | Hilltop chapels | 12 | 504 | 0% (0 of 4 min) | 0% (0 of 17 min) | 0% (0 of 30 min) |
| 8 | Forest caches | 18 | 730 | -24% (-1 of 5 min) | 6% (1 of 13 min) | 5% (1 of 27 min) |
| 8 | Field sawmills | 20 | 856 | 0% (0 of 5 min) | 0% (0 of 12 min) | 0% (0 of 26 min) |
| 8 | Mossy boulders | 20 | 856 | -4% (-0 of 5 min) | -14% (-2 of 12 min) | -6% (-2 of 26 min) |
| 8 | Royal charter | 20 and 1000 gold | 955 | 4% (0 of 5 min) | 7% (1 of 12 min) | 2% (1 of 26 min) |
| 8 | Slope sawmills | 25 | 1372 | 0% (0 of 6 min) | 0% (0 of 11 min) | 1% (0 of 25 min) |
| 8 | Treasure chambers | 25 and 2000 gold | 1471 | 0% (0 of 6 min) | 0% (0 of 11 min) | 0% (0 of 25 min) |
| 8 | Market | 30 | 1707 | 0% (0 of 6 min) | 0% (0 of 12 min) | 0% (0 of 24 min) |
| 8 | Standard plans | 30 | 1707 | 3% (0 of 6 min) | 2% (0 of 12 min) | -1% (-0 of 24 min) |
| 9 | Crop rotation | 6 | 188 | -2% (-0 of 10 min) | 1% (0 of 32 min) | 0% (0 of 74 min) |
| 9 | Honest scales | 8 | 306 | 0% (0 of 5 min) | 0% (0 of 25 min) | 0% (0 of 53 min) |
| 9 | Mining towns | 10 | 453 | 0% (0 of 4 min) | 2% (0 of 18 min) | 3% (1 of 35 min) |
| 9 | Bell towers | 15 | 653 | 0% (0 of 5 min) | 0% (0 of 14 min) | 4% (1 of 27 min) |
| 9 | Ridge mills | 16 | 698 | 0% (0 of 5 min) | 0% (0 of 13 min) | 0% (0 of 26 min) |
| 9 | Rich veins | 20 | 856 | -8% (-0 of 5 min) | 12% (1 of 12 min) | 8% (2 of 26 min) |
| 9 | Deep quarries | 20 | 856 | -16% (-1 of 5 min) | 2% (0 of 12 min) | 2% (1 of 26 min) |
| 9 | Old maps | 25 | 1372 | 0% (0 of 6 min) | 0% (0 of 11 min) | 0% (0 of 25 min) |
| 9 | Watermill | 25 | 1372 | 0% (0 of 6 min) | 0% (0 of 11 min) | 0% (0 of 25 min) |
| 9 | Prospectors | 40 and 5000 gold | 2171 | 0% (0 of 6 min) | 0% (0 of 10 min) | -1% (-0 of 23 min) |
| 10 | Millraces | 10 | 458 | 0% (0 of 4 min) | 0% (0 of 17 min) | 0% (0 of 34 min) |
| 10 | Quarry towns | 10 | 453 | 0% (0 of 4 min) | 1% (0 of 17 min) | 0% (0 of 34 min) |
| 10 | Forest villages | 10 | 453 | -5% (-0 of 4 min) | -1% (-0 of 17 min) | -1% (-0 of 33 min) |
| 10 | Deep cellars | 20 | 856 | 0% (0 of 5 min) | 0% (0 of 12 min) | 0% (0 of 26 min) |
| 10 | Great forests | 20 | 856 | 0% (0 of 5 min) | -15% (-2 of 12 min) | -7% (-2 of 26 min) |
| 10 | Miners' guild | 25 | 1372 | -13% (-1 of 6 min) | -21% (-2 of 11 min) | -3% (-1 of 25 min) |
| 10 | Masons' guild | 25 | 1372 | -17% (-1 of 6 min) | -28% (-3 of 11 min) | -6% (-1 of 25 min) |
| 10 | Blast furnaces | 40 | 1967 | 0% (0 of 6 min) | 2% (0 of 11 min) | 0% (0 of 24 min) |
| 10 | Master carvers | 40 | 1967 | 0% (0 of 6 min) | 0% (0 of 11 min) | 3% (1 of 24 min) |
| 10 | Cathedrals | 60 | 2972 | -3% (-0 of 6 min) | -38% (-4 of 10 min) | 24% (5 of 20 min) |
| 11 | Storage yards | 6 | 222 | 0% (0 of 9 min) | 0% (0 of 31 min) | 0% (0 of 66 min) |
| 11 | Grand vaults | 10 | 459 | 0% (0 of 4 min) | 3% (1 of 18 min) | 2% (1 of 34 min) |
| 11 | Golden harvest | 20 | 856 | 0% (0 of 5 min) | 2% (0 of 12 min) | 1% (0 of 26 min) |
| 11 | Parishes | 20 | 916 | 0% (0 of 6 min) | 0% (0 of 11 min) | 4% (1 of 25 min) |
| 11 | Foresters' guild | 25 | 1372 | -13% (-1 of 6 min) | -21% (-2 of 11 min) | -3% (-1 of 25 min) |
| 11 | Giant saws | 40 | 1967 | -7% (-0 of 6 min) | -4% (-0 of 11 min) | 14% (3 of 24 min) |
| 11 | Tower mills | 40 | 1967 | 0% (0 of 6 min) | 0% (0 of 11 min) | 0% (0 of 24 min) |
| 11 | Abbeys | 80 | 3562 | 0% (0 of 7 min) | 0% (0 of 14 min) | 9% (1 of 13 min) |
| 12 | Farming villages | 10 | 453 | 0% (0 of 4 min) | -2% (-0 of 18 min) | 0% (0 of 35 min) |
| 12 | Farmers' guild | 25 | 1372 | 0% (0 of 6 min) | 0% (0 of 11 min) | 0% (0 of 25 min) |
