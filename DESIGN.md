# Hex idle: design

How the game is now. Working title. `CLAUDE.md` lists what the other files are for.

Tags: **[decided]** agreed. **[default]** assumed until someone objects. **[tune]** a starting number that the simulator should change.

**What is decided is the intent, not the number.** A number next to [decided] is how we reach it today, and may change as long as the intent holds.

## 1. The game

You grow one base on a hex map. You choose which tile to take next, what to build on it and what to upgrade. When growth slows, you choose when to reset for permanent upgrades.

The three decisions that must stay interesting:

1. **Which tile next?**
2. **Production or storage?**
3. **Reset now or push on?**

A feature that doesn't sharpen one of these doesn't go in.

**This is not a puzzle game.** Good choices make you faster, but a mediocre strategy must still get there by pushing through. Taking about 4× the expected time is fine. Getting stuck is not. [decided]

**Not in this game:** combat, several bases, multiplayer, real-money purchases, build timers.

## 2. Run rules

### Tiles
- One core base in the middle. Any revealed tile next to owned land can be claimed. [decided]
- **The castle's reach is not a border.** Each step beyond it makes land ×2.5 as expensive. [decided: no hard border; tune: how much] The tile says so.
- Every run starts with a forest, hills and plains tile next to the core. They don't count as claimed, so the first claim still has the lowest price. [decided]
- Free claims from permanent upgrades don't raise the price of later claims. They are the first ones you spend, and only for land in the first two circles. [decided: only for land near the castle; tune: how near]
- Claiming a tile reveals the tiles around it, 2 steps away for now. Each claim costs more than the last. [decided; tune: distance]
- Terrain types: plains, fields, forest, hills, forested hills, bare mountain, rich mountain, ruins, river, ocean, shallow water. [decided: types; tune: list]
- Water and bare mountains block: you see them but can't cross them early on. Later you cross them with a bridge and a mountain pass. See "Water". [decided]
- Terrain limits which buildings a tile accepts. [decided]
- A visible tile shows what can be built on it, also before you own it. Buildings that don't fit aren't mentioned, unless an upgrade could make them fit later: those are greyed out, with what they need. [decided]
- Every building and upgrade shows the numbers it would change, before and after, also before you own the tile. `core` works them out. [decided]
- Neighbouring tiles affect each other, through boosters. [decided]
- Each tile holds **one building**, of any kind. [decided]

### The castle
- The building in the middle is called the castle everywhere in the game. The code and the rest of this file also say "core". [decided: the name]
- The core can be upgraded. Its level decides how far away you can claim land. [decided]
- Each level also raises all income, and the higher levels count as relics when you set sail. [decided: relics; default: income]
- Every run starts at level 1 again. [default]
- It looks different at every level: a small keep, a tower, a fort, a castle, and a castle with walls. [decided: looks by level; default: which]
- Selecting the core or land beyond its reach shows a red line around everything within reach. With the mouse on the core's upgrade, the map shows which land gets its normal price. [decided]

| Level | Cost [tune] | Claim distance | Income | Relics |
|---|---|---|---|---|
| 1 | - | 2 | - | 0 |
| 2 | 1,700 timber and stone | 3 | +10% | 0 |
| 3 | 18,000 timber and stone, 3,300 metal, 2,500 food | 4 | +20% | 1 |
| 4 | 70,000 timber and stone, 17,000 metal, 13,000 food | 5 | +35% | 2 |
| 5 | 275,000 timber and stone, 65,000 metal, 53,000 food | 6 | +50% | 3 |

- **Buildings can need a castle level.** Until then they are greyed out and say which one. The harbour needs level 3. The castle's upgrade shows what the next level allows. [decided]
- The castle gives few relics, 1 for each level from level 3 on, so that ruins stay worth going for. [decided; tune: how many]

Income and relics are totals for the level, not added to the level before. The income adds up with permanent upgrades.

### Buildings
- **Timber and stone are equals.** A level 1 lumberjack and quarry both make 1 per second. Each costs mostly the other resource, 2 to 1, and so do their boosters. What isn't a producer or a booster costs the same of both. [decided: equals, with mirrored prices; tune: the numbers; default: the even split]
- Four resources: timber, stone, metal and food. [decided] Food is needed for core level 3 and up, and for higher levels of lumberjacks, quarries and mines. [default; tune: from level 4]

A building starts with one or two kinds of land, and cheap upgrades at the shrine open up more, one by one. [decided]

| Building | Stands on at first | With upgrades also on | Does |
|---|---|---|---|
| Lumberjack | forest | forested hills | timber, and a little room for it |
| Quarry | hills | rich mountain | stone, and a little room for it |
| Mine | hills, rich mountain | forested hills | metal, and a little room for it. Half as much again on a rich mountain |
| Farm | fields | forest | food, and a little room for it |
| Warehouse | plains | fields, forest | raises the cap of every resource |
| Lumber mill | plains | forest, forested hills | boosts neighbouring lumberjacks |
| Smelter | plains, fields | hills | boosts neighbouring mines |
| Windmill | plains | fields, shallow water | boosts neighbouring farms |
| Watermill | shallow water | river | boosts neighbouring lumberjacks, quarries, mines and farms |
| Mason's yard | plains, hills | | boosts neighbouring quarries |
| Tavern | plains, fields | | boosts everything next to it that makes something, a little. Costs mostly food |
| Town hall | plains, fields | | raises all income for each different type of building next to it. One per run |
| Watchtower, switched off | hills, forested hills | | land up to 2 tiles away can be claimed 1 tile farther than the core allows. No levels |
| Market, switched off | plains | fields | sells what is above its cap for what is below it |
| Harbour | river, ocean | | lets the ship come that ends the run; see "Water" |
| Church | plains | fields | relics: a base for each level, and more over time |

