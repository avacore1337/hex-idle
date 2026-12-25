# Upgrades for deep runs

Written by `cargo run --release -p hex-sim -- deep`; don't edit it. These upgrades make prices grow more slowly. Here each one has all of its levels, on top of everything that costs less than 10 relics and what they grow from (613 relics together). They should save little on the way to the first goal and more on the way to the last. The numbers show how much sooner the bots get there, as an average of 5 players. Differences of a few percent can be chance. They play for at most 48 hours.

| With |  10 relics | 30 relics | 60 relics |
|---|---|---|---|
| None of them | 20 min | 83 min | 233 min |
| Farming villages, 70 relics | 2% (0 of 20 min) | -7% (-6 of 83 min) | -2% (-4 of 233 min) |
| Mining towns, 70 relics | 1% (0 of 20 min) | -3% (-2 of 83 min) | 0% (0 of 233 min) |
| Old maps, 175 relics | 6% (1 of 20 min) | 14% (11 of 83 min) | 15% (34 of 233 min) |
| Parishes, 120 relics | 1% (0 of 20 min) | 8% (7 of 83 min) | 18% (41 of 233 min) |
| Standard plans, 210 relics | 2% (0 of 20 min) | 16% (13 of 83 min) | 22% (51 of 233 min) |
| Quarry towns, 70 relics | -24% (-5 of 20 min) | 1% (1 of 83 min) | 6% (13 of 233 min) |
| Storage yards, 31 relics | 0% (0 of 20 min) | 0% (0 of 83 min) | 0% (0 of 233 min) |
| Forest villages, 70 relics | -2% (-0 of 20 min) | 7% (6 of 83 min) | 15% (34 of 233 min) |
| All of them | 10% (2 of 20 min) | 32% (27 of 83 min) | 41% (95 of 233 min) |
