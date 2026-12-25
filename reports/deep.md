# Upgrades for deep runs

Written by `cargo run --release -p hex-sim -- deep`; don't edit it. These upgrades make prices grow more slowly. Here each one has all of its levels, on top of everything that costs less than 10 relics and what they grow from (650 relics together). They should save little on the way to the first goal and more on the way to the last. The numbers show how much sooner the bots get there, as an average of 5 players. Differences of a few percent can be chance. They play for at most 48 hours.

| With |  10 relics | 30 relics | 60 relics |
|---|---|---|---|
| None of them | 12 min | 57 min | 158 min |
| Farming villages, 70 relics | 2% (0 of 12 min) | -2% (-1 of 57 min) | -8% (-13 of 158 min) |
| Mining towns, 70 relics | -11% (-1 of 12 min) | 8% (5 of 57 min) | -5% (-8 of 158 min) |
| Old maps, 175 relics | 0% (0 of 12 min) | 19% (11 of 57 min) | 16% (25 of 158 min) |
| Parishes, 120 relics | 5% (1 of 12 min) | 28% (16 of 57 min) | 1% (1 of 158 min) |
| Standard plans, 210 relics | 2% (0 of 12 min) | 29% (16 of 57 min) | 23% (36 of 158 min) |
| Quarry towns, 70 relics | -2% (-0 of 12 min) | 8% (5 of 57 min) | 2% (4 of 158 min) |
| Storage yards, 31 relics | -2% (-0 of 12 min) | -3% (-2 of 57 min) | -2% (-3 of 158 min) |
| Forest villages, 70 relics | -7% (-1 of 12 min) | 1% (0 of 57 min) | -8% (-13 of 158 min) |
| All of them | 3% (0 of 12 min) | 39% (22 of 57 min) | 39% (61 of 158 min) |
