# Upgrades for deep runs

Written by `cargo run --release -p hex-sim -- deep`; don't edit it. These upgrades make prices grow more slowly. Here each one has all of its levels, on top of everything that costs less than 10 relics and what they grow from (613 relics together). They should save little on the way to the first goal and more on the way to the last. The numbers show how much sooner the bots get there, as an average of 5 players. Differences of a few percent can be chance. They play for at most 48 hours.

| With |  10 relics | 30 relics | 60 relics |
|---|---|---|---|
| None of them | 24 min | 80 min | 207 min |
| Farming villages, 70 relics | -2% (-0 of 24 min) | 5% (4 of 80 min) | 2% (3 of 207 min) |
| Mining towns, 70 relics | 0% (0 of 24 min) | 4% (3 of 80 min) | -3% (-7 of 207 min) |
| Old maps, 175 relics | 3% (1 of 24 min) | 17% (13 of 80 min) | 14% (30 of 207 min) |
| Parishes, 120 relics | 10% (2 of 24 min) | 3% (2 of 80 min) | 2% (5 of 207 min) |
| Standard plans, 210 relics | 14% (3 of 24 min) | 19% (16 of 80 min) | 26% (55 of 207 min) |
| Quarry towns, 70 relics | -3% (-1 of 24 min) | 3% (2 of 80 min) | 4% (8 of 207 min) |
| Storage yards, 31 relics | 0% (0 of 24 min) | 0% (0 of 80 min) | 0% (0 of 207 min) |
| Forest villages, 70 relics | -2% (-1 of 24 min) | 8% (7 of 80 min) | 6% (12 of 207 min) |
| All of them | 18% (4 of 24 min) | 28% (23 of 80 min) | 37% (76 of 207 min) |
