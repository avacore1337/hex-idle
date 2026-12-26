# Upgrades for deep runs

Written by `cargo run --release -p hex-sim -- deep`; don't edit it. These upgrades make prices grow more slowly. Here each one has all of its levels, on top of everything that costs less than 10 relics and what they grow from (635 relics together). They should save little on the way to the first goal and more on the way to the last. The numbers show how much sooner the bots get there, as an average of 5 players. Differences of a few percent can be chance. They play for at most 48 hours.

| With |  10 relics | 30 relics | 60 relics |
|---|---|---|---|
| None of them | 14 min | 52 min | 155 min |
| Farming villages, 70 relics | 0% (0 of 14 min) | 1% (1 of 52 min) | -3% (-4 of 155 min) |
| Mining towns, 70 relics | 3% (0 of 14 min) | 2% (1 of 52 min) | -3% (-4 of 155 min) |
| Old maps, 175 relics | 9% (1 of 14 min) | 22% (12 of 52 min) | 23% (36 of 155 min) |
| Parishes, 120 relics | -4% (-1 of 14 min) | 18% (9 of 52 min) | 13% (21 of 155 min) |
| Standard plans, 210 relics | 12% (2 of 14 min) | 27% (14 of 52 min) | 29% (45 of 155 min) |
| Quarry towns, 70 relics | -15% (-2 of 14 min) | 6% (3 of 52 min) | -8% (-13 of 155 min) |
| Storage yards, 31 relics | 0% (0 of 14 min) | -1% (-0 of 52 min) | -1% (-2 of 155 min) |
| Forest villages, 70 relics | -3% (-0 of 14 min) | 3% (1 of 52 min) | 6% (10 of 155 min) |
| All of them | 1% (0 of 14 min) | 35% (18 of 52 min) | 40% (63 of 155 min) |
