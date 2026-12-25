# Upgrades for deep runs

Written by `cargo run --release -p hex-sim -- deep`; don't edit it. These upgrades make prices grow more slowly. Here each one has all of its levels, on top of everything that costs less than 10 relics and what they grow from (650 relics together). They should save little on the way to the first goal and more on the way to the last. The numbers show how much sooner the bots get there, as an average of 5 players. Differences of a few percent can be chance. They play for at most 48 hours.

| With |  10 relics | 30 relics | 60 relics |
|---|---|---|---|
| None of them | 14 min | 61 min | 160 min |
| Farming villages, 70 relics | 3% (0 of 14 min) | -0% (-0 of 61 min) | -9% (-14 of 160 min) |
| Mining towns, 70 relics | -12% (-2 of 14 min) | -1% (-0 of 61 min) | 1% (1 of 160 min) |
| Old maps, 175 relics | -1% (-0 of 14 min) | 17% (10 of 61 min) | 16% (26 of 160 min) |
| Parishes, 120 relics | -1% (-0 of 14 min) | 0% (0 of 61 min) | 2% (3 of 160 min) |
| Standard plans, 210 relics | 12% (2 of 14 min) | 31% (19 of 61 min) | 21% (34 of 160 min) |
| Quarry towns, 70 relics | 1% (0 of 14 min) | 3% (2 of 61 min) | -1% (-2 of 160 min) |
| Storage yards, 31 relics | -1% (-0 of 14 min) | 0% (0 of 61 min) | -5% (-8 of 160 min) |
| Forest villages, 70 relics | 1% (0 of 14 min) | -1% (-0 of 61 min) | -6% (-9 of 160 min) |
| All of them | 15% (2 of 14 min) | 31% (19 of 61 min) | 31% (49 of 160 min) |