- **Rich mountains are a find.** They look valuable, so they should be, and they were pretty much hills with fewer options before. [decided] Now a mine makes 50% more there, and there are fewer of them. If something else makes them interesting later, that bonus can change. [tune]
- **Forested hills are useless at first.** Nothing can be built there until Wooded slopes opens them for lumberjacks, Hidden shafts for mines, and later Slope sawmills for lumber mills. So those upgrades change which land is worth buying. [decided: useless at first, and opened one building at a time]
- **More places to build are almost free.** Apart from those that open forested hills or rich mountains, they save hardly any time. So they cost 1 relic each, behind a good upgrade of their section, such as Hillside forges behind Bellows. [decided]
- **No land is crowded, and every building has a choice.** [decided] With all upgrades there are at most 8 buildings on one kind of land, and 9 on plains, which are for everything that doesn't make a resource. Each building has at least two kinds, except for the bridge and the pass. [default: the numbers, and which]
- **Each building makes the next one of the same type more expensive**, exponentially. Upgrade costs don't depend on how many you have. Churches get more expensive faster than other buildings, both the next one and each level. [decided: growing price, churches faster; default: upgrades unaffected]
- **Few levels that each do much:** each level makes 1.6 times as much as the one before, and costs 2.5 times as much. Boosters add the same percent for every level. [decided: few and large levels; default: a factor; tune: how much]
- A building can be destroyed for free, leaving an empty tile. Nothing is refunded. [decided]
- **Watchtowers and markets are switched off for now,** with their upgrades, until the game without them is tuned well enough to show whether it needs them. [decided] They are still in `data/buildings.toml`, which says how to bring them back.
- The lumber mill, smelter, windmill and watermill are unlocked at the shrine. [decided for the first two; default]
- The mason's yard, tavern and town hall are unlocked at the shrine, for 1, 2 and 5 relics. [decided: the buildings; default: how they work; tune: numbers]
- **Boosters for one kind of building** all give the same, +15% per level. [decided: the same for all; tune: how much] Those that help several kinds have their own number.
- **Taverns** cost mostly food, to build and to upgrade, so that food has a use. They need nothing after that. [decided]
- **Watchtowers** don't add up, and land claimed with one stays yours without it. [default]
- **Shallow water** can be claimed and built on like land. Other water is only for harbours, bridges and watermills. [default]
- **Markets work by themselves:** they sell a part of the income of everything above its cap. You get half as much for it, split evenly over everything below its cap. If all is full, they do nothing. [default; tune]
- Since a tile holds one building, every kind competes for the same land. That is where the choice comes from.
- Several levels of a building can be bought at once, for the same price as one by one. [decided: multi-buy; default: how]
- Buying and upgrading are instant. [default]

### Soft storage cap [decided: smooth softcaps; tune: curve]

Below the cap, income is 100%. Above it, income falls along a smooth curve, not in steps. A small drop right at the cap is allowed if it plays better.

Each resource has its own cap. Warehouses raise all of them, and each production building raises the cap of what it makes a little. [decided; tune: about a tenth of a warehouse of the same level]

**One warehouse isn't enough past the first few levels,** unless upgrades make up for it. How many to build, and how many other buildings instead, is a choice. The storage upgrades at the shrine have a purpose, preferably also early on. [decided] A level more costs 3.2 times as much, and 2.5 times for other buildings, but adds only 2.1 times as much room. So a second warehouse soon gives more for the price than another level of the first, and the tile is what it costs. **High levels are for later runs:** [decided] without upgrades from the shrine, level 6 costs 90% of what fits before it, and level 7 more than fits. Carpenters (cheaper warehouses) and more room get you there.

**A price that doesn't fit** has a ▾ next to the resource, as long as you don't have enough of it. Its tooltip says how much fits, whether saving up is only slow (more than the cap) or impossible (three times the cap or more), and that warehouses give more room. [default: how it looks]

Caps are rounded down to whole units.

Starting curve: `income × ((3 × cap - stock) / (2 × cap))²`, and zero from 3× cap.

| Stock | Income |
|---|---|
| Up to 1× cap | 100% |
| 1.5× cap | 56% |
| 2× cap | 25% |
| 2.5× cap | 6% |
| 3× cap and above | 0% |

Offline time follows the same rules at full speed, so storage is also what limits offline gains. There is no separate offline limit. [default] The game catches up when the page was closed, the computer slept, or the tab was in the background, and then shows what came in. [decided] More than 30 days at once count as 30.

