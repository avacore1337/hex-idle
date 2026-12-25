# Upgrades for deep runs

Written by `cargo run --release -p hex-sim -- deep`; don't edit it. These upgrades make prices grow more slowly. Here each one has all of its levels, on top of everything that costs less than 10 relics and what they grow from (650 relics together). They should save little on the way to the first goal and more on the way to the last. The numbers show how much sooner the bots get there, as an average of 5 players. Differences of a few percent can be chance. They play for at most 48 hours.

| With |  10 relics | 30 relics | 60 relics |
|---|---|---|---|
| None of them | 12 min | 53 min | 151 min |
| Farming villages, 70 relics | 0% (0 of 12 min) | -9% (-5 of 53 min) | -12% (-17 of 151 min) |
| Mining towns, 70 relics | -10% (-1 of 12 min) | 6% (3 of 53 min) | 1% (1 of 151 min) |
| Old maps, 175 relics | -2% (-0 of 12 min) | 10% (5 of 53 min) | 12% (17 of 151 min) |
| Parishes, 120 relics | 5% (1 of 12 min) | 26% (14 of 53 min) | 0% (0 of 151 min) |
| Standard plans, 210 relics | 0% (0 of 12 min) | 24% (12 of 53 min) | 24% (36 of 151 min) |
| Quarry towns, 70 relics | -2% (-0 of 12 min) | 4% (2 of 53 min) | -1% (-2 of 151 min) |
| Storage yards, 31 relics | 0% (0 of 12 min) | -2% (-1 of 53 min) | -1% (-1 of 151 min) |
| Forest villages, 70 relics | -7% (-1 of 12 min) | -9% (-5 of 53 min) | -13% (-20 of 151 min) |
| All of them | 3% (0 of 12 min) | 35% (18 of 53 min) | 30% (45 of 151 min) |
