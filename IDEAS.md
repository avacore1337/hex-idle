# Ideas

Loose ideas, not a plan. Nothing here is decided unless it says so. A good idea sharpens one of the three choices in `DESIGN.md`: which tile next, production or storage, reset now or push on.

**Work** is a rough guess: *data* needs only numbers and a picture, *small* needs a new rule in `core`, *large* needs more than that. All pictures named here are in the KayKit packs we have.

## Buildings

Too far away to think about now. Kept only so that they aren't forgotten.

| Building | Stands on | Does | Why it is interesting | Work |
|---|---|---|---|---|
| Stables | plains | Makes the next claims cheaper | A choice between land and income | small |
| Workshop | plains | Makes upgrades of its neighbours cheaper | Worth it only in long runs | small |
| Granary | fields | Stores a lot, but only food | One of these for each resource makes storage a choice, not just "a warehouse" | data |
| Well | plains, fields | Raises neighbouring farms and churches | Makes churches part of the layout | small |
| Garrison tower | mountains | Counts as several buildings for the town hall | Only together with the town hall | small |
| Shipyard | shallow water, map 2 | Makes the next Sea chart cheaper | A goal for map 2 that leads to map 3 | small |
| Weaver | plains, map 2 | Turns food into cloth, a resource for map 3 | A real production chain. Only if one more resource is wanted | large |
| Monument | plains | Very expensive, gives many relics once per map | A landmark to finish, as the ending in `DESIGN.md` asks for. The owner didn't want it as a fix for castle level 4 | small |

## Land
- **A boost for certain places,** so that building away from the centre is worth more. The owner's idea (2026-12-27): **+50% on the tile of claimed ruins.** Players would take ruins earlier, and it probably doesn't upset the balance much for a normal player. To solve: that tile becomes plains, where nothing that makes a resource can stand. So either the +50% also counts for warehouses, boosters and churches, or any building may stand there. More ideas of this kind are in [`docs/outward.md`](docs/outward.md).
- **A stretch of desert.** The owner's idea (2026-12-25), maybe for map 2. As a place it needs a rule of its own, or it is only land with worse numbers: for example hardly any food or wood, but room for many ruins, so that you cross it instead of settling there. On the first island it would fit at one end of the band between the river and the mountains, or behind the mountain. It needs new pictures.

## Other sources of relics
- **Cargo:** load the ship with goods for relics, such as 1 for each 25,000 of anything, and more each time. The owner wants this for the way to map 2, see `docs/expansion.md`.
- **More to find in ruins:** ticket 20 in `TICKETS.md`, much later.

## Upgrades

### More places to build
The game should start more restrictive and open up bit by bit, so the first upgrades of this kind give back what is taken away at the start. [decided] After those, these could follow. They only need data.
- Churches in forests
- Farms in forests
- Lumberjacks on hills
- Mines on fields, on plains (deep shafts, expensive)
- Warehouses on shallow water (rafts)
- Any building on what used to be ruins

### Different kinds of buffs
| Idea | Effect | Work |
|---|---|---|
| **Good mix** | +3% income for each different type of building you own | small |
| **Fifth level** | Every fifth level of a building counts double | small |
| **Home ground** | Buildings on their best terrain, such as lumberjacks in a forest, make +50% | small |
| **Head start** | Income is doubled for the first 10 minutes of a run | small |
| **Night shift** | Storage fills more slowly while you are away: the soft cap goes to 4× instead of 3× | small |
| **Saved time** | Time that a full store wasted is saved, up to a limit, and speeds the game up later. The owner isn't sure about it, so not now. Nothing is built | small |
| **Two of a kind** | Two buildings of the same type next to each other raise each other by 5% | small |
| **Relic hunter** | The first ruins of each run cost no metal | small |
| **Old roads** | Land you owned in the last run costs half | small |
| **Same as last time** | One button builds what you had in the last run, as far as you can pay. The first visit after a reset takes up to 59 clicks | small |
| **Marching orders** | Scouts with an order are a little faster than those on their own. The owner wants to see how scouts feel first | small |
| **Foreman** | Buys the cheapest upgrade by itself. The automation from D9 | large |

Try to have some for players who rush, like Head start and Old roads, and some for those who push one run for long. The ones that make prices rise more slowly are built. [decided]

### Special ones
- **A button that resets the tree** and gives all relics back, between runs. The owner is open to it (2026-12-27). The game already does this after a large change to the shrine, so it is little work. To decide: is it free, or does it cost something? If it is free, players may swap everything before each run.
- **A harbour from the start** of each run, or one that has more to do.
- **A capstone for each section:** one upgrade at the far end that changes a rule instead of a number. Wood: lumber mills reach two tiles. Stone: quarries also store other things. Faith: the first church of a run is free. Land: you start with six tiles instead of three.
- **Either, or:** two upgrades of which you can only have one. This makes players different from each other, but a wrong pick would hurt. It needs the button above.
- **Upgrades between sections**, which need one from each: wood and stone for "Carpenters and masons", food and faith for "Harvest feast". These use the two-requirement rule that we already have.

## Open questions about the plan
- **The shrine is far bigger than the road to winning.** A player has won after about 260 relics, and most of the shrine is still left by then. So the third clusters are for playing on, or for an expansion.
- **Many upgrades look worthless to the bots.** Part of that is how it is measured. Try them by playing, then make them stronger or merge them. Fewer and clearer upgrades would also be easier to follow than about 80.
- **What makes the coast different?** Each map should have one rule of its own. Warehouses that hold half as much near water, income that goes up and down with the tide, or so little land that every tile counts. It could also be several small islands.
- **Should the home island stay useful?** For that it needs something the coast doesn't have. The Prospectors upgrade does the opposite and brings gold home. Maybe that should come late, or go.