### Scouts [decided: scouts, their own tree; default: how; tune: all numbers]
- A scout is unlocked at the shrine, for 5 relics after spending 8. Without one, the game doesn't mention them.
- **By itself it explores**, and digs in ruins on the way. Of the spots within 4 steps from which it sees something new, it takes the quickest one to walk on, so the one nearest to your land. If there is none, it goes to the nearest one farther off. [decided: the quickest spot around it; tune: 4 steps] It finds **loose relics** there, which nobody else can get. It doesn't need the land for that.
- **Loose relics count once they are home**, on your land. What a scout still carries is lost when you set sail, and the game warns about that.
- **Orders** make it better, and are never needed: send a scout to one tile, or to all ruins you know. Three can wait for each scout. Into the fog works too: it goes on exploring there. "Move" sends one scout of your choice, right away and instead of its last order. [decided] What it carries comes home after that, or on the way if that leads over your land, and what it was digging out stays in the ruin. [default] Between two tiles, a scout that you send turns around if that is quicker.
- **Without orders** it first fetches from ruins up to 6 steps away, then explores, and then fetches from all other ruins that it can reach. So in the end everything is home. With Swimming it does all of that on its own side first, and only then swims across. [decided: everything comes home; default: the order]
- **That can be switched off**, and then scouts only follow orders. [decided] The choice stays for later runs.
- Walking and digging take time, and further relics of the same ruin take longer each. So that it is clear why some ways are slower, each tile shows its own time while you choose where a scout should move, in blue where it swims. Ruins with loose relics stand out then, and show with a shovel how long digging out the next one takes. A tile also says how long sending one there takes, and how much of that is digging. [decided: times on the tiles, as a trial; default: the rest]
- **With an order they can be faster,** with the upgrade Marching orders, until what they found is home. [decided: faster with an order; default: also on the way home]
- **A step takes 40% longer for each tile that it is away from your nearest land,** so claiming land makes scouts faster. [decided: slower far from your land; tune: how much]
- **Scouts don't walk on water,** not even where it's shallow, unless you own the shallow tile. [decided: no water; default: the shallow part] They cross the river over a bridge or with Swimming. **Swimming takes three times as long** as walking, a bridge doesn't, and they pick the way that is quickest. In the water they sink to the waist, or to the belly of the horse. [decided] They cross bare mountains over a pass or with Climbing gear. Nothing gets them into the ocean. A scout that is cut off, because its bridge is gone, takes the shortest way home over anything. [default]
- **Their upgrades** make them faster, more, see further, carry more, and find more far away.
- All of it runs on timers, so time away counts in full.

### Water and mountains [decided: river, ocean, harbour, bridge, mountain pass]
- **Ocean** surrounds the whole island. It doesn't count as land, and is only good for a harbour. You see it once you get near the coast, so the size of the island stays a surprise. [decided: ocean; default: how it is revealed]
- **A river runs through the island**, from ocean to ocean, and cuts one side off. All of this water is connected. Shallow water, which counts as land, lies along the near bank. [decided: river, one side cut off; default: shallow water]
- **A range of bare mountains** cuts off the other side, so that at first you can only grow sideways. Nothing can be built on them but a mountain pass, at least until the Sea chart is reached. [decided] There are none anywhere else on the island. [default]
- At its nearest point the river is 3 tiles from the core, and the mountains are 4. Both always lie in the same place. [decided: not too far away; tune: numbers]
- Both far sides are worth wanting: the ruins there pay more. The nearest ruins are on your side, so the first reset works without crossing. [default]

| | Stands on | Does |
|---|---|---|
| **Harbour** | river or ocean | Setting sail needs it, on top of the minimum number of relics. One per run |
| **Bridge** | river | You can claim the land next to it, also on the other side. No limit, but each one costs far more |
| **Mountain pass** | bare mountain | The same for the mountains. Costs about 5 times what a bridge does |

- You claim the water first, like any other tile, and that makes the next claim more expensive. This is one rule for the whole map. [decided for the bridge; default: the harbour follows the same rule]
- **You can surrender an empty tile**, which makes the next claim cheaper again. You get nothing back for it. [decided: undoing a choice; default: no refund] It must not cut off other land of yours. [decided] The land you start with and claimed ruins stay yours, or else the land on the way to ruins would only be borrowed. [default]
- Water next to your land is never too far from the core, because the ocean lies beyond what any core reaches. [default]
- Water that you own leads nowhere. Only from land or a bridge can you claim the next tile. [default]
- The harbour needs core level 3, and is cheap compared to it: a goal, not another wait. It costs 3,000 timber and stone, has no levels, and can be moved by destroying it. Land can't be claimed from it. [default; tune: price]
- The bridge and the pass are the first two goals at the shrine. The bridge has no levels. There is no limit to how many you build, but each has to be a choice that matters. So the first one is a bit expensive for where you are, and each further one costs several times as much as the last. [decided] The first costs 20,000 timber and stone and 4,000 metal, a little more than castle level 3, and each next one ×6. [tune] With today's river nobody needs a second one. [the owner's guess]
- A bridge has to lead to land that you can't claim yet, so you can't waste it. Destroying it doesn't take land away. [default]

### Reset: setting sail
- A ship ends the run. It needs a harbour, see "Water". Both the harbour and the relics panel have the button for it. [decided]
- **A run must be worth a minimum number of relics before it can end.** [decided] 3 the first time, then 1 more each time, up to 9. [decided: it rises slowly and stops; tune: numbers] It is a nudge against tiny runs forever, and must never force long ones. If there are still too many quick runs, hints and goals are the answer, and not a higher minimum. [decided] Core level 3 gives 1 and the two nearest ruins 3, so that is how a first run usually ends. This keeps new players from resetting too early, and everyone from resetting again and again for a few relics. Until then the button is hidden, and a line beside the relics says how many are needed. The tutorial says it too, at the ruins and before the second run.
- Clears the run: tiles, buildings, resources, faith. Keeps relics, permanent upgrades and unlocked maps. [decided]
- **Relics** are what a run earns. They come from the core's level, ruins and churches, not from total production. [decided]
- Order: see what you would get, confirm, spend relics at the shrine, choose a map, start. You can always look at the shrine, but only buy between runs. [default]

