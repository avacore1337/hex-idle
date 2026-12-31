# What the shrine should cost

When a player is expected to take each upgrade, roughly what it should give then, and what that says about its price. It is a plan to judge prices by, not a promise: nothing here has to be perfectly balanced. An upgrade may be a bargain at its first level. How many levels to buy now, and when something else is better, is for the player to find out.

The numbers are in `data/upgrades.toml`. [`reports/news.md`](reports/news.md) shows what the bots really buy in each run.

## How many relics there are

Measured with the bots (2026-12-25, with scouts): about an hour or two for each of the first three runs, and 6 hours after that. They buy everything in turn. Whoever saves for the goals has won after about 260 relics.

| Before run | Relics to spend | In all so far | Where they come from |
|---|---|---|---|
| 2 | 4 | 4 | castle level 3 and two ruins |
| 3 | 4 | 8 | the same, in an hour |
| 4 | 6 | 14 | the same, and ruins 5 steps away |
| 5 | 20 | 34 | 6 hours: castle level 4, more ruins, churches |
| 6 and 7 | 22 to 23 each | 79 | mostly churches |
| 8 to 10 | 47 to 56 each | 231 | scouts, and the ruins across the river |
| 11 to 13 | 69 to 80 each | 452 | the ruins behind the mountains, and churches |
| 14 and later | 73 to 103 each | 848 before run 18 | the same |

The bots stop their first runs early. The owner's second run gave 23 relics in 4 hours, and the third 40 in 7.

## The rules behind the prices

- **1 relic is a choice in run 2.** Everything that starts an area costs 1, so that the first 4 relics are the Blessing and three areas out of seven.
- **An upgrade that can be bought many times doubles in price, or nearly.** The first level is cheap because it should be tempting. The third should compete with something from the next stage.
- **Unlocks cost what the first run with them gives back.** New land for a building gives more choice but little income, so it is cheap early on and more expensive for boosters, where it matters most.
- **The next stage costs about 5 times as much, and gives about twice as much.** The player has about 5 times the relics by then.
- **Discounts multiply.** "20% less" is always 20% less than now, for building and for upgrading, so three levels give 49% off and not 60%.

## Boosters are the heart of it

The prices assume that each producer has **two boosters** next to it. One is what nearly any layout gives, and a good one, with as many boosters as producers, gives three.

| Boosters at level | A producer makes, with 10% per level | With one more +5% | That is |
|---|---|---|---|
| 2 | 1.4× | 1.6× | 14% more |
| 4 | 1.8× | 2.2× | 22% more |
| 6 | 2.2× | 2.8× | 27% more |
| 8 | 2.6× | 3.4× | 31% more |

So +5% is worth about as much as the +25% income upgrade once boosters are at level 5, and more in long runs. It costs 2 instead of 1, and doubles each time.

**The bots build worse layouts than this.** They end up with 0.2 to 0.9 boosters next to each producer. If players do too, these upgrades are too expensive. If they get to three, they are cheap.

**So the bots can't check these prices.** In [`reports/upgrades.md`](reports/upgrades.md), most upgrades save them a few percent or nothing, and unlocking a booster doesn't make their next run faster at all. The Blessing is clearly worth it (38% sooner to castle level 3), and so are Supplies and Full holds (11% and 20%). Land rights (12%) and Town hall (18% sooner to level 4) show their worth too. For the rest, this list is reasoning, and your playing is the test.

## The list

### Before run 2: 4 relics

| Upgrade | Price | Should give |
|---|---|---|
| Blessing | 1 | +50% income of everything. Always first |
| Lumber mill, Mason's yard | 1 each | 10% more for each neighbour and level. Little at level 1, and the heart of a good layout later |
| Smelter, Windmill | 1 each | The same for metal and food, which matter from castle level 3 on |
| Supplies | 1, 2, 3 | 1,700, then 4,000 and 8,000 more timber and stone at the start. Levels 2 and 3 also give 1,000 and 2,000 food and metal. The first level saves about 5 minutes of each run |
| Taller shelves | 1, 2, 3, 5, 8 | +40% room. For those who look in now and then |
| Castle cellars | 2 | A warehouse in the castle that costs no land and grows with it. It has room for about what the castle's level costs: 22,000 at castle level 3, 98,000 at level 4 and 206,000 at level 5 |
| Volunteers | 1, 2, 4, 7, 11 | 10% off churches. Nothing before run 3 |

