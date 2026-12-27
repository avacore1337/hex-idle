# Notes for an expansion: a second island

For now, buying the Sea chart means you have won (note 48 in `FEEDBACK.md`). This keeps what had been built for a second island, so that nobody has to work it out again. All of it, with the pictures' recipes, is in git at commit `3455438`. None of it was ever balanced.

## What was there
- **The coast,** a map of 127 tiles with more shallow water, less forest and rock, and 5 gold veins. The Sea chart led there.
- **Gold,** which existed only there. What was in store when you set sail came home, and paid for upgrades together with relics. Markets didn't trade it, and nothing mentioned it before you could go there. The code for gold is still in the game.
- **Gold mine,** on gold veins: 3,500 timber and stone and 1,300 metal, makes 0.1 gold per second and has room for 40. Food for upgrades from level 4 on.
- **Fishing docks,** on shallow water: 100 timber and 50 stone, makes 0.8 food per second. The first thing to unlock with gold.

Upgrades beyond the Sea chart:

| Upgrade | Relics | Gold | Does |
|---|---|---|---|
| Gold pans | 5, 8, 12, 18, 25 | 200 to 50,000 | +25% gold each |
| Fishing docks | 10 | 300 | Unlocks them |
| Deep shafts | 10, 16, 25 | 500 to 8,000 | Gold mines cost 20% less each |
| Royal charter | 20, 30, 45, 70, 100 | 1,000 to 150,000 | +50% income of everything each |
| Treasure chambers | 25, 40, 60 | 2,000 to 40,000 | +200% storage each |
| Prospectors | 40 | 5,000 | Gold mines on rich mountain, also at home |

## What the owner wants there
Said on 2026-12-23 and 24, when the second island was still part of the game. Most of it was a "maybe":
- **The core idea:** after setting sail, you replay this map or go to a harder one that pays more. Quick runs against deep runs. (Decision 18 until 2026-12-27.)
- **It feels a bit like the start of island 1 again,** but with more to do. Costs are scaled up for that, and some upgrades for more places to build could move there.
- **More complex boosts,** such as +X to everything of one kind within 2 or 3 tiles, with only one of them on each map.
- **Players know that it is a goal,** and that there is gold to spend at the shrine. A hint says when they have so many relics that it is time to move on.
- **You "finish" map 1 first,** and a later upgrade lets you start on map 2 directly. The map and the shrine are very separate screens, so a goal that you only buy at the shrine felt odd. For now that is fine, because more content comes after it (2026-12-27). Claude's idea for that: a lighthouse or a shipyard that you build on the map.
- **Loading cargo for relics** belongs here.

## What to decide first
- **What rule makes it different?** Scarce stone was one idea, a stretch of desert another (`IDEAS.md`).
- **Do you go back to the first island?** The owner's idea was a wall there that gives more than the second island to whoever pushes through it (ticket "switching between maps" in `TICKETS.md`).
- **Do scouts come along?** They are made for an island that is new every run.