**Churches** give relics in two ways: [decided; tune: numbers]
- **Base:** each level gives relics at once: 1 for level 1, 2 more for level 2, 3 more for level 3. Only churches that still stand count, so destroying and rebuilding one gains nothing.
- **Over time:** churches make faith. Each relic in a run needs more faith than the one before, exponentially. A long time away therefore gives a few more relics, not a pile.
- Churches are far more expensive than other buildings, because they shouldn't be the main source of relics in the first few runs. Ruins and the core are. Long runs are church runs. [decided; tune: numbers]
- The UI shows the relics you have and what this run would give, as two numbers. Everything else is in a box on mouseover: how much comes from the core, churches, ruins and faith, and how much faith and time the next relic needs. Resources work the same way: what you have and what fits, and a small arrow while less comes in. [decided: compact] Faith has a line there too, with how much there is towards the next relic. [decided] It is there from the start, like metal and food, so that nothing moves when the first church is built. [decided]

**Ruins** are places on the map, a few rings out. First you claim the land, then the ruins themselves, with a button that shows what you get: relics when you set sail, in every run. [decided; default: every run]
- The farther from the core, the more relics, and the more metal it costs. [decided; tune: numbers]
- The metal is there so that sailing again and again to the nearest ruin doesn't pay. [default]
- Afterwards the tile is plains, for this run. [decided]
- **A building on claimed ruins is 30% better.** [decided] That makes them worth taking earlier, and building away from the centre worth more. It counts for the room of a warehouse, the faith of a church and what a booster gives its neighbours, on top of everything else. A town hall gains nothing. [default] The number is `ruins_bonus` in `data/economy.toml`.
- There are eleven, always at the same distances but in other places every run. [default]
- Most also have loose relics for scouts. You can claim ruins before the scouts have been there, and they stay until the scouts are done. [default]
- The big map is there to give choices, and mostly for when you have many upgrades. A first run uses only a part of it. [decided]
- **There is one kind of ruins,** with one name and one picture. [decided] What they pay depends on where they are: [default]

| Where, in steps from the core | Relics [tune] | Loose, for scouts | Metal [tune] |
|---|---|---|---|
| 3 and 4 | 1, 2 | - | 800, 8,000 |
| 5 to 9 | 2 to 4 | 1, and 2 from 7 on | 50,000 to 1,000,000 |
| 4 and 7, across the river | 5, 6 | 2 each | 100,000 and 400,000 |
| 6 and 8, behind the mountains | 8, 10 | 1, 2 | 500,000 and 1,500,000 |

- **The nearest ones across the river and behind the mountains are right on the other side,** so you see them before you can get there. [decided: rules for where they are; default: these]

### Permanent upgrades: the shrine
- A tree, bought with relics. Some upgrades are bought once, others many times at a growing price. [decided]
- **Between runs, "Reset upgrades" in red takes back all upgrades** for free and gives back all relics and gold that were really paid for them. It asks first. The Sea chart stays bought, so a reset never undoes winning. [decided] What is given back no longer counts as spent, so the goals wait again. The 80 of the Sea chart still count. [default]
- It looks like a tree on a hex grid: the shrine in the middle and one section per theme. An upgrade stays hidden until you have a level of one that it grows from. [decided]
- **Four are recommended:** the one in the middle, and then the lumber mill, the mason's yard and the smelter. [decided] They have a golden edge until you have them, and the box says so too. [decided: highlighted; default: how]
- **An upgrade that unlocks a building says what it does:** what it makes or does for others, and where it stands. The map says the same where you can build it. [decided] The numbers come from the data.
- **The shrine comes alive as you buy.** [decided; default: how] In the middle is an island that grows from a single shrine into a small town. Behind each section is one large picture of what it is about, such as planks or a metal bar. The tiles under and around the upgrades have the colour of their section, mixed where two meet, and light up around what you own. After setting sail, a ship brings the relics, and they fly to the counter.
- **Each section has clusters.** The first one is near the middle, and one or two more are farther out, each clearly more expensive. In most of them, everything grows from one upgrade, such as +25%, +40% and +100% stone. Thick lines join the clusters. [decided]
- An upgrade can need several others, and can grow sideways. [decided]
- Dashed lines show where something hidden grows from an upgrade, so you know which ones are the last. [decided]
- **Three goals next to the middle:** the bridge, the mountain pass and the Sea chart. They show up one at a time, each once you have the one before, with a line between them like all other upgrades. [decided] The bridge comes with the first upgrade. They are larger than the others, and say what they need. [default]
- **Few directions at the start:** only wood, stone, metal, land and the first goal grow from the middle. Food, storage, faith and scouts grow from those. [decided: fewer than ten; default: which]
- Starting supplies may pay for things that give relics. Sailing again and again at once still doesn't work, because each run must be worth more relics before it can end. [decided]
- **Each upgrade is worth its price when you can first afford it.** [decided] `cargo run --release -p hex-sim -- upgrades` measures how much time each one saves then, and writes [`reports/upgrades.md`](reports/upgrades.md).
- **One cheap upgrade leads into each section**, so it is clear which is which. There is free space between the clusters; not every place has to be filled. [decided]
- The ground behind each section has its own colour. [decided]
- You drag and zoom the tree like the map, and it never moves by itself. [default]
- Colours show the status: blue is complete, green can be bought, red is too expensive, grey needs something else first. [decided]
- Each upgrade grows from the one that leads to it most logically. [decided]
- **In the middle is one central upgrade** that speeds up the whole game noticeably. [decided] It costs 1 relic and gives +50% income of everything. [tune] It is the first one to buy. [default] The 4 relics of a first run leave 3 for a real choice. [default; tune]
- **The first batch of important upgrades is priced to match what a first run gives**, so that a first reset clearly pays off. [decided; tune: numbers] The four recommended ones cost 1 relic each, and a first run gives about 4.
- The first run has no lumber mill or smelter. [decided]
- Levels of one bonus add up, and so do all upgrades for the same thing: +25%, +40% and +100% give +165%. [decided]
- **Upgrades for deep runs make prices rise more slowly:** for one more building of the same kind (one upgrade per section), for land, and for levels. The first of anything costs the same as before, so a short run gains little and a deep one a lot. [decided; tune] Each takes its percent off what a step adds: 20% off ×1.5 makes ×1.4. Their levels add up. `cargo run --release -p hex-sim -- deep` measures them and writes [`reports/deep.md`](reports/deep.md).
- **Discounts multiply** instead: each one takes its percent off what is left, rounded to whole percent. They count for building and for upgrading, and the text says so. [decided]
- **Wood, stone, metal and food start with their booster** for 1 relic, and the income upgrades come after it. Better boosters give +5% for each level of the building, and double in price: 2, 4, 8, then 10, 20, 40, then 40, 80, 160. [decided: the booster first, and prices that rise fast; tune: numbers] The prices assume two boosters next to each producer. [tune] [`SHRINE.md`](SHRINE.md) says when each upgrade is expected and what it should give.
- A summary lists all bonuses in total and everything unlocked. It is shown at the shrine, and during a run when the mouse is over "Bonuses" next to the Shrine button. [decided]
- All flat multipliers together stay at or below ×20. [tune]