### Before runs 3 and 4: 5 to 10 relics

| Upgrade | Price | Should give |
|---|---|---|
| +25% timber, stone, metal, food | 1, 2, 3, 5, 8 | +25% of one resource. After the Blessing that is 17% more for the first level, and 11% for the fifth |
| Apprentices, Stonemasons, Pit props, Farmhands | 1, 2, 4 | One kind of building 20% cheaper. A bit less than +25% income, but better when that building is what you buy most |
| Carpenters | 1, 2, 4 | Warehouses 30% cheaper, so a third of the price with all three. Their high levels are priced for this |
| Toothed saws, Block and tackle, Bellows, Wider sails | 2, 4, 8 | +5% for each level of the booster, so 14 to 22% more |
| Wooded slopes, Hidden shafts | 1, 2 | Open forested hills, where nothing can be built before. About 15% of the land |
| Mountain paths | 2 | Quarries on rich mountains |
| Land rights | 1, 3, 6, 12, 20 | A free claim, worth less for each one |
| Tavern | 2 | A booster for every producer. Weaker, but paid with food, which there is plenty of |

### Before runs 5 to 8: about 20 relics each

| Upgrade | Price | Should give |
|---|---|---|
| Barns, Cleared meadows, Open skies, Woodland sawmills, Hillside forges, Village churches | 1 each | Almost a free bonus, behind a good upgrade: more land for the buildings that crowd each other. A good plan saves almost no time with them. Later the same goes for Slope sawmills, Forest caches, Polder mills and River mills |
| Town hall | 5 | About 10% more of everything at level 1, in a varied town |
| Full holds | 6, 10, 15 | 18,000 wood and stone each, so the first 10 to 20 minutes of a run |
| Choirs | 2, 3, 5, 8, 12 | +50% faith each: about 3 relics in a long run with all five |
| Third level of the boosters, fourth of the +25% | 5 to 8 | Still a fair choice, no longer the obvious one |

### Before runs 9 to 13: about 30 relics each

| Upgrade | Price | Should give |
|---|---|---|
| +40% timber, stone, metal, food, +60% room | 6, 9, 13, 18, 24 | About 15 to 20% more of one resource |
| Twin saws, Stone cranes, Double bellows, Millraces | 10, 20, 40 | +5% again, so about a quarter more with grown boosters |
| Castle vaults | 3, 5, 8 | One level more for the warehouse in the castle, so about twice its room. All three make 909,000 at castle level 4 |
| Pilgrims | 10, 25, 50 | One relic more for each church, in every run. With four churches, the three levels pay for themselves after 3, 6 and 12 runs |
| Master builders | 10, 16, 25 | The castle 15% cheaper |

### Later: 30 to 50 relics each

| Upgrade | Price | Should give |
|---|---|---|
| +100% timber, stone, metal, food, +150% room | 20, 30, 45, 70, 100 | About a third more of one resource at first |
| Giant saws, Master carvers, Blast furnaces, Tower mills | 40, 80, 160 | The last +5%. For whoever builds around boosters |
| Grand vaults | 10, 15, 25 | Two levels more each, so about 4 times its room. In the end one big warehouse that takes no land |
| Guilds | 25, 40 | 10% off, on top of the earlier discounts |
| Forest villages, Quarry towns, Mining towns, Farming villages | 10, 20, 40 | The next building of the same kind costs ×3.55, ×3.1 and at last ×2.65 instead of ×4. **The first three save nothing yet:** see note 59 in `FEEDBACK.md` |
| Storage yards | 6, 10, 15 | The same for warehouses. Nothing for somebody who never leaves |
| Parishes | 20, 40, 60 | The next church costs ×4, ×3 and at last ×2 instead of ×5. The first level saves 5 to 15% in runs of 5 to 10 hours |
| Old maps | 25, 50, 100 | Land gets more expensive by 24.7% each time, then 23.4%, then 22.1%, instead of 26%. The 25th claim is 22% cheaper with one level, the 50th 40% |
| Standard plans | 30, 60, 120 | Each level of a building costs 5% less extra: ×2.43 instead of ×2.5 at first. The strongest of these: a fifth less time to 60 relics with all three |
| Hymns | 10, 20, 40 | Each relic from faith needs ×1.4, ×1.3 and at last ×1.2 the faith of the one before, instead of ×1.5. About 1, 2 and 3 relics more in a run of 7 hours with four churches, and much more together with the other faith upgrades. Worked out by hand, not measured |
| Watermill | 25 | A booster on water, where hardly anything else fits |
| Polder mills, River mills | 1 each | Windmills in shallow water, and watermills on the river |
| Market, switched off | 30 | Uses what would be lost above the cap |
| Bell towers, Cathedrals, Abbeys | 15 to 40 | For long runs full of churches. The first levels save about 4 to 7% in a run of 5 hours. In one of 10 hours, Cathedrals save hardly anything |

