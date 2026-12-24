# What each upgrade is worth

Written by `cargo run --release -p hex-sim -- upgrades`; don't edit it. For each upgrade, bots start a run with everything that is cheaper, once without it and once with its first level. The numbers show how much sooner they reach a goal, as an average of 5 players. Differences of a few percent can be chance. The bots don't see what a market is good for, so its upgrades show nothing. They play for at most 8 hours.

| Steps out | Upgrade | Price | Spent before | Core level 3 | Core level 4 | 15 relics |
|---|---|---|---|---|---|---|
| 0 | Blessing | 1 | 0 | 42% (30 of 72 min) | 19% (24 of 130 min) | 27% (86 of 323 min) |
| 2 | Sea chart | 20 | 856 | 0% (0 of 4 min) | 0% (0 of 16 min) | 0% (0 of 28 min) |
| 3 | Block and tackle | 2 | 20 | 0% (0 of 21 min) | -4% (-3 of 81 min) | -0% (-1 of 157 min) |
| 3 | Cleared meadows | 3 | 62 | -4% (-1 of 14 min) | -18% (-13 of 73 min) | 16% (24 of 146 min) |
| 4 | Farmhands | 1 | 3 | 0% (0 of 41 min) | 1% (2 of 108 min) | -1% (-2 of 253 min) |
| 4 | Land rights | 1 | 2 | 8% (3 of 35 min) | 4% (4 of 99 min) | 6% (15 of 240 min) |
| 4 | Lumber mill | 1 | 1 | -1% (-0 of 42 min) | -1% (-1 of 105 min) | 4% (9 of 237 min) |
| 4 | Mason's yard | 1 | 1 | -3% (-1 of 42 min) | -7% (-7 of 105 min) | 1% (1 of 237 min) |
| 4 | Windmill | 1 | 1 | 0% (0 of 42 min) | -2% (-3 of 105 min) | -6% (-13 of 237 min) |
| 4 | Hidden shafts | 2 | 20 | 0% (0 of 21 min) | -8% (-6 of 81 min) | -13% (-20 of 157 min) |
| 4 | Barns | 3 | 62 | 0% (0 of 14 min) | 0% (0 of 73 min) | 0% (0 of 146 min) |
| 4 | Open skies | 4 | 95 | 0% (0 of 11 min) | 0% (0 of 62 min) | -0% (-0 of 100 min) |
| 4 | Mountain quarries | 4 | 95 | 0% (0 of 11 min) | 0% (0 of 62 min) | 0% (0 of 100 min) |
| 4 | Town hall | 5 | 143 | 0% (0 of 10 min) | 25% (13 of 53 min) | 13% (11 of 86 min) |
| 4 | Woodland sawmills | 6 | 188 | 0% (0 of 9 min) | 0% (0 of 42 min) | 0% (0 of 75 min) |
| 4 | Tree planting | 18 | 730 | 13% (1 of 5 min) | 11% (2 of 18 min) | 8% (3 of 32 min) |
| 5 | Apprentices | 1 | 3 | 1% (1 of 40 min) | -2% (-3 of 108 min) | 1% (3 of 219 min) |
| 5 | Pit props | 1 | 3 | -3% (-1 of 41 min) | -2% (-3 of 107 min) | 7% (16 of 241 min) |
| 5 | Carpenters | 1 | 2 | 0% (0 of 42 min) | 1% (1 of 105 min) | -1% (-2 of 237 min) |
| 5 | Volunteers | 1 | 1 | 0% (0 of 42 min) | -1% (-1 of 105 min) | 3% (7 of 237 min) |
| 5 | Castle cellars | 1 | 2 | 2% (1 of 42 min) | 1% (1 of 105 min) | 0% (0 of 237 min) |
| 5 | Better ploughs | 1 | 2 | 2% (1 of 41 min) | 0% (0 of 108 min) | -1% (-3 of 250 min) |
| 5 | Stronger picks | 1 | 2 | 7% (3 of 44 min) | -1% (-1 of 105 min) | -3% (-7 of 234 min) |
| 5 | Better chisels | 1 | 2 | 10% (4 of 43 min) | 0% (0 of 112 min) | -2% (-5 of 236 min) |
| 5 | Taller shelves | 1 | 1 | 0% (0 of 42 min) | -0% (-0 of 105 min) | 0% (0 of 237 min) |
| 5 | Sharper axes | 1 | 2 | 4% (2 of 42 min) | -2% (-2 of 106 min) | 4% (9 of 228 min) |
| 5 | Smelter | 1 | 1 | -5% (-2 of 42 min) | -0% (-0 of 105 min) | 1% (3 of 237 min) |
| 5 | Supplies | 1 | 1 | 16% (7 of 42 min) | 6% (6 of 105 min) | -1% (-3 of 237 min) |
| 5 | Toothed saws | 2 | 20 | 0% (0 of 21 min) | -10% (-8 of 81 min) | -5% (-8 of 157 min) |
| 5 | Bellows | 2 | 20 | -5% (-1 of 21 min) | -9% (-8 of 81 min) | -3% (-5 of 157 min) |
| 5 | Wider sails | 2 | 20 | -2% (-0 of 21 min) | -5% (-4 of 81 min) | 1% (2 of 157 min) |
| 5 | Lookouts | 2 | 20 | 0% (0 of 21 min) | 0% (0 of 81 min) | 0% (0 of 157 min) |
| 5 | Choirs | 2 | 20 | 0% (0 of 21 min) | 0% (0 of 81 min) | 1% (1 of 157 min) |
| 5 | Surveyors | 3 | 62 | 4% (1 of 14 min) | -4% (-3 of 73 min) | 5% (7 of 146 min) |
| 5 | Village churches | 6 | 188 | 0% (0 of 9 min) | 2% (1 of 42 min) | 5% (4 of 75 min) |
| 5 | Field stones | 8 | 276 | 7% (0 of 5 min) | -3% (-1 of 30 min) | 34% (26 of 78 min) |
| 6 | Stonemasons | 1 | 3 | 2% (1 of 38 min) | -6% (-7 of 112 min) | 4% (10 of 241 min) |
| 6 | Wooded slopes | 1 | 3 | 0% (0 of 40 min) | -6% (-6 of 108 min) | -0% (-0 of 219 min) |
| 6 | Mountain paths | 2 | 20 | 0% (0 of 21 min) | -3% (-2 of 81 min) | -10% (-15 of 157 min) |
| 6 | Tavern | 2 | 20 | 0% (0 of 21 min) | -6% (-5 of 81 min) | -5% (-8 of 157 min) |
| 6 | Mountain mines | 5 | 143 | 0% (0 of 10 min) | 3% (2 of 53 min) | 2% (1 of 86 min) |
| 6 | Rock cellars | 6 | 188 | 0% (0 of 9 min) | 0% (0 of 42 min) | 0% (0 of 75 min) |
| 6 | Hillside forges | 7 | 262 | 0% (0 of 5 min) | -1% (-0 of 32 min) | -2% (-1 of 76 min) |
| 6 | Bridge | 8 | 276 | 0% (0 of 5 min) | 0% (0 of 30 min) | 0% (0 of 78 min) |
| 6 | Hillside stores | 10 | 433 | 0% (0 of 4 min) | 0% (0 of 22 min) | 0% (0 of 38 min) |
| 6 | Mountain forges | 12 | 504 | 0% (0 of 6 min) | 0% (0 of 20 min) | 2% (1 of 35 min) |
| 6 | Watchtower | 14 | 639 | 0% (0 of 5 min) | 0% (0 of 17 min) | 0% (0 of 32 min) |
| 7 | Castle vaults | 3 | 68 | 3% (0 of 14 min) | 0% (0 of 74 min) | -1% (-2 of 146 min) |
| 7 | Gold pans | 5 and 200 gold | 163 | 0% (0 of 10 min) | 0% (0 of 53 min) | 0% (0 of 86 min) |
| 7 | Miners' lanterns | 6 | 188 | -2% (-0 of 9 min) | -1% (-1 of 42 min) | -2% (-2 of 75 min) |
| 7 | Iron wedges | 6 | 188 | -2% (-0 of 9 min) | 5% (2 of 42 min) | 8% (6 of 75 min) |
| 7 | Seasoned foresters | 6 | 188 | 7% (1 of 9 min) | 6% (3 of 42 min) | -1% (-1 of 75 min) |
| 7 | Fishing docks | 10 and 300 gold | 466 | 0% (0 of 4 min) | 0% (0 of 22 min) | 0% (0 of 38 min) |
| 7 | Gravel pits | 10 | 433 | -14% (-1 of 4 min) | -3% (-1 of 22 min) | -7% (-3 of 38 min) |
| 7 | Twin saws | 10 | 458 | 0% (0 of 4 min) | -2% (-0 of 22 min) | 2% (1 of 38 min) |
| 7 | Double bellows | 10 | 445 | 5% (0 of 4 min) | 2% (0 of 22 min) | 4% (2 of 38 min) |
| 7 | Hedgerows | 15 | 653 | -20% (-1 of 5 min) | -13% (-2 of 17 min) | -5% (-2 of 32 min) |
| 8 | Full holds | 6 | 188 | 26% (2 of 9 min) | 2% (1 of 42 min) | -4% (-3 of 75 min) |
| 8 | Terraces | 6 | 194 | -7% (-1 of 9 min) | -10% (-4 of 44 min) | -11% (-8 of 78 min) |
| 8 | Sorted stacks | 6 | 188 | 2% (0 of 9 min) | 0% (0 of 42 min) | -1% (-1 of 75 min) |
| 8 | Master builders | 10 | 433 | 5% (0 of 4 min) | 10% (2 of 22 min) | 2% (1 of 38 min) |
| 8 | Deep shafts | 10 and 500 gold | 466 | 0% (0 of 4 min) | 0% (0 of 22 min) | 0% (0 of 38 min) |
| 8 | Stone cranes | 10 | 433 | 0% (0 of 4 min) | 0% (0 of 22 min) | 2% (1 of 38 min) |
| 8 | Pilgrims | 10 | 433 | 0% (0 of 4 min) | 0% (0 of 22 min) | 6% (2 of 38 min) |
| 8 | Village fairs | 12 | 542 | 0% (0 of 6 min) | 0% (0 of 20 min) | 0% (0 of 35 min) |
| 8 | Hilltop chapels | 12 | 504 | 0% (0 of 6 min) | 0% (0 of 20 min) | 0% (0 of 35 min) |
| 8 | Forest caches | 18 | 730 | 0% (0 of 5 min) | 0% (0 of 18 min) | 0% (0 of 32 min) |
| 8 | Field sawmills | 20 | 856 | 0% (0 of 4 min) | 0% (0 of 16 min) | 0% (0 of 28 min) |
| 8 | Mossy boulders | 20 | 856 | -20% (-1 of 4 min) | -3% (-0 of 16 min) | -4% (-1 of 28 min) |
| 8 | Royal charter | 20 and 1000 gold | 955 | -35% (-1 of 4 min) | 9% (1 of 16 min) | 4% (1 of 28 min) |
| 8 | Slope sawmills | 25 | 1221 | 0% (0 of 5 min) | 0% (0 of 12 min) | -1% (-0 of 26 min) |
| 8 | Treasure chambers | 25 and 2000 gold | 1320 | 0% (0 of 7 min) | 0% (0 of 13 min) | 0% (0 of 26 min) |
| 8 | Market | 30 | 1531 | 0% (0 of 6 min) | 0% (0 of 10 min) | 0% (0 of 23 min) |
| 9 | Crop rotation | 6 | 188 | -2% (-0 of 9 min) | -4% (-2 of 42 min) | -4% (-3 of 75 min) |
| 9 | Honest scales | 8 | 306 | 0% (0 of 5 min) | 0% (0 of 30 min) | 0% (0 of 78 min) |
| 9 | Bell towers | 15 | 653 | 0% (0 of 5 min) | 0% (0 of 17 min) | 5% (2 of 32 min) |
| 9 | Ridge mills | 16 | 698 | 0% (0 of 6 min) | 0% (0 of 19 min) | 0% (0 of 32 min) |
| 9 | Rich veins | 20 | 856 | -20% (-1 of 4 min) | 15% (2 of 16 min) | 7% (2 of 28 min) |
| 9 | Deep quarries | 20 | 856 | 0% (0 of 4 min) | -1% (-0 of 16 min) | -3% (-1 of 28 min) |
| 9 | Watermill | 25 | 1221 | 0% (0 of 5 min) | 0% (0 of 12 min) | 0% (0 of 26 min) |
| 9 | Prospectors | 40 and 5000 gold | 1965 | 0% (0 of 6 min) | 0% (0 of 9 min) | 1% (0 of 21 min) |
| 10 | Millraces | 10 | 458 | 0% (0 of 4 min) | 0% (0 of 22 min) | 0% (0 of 38 min) |
| 10 | Deep cellars | 20 | 856 | 0% (0 of 4 min) | 0% (0 of 16 min) | 0% (0 of 28 min) |
| 10 | Great forests | 20 | 856 | 0% (0 of 4 min) | -14% (-2 of 16 min) | -12% (-3 of 28 min) |
| 10 | Miners' guild | 25 | 1221 | -15% (-1 of 5 min) | -2% (-0 of 12 min) | 2% (0 of 26 min) |
| 10 | Masons' guild | 25 | 1221 | -30% (-2 of 5 min) | 0% (0 of 12 min) | 1% (0 of 26 min) |
| 10 | Blast furnaces | 40 | 1761 | 13% (1 of 6 min) | 12% (1 of 10 min) | 5% (1 of 22 min) |
| 10 | Master carvers | 40 | 1761 | 0% (0 of 6 min) | 0% (0 of 10 min) | -1% (-0 of 22 min) |
| 10 | Cathedrals | 60 | 2556 | 9% (1 of 7 min) | -2% (-0 of 10 min) | 8% (2 of 20 min) |
| 11 | Grand vaults | 10 | 453 | 5% (0 of 4 min) | 1% (0 of 22 min) | 3% (1 of 38 min) |
| 11 | Golden harvest | 20 | 856 | 0% (0 of 4 min) | 3% (0 of 16 min) | 1% (0 of 28 min) |
| 11 | Foresters' guild | 25 | 1221 | -15% (-1 of 5 min) | -5% (-1 of 12 min) | -1% (-0 of 26 min) |
| 11 | Giant saws | 40 | 1761 | 0% (0 of 6 min) | 0% (0 of 10 min) | 0% (0 of 22 min) |
| 11 | Tower mills | 40 | 1761 | 0% (0 of 6 min) | 0% (0 of 10 min) | 0% (0 of 22 min) |
| 11 | Abbeys | 80 | 2966 | 0% (0 of 6 min) | 0% (0 of 10 min) | 2% (0 of 17 min) |
| 12 | Farmers' guild | 25 | 1221 | 4% (0 of 5 min) | -5% (-1 of 12 min) | 0% (0 of 26 min) |