| Section | First cluster, 1 to 5 relics | Second, from about 5 | Third, from about 25 [all tune] |
|---|---|---|---|
| Wood | **Lumber mill**, +25% timber, stronger mills, cheaper lumberjacks, lumberjacks on forested hills, mills in forests | **+40%**, mills on forested hills, stronger mills | **+100%**, cheaper lumberjacks, stronger mills. In this and the next four, prices of the same kind rise more slowly |
| Stone | **Mason's yard**, +25% stone, stronger yards, cheaper quarries, quarries on rich mountains | **+40%**, stronger yards | **+100%**, cheaper quarries, stronger yards |
| Metal | **Smelter**, +25% metal, stronger smelters, cheaper mines, mines on forested hills, smelters on hills | **+40%**, stronger smelters | **+100%**, cheaper mines, stronger smelters |
| Food | **Windmill**, +25% food, tavern, stronger windmills, cheaper farms, farms in forests, windmills on fields | **+40%**, watermill, stronger watermills, watermills on the river, windmills in shallow water | **+100%**, cheaper farms, stronger windmills |
| Storage | **+40% storage**, the castle is also a warehouse, cheaper warehouses, warehouses on fields | **+60%**, a better warehouse in the castle, warehouses in forests | **+150%**, a much better warehouse in the castle |
| Land | **starting supplies**, see further, free claims, cheaper land | **much larger supplies**, cheaper core levels | prices of land and of levels rise more slowly |
| Scouts | **a scout**, faster walking and digging, faster with an order, further sight, farther ruins without orders | **a second scout**, larger bags, rumours of ruins, trails that make land cheaper, climbing | **a third scout**, more loose relics far away, horses |
| Faith | **cheaper churches**, +50% faith, churches on fields | **+1 relic per church**, +200% faith, the faith for each further relic rises more slowly | **even cheaper churches**, +400% faith, the price of the next church rises more slowly |

- **The castle as a warehouse:** with Castle cellars, for 2 relics, the castle is also a warehouse, with room for about what its level costs. [decided] That is a warehouse of level 1, 2, 5, 7 and 8 for castle level 1 to 5: `warehouse_level` in `data/economy.toml`. [tune] It costs no land and grows with the castle. [decided] Castle vaults (+1 level, three times) and Grand vaults (+2 levels, three times) make that warehouse better than the castle's level. [decided: levels; tune: how many and prices] Everything that gives warehouses more room counts for it too. [default]

### The tutorial
- One step at a time, in a card in the corner of the map: a short text, how far you are, and a dashed line around the tiles where it can be done. The button for it stands out too. [decided: a tutorial system; default: how]
- **First run:** lumberjack, quarry, warehouse, claim land, a level 2 building, core level 2, mine, farm, a level 4 warehouse, a level 3 mine, core level 3, two ruins, a harbour, set sail. **At the shrine:** the central upgrade, the three other recommended ones, then a new run. [decided: it says what to do there] When the relics don't pay for all three, the rest waits for the next visit. The card is beside the shrine, or below it on a phone, so that it covers nothing.
- **Hints** come up the first time something matters, and can be clicked away: a full store, lumber mills, churches.
- The last step has a Finish button instead, which closes all steps but keeps the hints. A recommended upgrade that is still missing then only has its golden edge. [decided: the button; default: the rest]
- A step that is already done is skipped. Nothing blocks the player, who can ignore the card or hide it, and show it again later. What they do meanwhile still counts.
- The steps are in `data/tutorial.toml`, and `core` decides which one it is. Somebody who only does what it says reaches the second run after a bit more than 3 hours. Everyone who also buys other things is much faster: the bots take about 1½ hours.