### The three goals

| Goal | Price | After spending | Should give |
|---|---|---|---|
| Bridge | 15 | 30 | The far bank, with two ruins worth 11 relics. The same relics about 5% sooner in a run of 2 hours, and 10% in one of 4½ hours. Cheaper ruins there hardly change that |
| Mountain pass | 40 | 80 | The land behind the mountains, with two ruins worth 18 relics. The same relics about 6% sooner in a run of 1½ hours, and 9% in one of 4½ hours |
| Sea chart | 80 | 180 | You have won |

What you spend on the bridge and the pass counts too. Each should earn its price back in about 4 runs. Measured on 8 islands on 2026-12-31, give or take 3 to 5%.

### Bought for convenience

The owner wants two marks for each upgrade: the time it saves, and how convenient it is for some ways to play. These save little time for whoever is always there, and are worth their price for another reason. **Measured** is by the bots on 2026-12-31, the rest is a judgement.

| Upgrade | Always there | For whom it is anyway |
|---|---|---|
| Castle cellars | nothing, measured | Looks in every hour: about 19% of the time, measured. Also one building less to place |
| Full holds | 3 to 9%, measured | Looks in every hour: 11 to 14%, measured |
| Taller shelves | nothing from level 2 on, measured | Nights and long breaks. Looking in every hour gains nothing either |
| Carpenters, Barns | nothing, measured | Whoever wants many warehouses, or a free choice of where they go |
| Cleared meadows, Open skies, Woodland sawmills, Hillside forges | almost nothing, measured | Whoever likes a tidy layout, or an unlucky island |
| Marching orders | little | Whoever likes to send scouts |

### Scouts

All of them cost 218 relics together. Except for Swimming and Marching orders, the gains are from before walking took longer far from your land. They are measured with somebody who gives orders, in a run with about 90 relics of other upgrades.

| Upgrade | Price | Gives |
|---|---|---|
| Scouts | 5, after spending 8 | 7 relics in 4 hours |
| Good boots, Sharp spades | 2, 4, 7 each | 1 to 2 relics in 4 hours with all three levels |
| Spyglass, Rumours | 3, and 3, 6 | Almost nothing for the bots, which see the ruins soon enough anyway. For whoever wants to plan |
| Marching orders | 2, 4, 7 | 1 relic in the first hour and less than half of one after 4, with all three levels. +40% speed each, more than Good boots, because it only helps with orders |
| Swimming | 3 | Little without orders, since scouts finish their own side first (2026-12-31): about 1 relic after 6 hours. Before that they went across at once, and brought home less than without it. Better for whoever sends them |
| 1 more scout | 12 | 2 to 4 relics in the first 2 hours, nothing after 4 |
| Climbing gear | 8 | 3 relics in 4 hours |
| Large packs | 8 | The same relics, a little sooner |
| Trails | 8, 16 | Cheaper land where a scout has walked: 4 relics in 4 hours |
| 1 more scout, the second time | 25 | 1 to 2 relics in the first 2 hours, nothing after 4 |
| Swift horses | 20 | 1 relic in the first hour |
| Deep digging | 20, 40 | 10 relics in 4 hours. The best one late |

**Do those about prices favour deep runs?** Yes. All of them together bring the bots to 10 relics hardly any sooner, and to 30 or 60 relics 39% sooner (22 and 61 minutes). Standard plans save 23 to 29% and Old maps 16 to 19%. Parishes save 28% on the way to 30 relics and nothing to 60. The villages save 8% at most. A varied town has few of each kind, so the villages are for whoever wants many of one. [`reports/deep.md`](reports/deep.md) has the numbers.

## What to watch when playing

1. Is there anything besides the Blessing that you buy first every time? Then it is too cheap, or the others are too expensive.
2. How many boosters does a producer of yours have? The prices stand or fall with that.
3. Do the first levels of the later upgrades tempt you, or do you finish the old ones first?