## 3. The island

- **One island for now.** [decided] A second one comes as an expansion, when we run out of fun things here. [`docs/expansion.md`](docs/expansion.md) keeps what was built for it.
- It is round, 9 steps in every direction, 271 tiles. [decided: larger; tune: size]
- **Another layout in every run.** The first run always has the same one, and later ones take turns among 20 that were checked. [default] So no memorized opening works every time.
- **What stays the same:** the two rings around the core, the course of the river and the mountains, how much of each terrain there is at each distance, and the distances of the ruins. [default] So no layout is much better than another.
- Fog covers everything again after setting sail. [default]

**The end** [decided]: buying the Sea chart wins the game. A popup says how long it took and that this is the end of what has been made, for now, and the game goes on if you like. **Whoever builds something beyond it moves the popup** to the new last thing, in the same change: `win = true` in `data/upgrades.toml`, and the text in `web/src/WonCard.vue`. [decided] A game that was already won then needs a new game, or code for it: it remembers its first victory, so the popup wouldn't open again, and "Reset upgrades" would take the Sea chart without giving back its relics. The aim for somebody who looks in three times a day is 12 to 14 runs, in 4 to 7 days. [tune]

## 4. Architecture

Rust core, WASM in the browser, TypeScript with Vue for panels and Pixi for the map. [decided]

```text
crates/core   pure simulation: no I/O, no clock
crates/sim    native CLI: bots, parameter sweeps, Parquet output
crates/wasm   thin wasm-bindgen wrapper
data/         terrain, buildings, maps, upgrades, costs
web/          Vue + Pixi
web/art/      how the map's pictures are made
xtask/        verify
```

### State

```text
Game { version, meta, run }
meta  permanent upgrades and what they cost, relics, revealed tiles per map, a run that replaces a lost one
run   what it started with, whether it has ended, map id, seed, tick, tiles, the land it started with, core level, claimed ruins, resources, faith, total_produced
```

### API

```text
new(map, seed) | open(text, lifeline) | save() -> text | lifeline() -> text
dispatch(action) -> Result<Diff, Reason>
advance(ticks)   -> Diff
```

Everything crosses the boundary as JSON. Amounts are exact decimals in text, such as `"1.5"`.

A save is JSON in the browser's storage. Only the newest tab plays and saves; older tabs stop and offer to take over. When a player exports it, it becomes gzip + base64 text, as in the owner's other games. The settings can copy that text or download it as a file. Importing reads that text, and dev builds also accept plain JSON. [decided]

A save holds the run's tile layout, so changing `maps.toml` doesn't break old saves, and every action so far, so any save can be replayed from the start of its run. If the rules or numbers have changed since, the replay says that it ends differently.

**When a save can't be loaded** [default], `open` in `core` goes on with as much as possible. The same goes for a save that the player pastes:
1. **Only the run is broken**, or the save is from another version: the upgrades and relics stay, and a new run starts.
2. **The upgrades are broken too**, or one no longer exists: everything they cost comes back as relics and gold. The player is at the shrine and buys upgrades before the new run starts.
3. **Nothing can be read:** a new game, and the card says so.

- **The new run** has the same map and seed, and starts with everything the old one had produced, also above the cap. It gives no relics for the old one. A run that was over gives nothing, because it was already paid out. If the old map is locked again, the next run on any map gets it all.
- **The lifeline** is a small text next to the save: relics and gold earned in total, how often the player set sail, their best castle level, the maps they have been on, and the map, seed and production of the run. Its fields never change their name or meaning. New ones may be added.
- **Earned is what isn't spent plus what the upgrades really cost**, which the save counts because prices change. For games from before that, today's prices decide once.
- **The browser keeps two copies:** the last save that couldn't be loaded, and the one from when the player last set sail. If there is no room left, the copies go before the game does. The broken save itself also stays in place until the player plays on or has read the card, so undoing a change to `data/` brings the game back.
- **After a big change to the shrine**, raise `refunds` in `economy.toml` by 1, and everybody gets their relics back as in step 2.
- **After a change to the format**, add a save to `crates/core/tests/saves/` and to the list in `crates/sim/tests/saves.rs`. The names under `meta` that `rescue.rs` reads should stay.

The number of calls may grow, but should stay around five.

Actions: `Claim`, `Build`, `Upgrade`, `Destroy`, `ClaimRuins`, `SetSail`, and between runs `BuyUpgrade`, `ResetUpgrades` and `StartRun { map }`.

### Invariants

1. **Ticks only.** 10 per second. The web shell converts real time to ticks, carries the remainder, and clamps negative time to zero.
2. **Integers only.** `i64` in millionths of a unit. No floats in `core`. Growing costs come from integer tables generated by `xtask` and checked in.
3. **Every tick is stepped.** There is no skip-ahead. A tick uses the stock at its start to find the income on the soft cap curve.
4. **No hidden order.** `BTreeMap`, not `HashMap` iteration. No `usize` in saves or hashes.
5. **No rules in the UI, dev panel included.** The core returns costs, affordability and the reason something is locked.
6. **Every save has a version, and a broken one never costs the player their progress.** Until the game has players, the format may change without reading old saves in full. Relics, gold and what the run had produced always come back. [decided]

## 5. Starting numbers [tune]

| Item | Value |
|---|---|
| Starting stock | 160 timber, 160 stone: a lumberjack, a quarry, a warehouse and the first claim |
| Core income | 1 timber/s, 1 stone/s |
| Claim cost | 55 timber + 55 stone, ×1.26 each, and ×2.5 for each step beyond the castle's reach |
| Lumberjack | 14 timber + 29 stone, 1/s |
| Quarry | 29 timber + 14 stone, 1/s |
| Mine | 45 timber + 45 stone, 0.32/s. On a rich mountain 50% more |
| Farm | 35 timber + 17 stone, 0.6/s |
| Income of a level | ×1.6 per level, for the four above |
| Warehouse | 60 timber + 60 stone, ×3.2 per level. Upgrades from level 3 on also cost metal, starting at 120 |
| Lumber mill | 40 timber + 75 stone, +15% per level to each neighbouring lumberjack |
| Mason's yard | 75 timber + 40 stone, +15% per level to each neighbouring quarry |
| Smelter | 65 timber + 65 stone, +15% per level to each neighbouring mine |
| Windmill | 60 timber + 60 stone, +15% per level to each neighbouring farm |
| Watermill | 140 timber + 140 stone + 50 metal, +12% per level to every neighbour that makes something |
| Tavern | 30 timber + 30 stone + 140 food, +6% per level to every neighbour that makes something |
| Town hall | 80 timber + 80 stone, +2% to all income per level and type of neighbour |
| Watchtower, switched off | 1,400 timber + 1,400 stone + 170 metal, ×3 for each one you have |
| Market, switched off | 200 timber + 200 stone + 65 metal + 65 food. Each level sells 10% of the income, for 50% of the amount |
| Harbour | 3,000 timber + 3,000 stone. No levels. Needs castle level 3 |
| Food for higher levels | lumberjacks and quarries from level 4, starting at 120 food. Mines at 140 |
| Next building of the same type | ×4 for each one you have, against ×1.26 for land. Not for churches, watchtowers and bridges. [decided: much faster than land; tune: how much] |
| Upgrade cost | ×2.5 per level, from the price of building it. The same step every time, also to level 2. [decided: no odd jump; tune: how much] Not for churches. At most level 25 |
| Cap, per resource | 330 + warehouses + production buildings. Warehouses: level 1 adds 600, and each further level adds ×2.1 what the one before added. That is about 22,000 at level 5 and 433,000 at level 9. A lumberjack, quarry, mine or farm adds 65 at level 1, growing the same way, for its own resource only |
| Church | 39,000 timber + 39,000 stone + 12,500 metal, ×5 for each further church and ×6 per level. 0.012 faith/s per level |
| Faith per relic | 20 for the first in a run, ×1.5 for each further one, or down to ×1.2 with Hymns |
| Mountain pass | 100,000 timber + 100,000 stone + 20,000 metal, ×6 for each one you have |
| Ruins | the metal pays for 1 to 4 relics on the near side, 5 and 6 across the river, 8 and 10 behind the mountains. In `data/terrain.toml` |
| Scouts | 2 minutes a step on your land, and 40% more for each tile away from it. Swimming takes three times as long. The ruins behind the mountains have 3 loose relics each. Digging takes 10 minutes for the first loose relic in ruins, 20 for the second, and so on |
| Upgrade prices | in `data/upgrades.toml` |

**Warehouse capacity grows much slower than its cost** (×2.1 and ×3.2). With ×2.5, one warehouse was still enough. When both grew alike, the owner never needed a second warehouse. In the rough simulation, much slower growth meant filling most slots with small ones. Like this the bots build 3 on about 50 tiles.

**One more of the same kind costs ×4.** Land grows by only 1.26, but every claim does that, whatever you build on it. With four kinds of buildings, a fourth of the claims go to each. So a kind has to grow by about 1.26 four times over, which is 2.5, before it matters as much as land. At ×1.8 the bots still reached everything at nearly the same times. At ×2.6 two of the five careless ones needed 17 and 18 hours for their first 4 relics.

## 6. Balance targets

### What the bots show now

Measured on 2026-12-26, with the larger island, scouts, three goals, and bare mountains only as the wall. `cargo run --release -p hex-sim -- report` lets several bots play and writes [`reports/pacing.md`](reports/pacing.md), with the targets below. `cargo run --release -p hex-sim --example balance` measures scouts and goals on the 20 islands. Run both again after changing numbers. What stands out:

- **After the first part of the balance pass (2026-12-31):** the first 4 relics take the good player 1h 39m. Somebody who looks in, and is there 14% of the time, wins after 3½ to 4 days and 16 runs. Always there it is 23 hours and 22 runs, and with breaks of an hour 44 to 49 hours. Careless players need 5 times as long as the best one for the first relics. The points below are from before that.
- **The way to winning** takes players who look in three times a day 13 to 16 runs and 4½ to 6 days. Somebody who never stops playing needs about 28 runs and 24 to 26 hours.
- **The goals,** looking in three times a day: the bridge in run 5 or 6, the pass in run 8 to 10, the Sea chart at the end.
- **What the goals give** in a run of 12 hours, with about 90 relics of upgrades: 62 relics without either, 69 with the bridge, 78 with both. In 4 hours it is 37, 42 and 46. So the bridge earns its price back in about 3 runs, and the pass in 4 long ones or 8 of 4 hours.
- **Scouts help most at the start of a run.** One scout with orders brings 6 relics in 4 hours, and 2 without orders. After 8 hours it is 8 either way. In the end they fetch everything within reach, so more or faster scouts only bring it sooner. Deep digging is the exception, with 10 more.
- **The first run:** 4 relics after 66 minutes, from core level 3 and the two nearest ruins. That is also the most relics per hour. The searching bot, which knows the whole map, needs 26.
- **Wood and stone:** neither is always the scarce one any more. Which one it is differs from run to run. Metal is hardly ever what a bot waits for, also with smelters at 10%.
- **Production-heavy play** is 14% faster to the first 4 relics, 57 minutes against 66. Production buildings add some room of their own, and a player can save up to beyond the cap. Being away is what makes warehouses useful, and these bots are never away.
- **Storage-heavy play** is by far the slowest, because that bot values room more than income. It builds 7 warehouses, and the good player 3.
- **Churches** give more than half of the relics in a long first run: 14 of 24 after 12 hours, and 50 of 63 after 48. That is fine: long runs are church runs.
- **Short runs pay best for somebody who never leaves:** 44 minutes on average, and 843 relics in two days. Runs of an hour bring 545 and runs of 6 hours 284. The owner is fine with this.
- **Boosters:** the bots end up with 0.2 to 0.9 next to each producer. The prices at the shrine assume 2, see [`SHRINE.md`](SHRINE.md).

### What went wrong before

With the numbers of that time. Good to know before trying it again, but nothing here is forbidden:

- **Rewards from total production:** the best reset came after 15 minutes, and even sooner with more income.
- **Small warehouses:** everything was full minutes after closing the game.
- **Slower price growth for churches:** the best plan was a few very long runs full of them.
- **A minimum to set sail that grows up to 20 relics:** players who look in now and then were stuck in runs of a day or more.

### What still misses its target

- **Careless play is slower than before:** 6 to 10 times as long as the best bot for the first 4 relics, and it was 5 to 6 times on the smaller island, with one at 14. The target is 4. Expensive land far away isn't the reason: without it they are no faster. With only five of them, part of it may be chance.
- **A scout in run 4 gives more than planned:** 41 relics after 8 hours, and the plan was 23 to 30. Without one it is 30.
- **Orders make little difference with the first scout upgrades:** 11 relics in 4 hours against 9, so 1.2 times instead of 1.4. With just the scout it is more than double. The owner is fine with this too.
- **More than 14 runs until winning** for most of those who look in three times a day, and up to 20 for those who care little about storage. The target is 12 to 14.
- **Half the warehouse storage (2026-12-27) makes that slower:** the bot that looks in three times a day now wins after 7½ days and 17 runs, before it was 5 days and 14 runs. The target is 4 to 7 days. Its runs bring fewer relics, because less fits while it is away. The first run takes as long as before, and somebody who never leaves wins about as fast. The other numbers in this section are from before that.
- **The best first reset is a tie now:** 4 relics after 67 minutes pay about as much per hour as 20 after 5½ hours. The target is the first one alone.
- Ignoring warehouses costs somebody who never leaves nothing. That may be fine, because the game is meant for a few visits a day.
- A few upgrades don't show their worth in [`reports/upgrades.md`](reports/upgrades.md). The bots buy the cheapest one first and play by simple rules, so check those by playing before changing prices.

### Targets for `verify`

The numbers here and in the evaluations are Claude's guesses, not the owner's. Only lines tagged [decided] are requirements. A missed number is a reason to talk, not a failure.

- A mixed strategy beats storage-heavy play by at least 15%. For production-heavy play there is no target, because the bots that test it are never away.
- Neither extreme gets stuck.
- A careless bot, which picks things at random, finishes the first run within 4× the time of the best bot.
- **A run generally lasts 30 minutes to days.** [decided] The first reset comes after 60-120 minutes, depending on how you play. [decided] It gives 3 relics to a player in a hurry, and up to 9 to one who also claims the near ruins. [default; tune] Deep runs on harder maps take days. [tune]
- **The first hour is active, and after that a few visits a day are enough.** [decided] In the first hour, never 5 minutes without something to buy. [tune]
- **A player who looks in three times a day wins** after 4 to 7 days and 12 to 14 runs. The bridge comes around run 5 to 7, and the mountain pass around run 8 to 10. [default; tune]
- The longest wait for a purchase is under 3 minutes in the first 30 minutes. Later, a player who checks in three times a day always has something to buy. [tune]
- No building type fills more than half the tiles in the best runs.
- No amount can exceed 1e12 units.

Bots can show that choices matter. Only playing shows whether they are fun.

## 7. Release

How we work is in `CLAUDE.md`.

- The owner will release the game for free. [decided]
- First release: itch.io, desktop browser, local saves with text export. [default]
- **On a computer**, resources and relics are in the bar above the map. The shrine, the bonuses and the settings are above what you select, with the settings in the corner. [decided]
- **Settings** are in a box over the game: tutorial, performance mode, effects on the map, and the game as text to copy, load or start over. [decided: a menu with saves and settings; default: what is in it] Whatever replaces the game asks first.
- **Players can open the wiki.** [decided] The link is in the settings.
- **The real game has no dev menu and no cheats.** [decided] The cheats aren't in its files at all. Saved games fit both, also when cheats were used. The published page has the real game, and the one with the dev menu is in `dev/` next to it. Previews and localhost have the menu. [default]
