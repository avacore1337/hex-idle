# What the shrine should cost

When a player is expected to take each upgrade, roughly what it should give then, and what that says about its price. It is a plan to judge prices by, not a promise: nothing here has to be perfectly balanced. An upgrade may be a bargain at its first level. How many levels to buy now, and when something else is better, is for the player to find out.

The numbers are in `data/upgrades.toml`. [`reports/news.md`](reports/news.md) shows what the bots really buy in each run.

## How many relics there are

Measured with the bots: about an hour or two for each of the first three runs, and 6 hours after that.

| Before run | Relics to spend | In all so far | Where they come from |
|---|---|---|---|
| 2 | 4 | 4 | castle level 3 and two ruins |
| 3 | 4 | 8 | the same, in an hour |
| 4 | 5 | 13 | the same, and a first church |
| 5 | 21 | 34 | 6 hours: castle level 5, the third ruins, churches |
| 6 to 8 | 18 to 25 each | 98 | mostly churches |
| 9 to 13 | 26 to 36 each | 251 | mostly churches |
| 14 and later | 36 to 56 each | 463 before run 18 | churches, and the ruins on the coast |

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

**So the bots can't check these prices.** In [`reports/upgrades.md`](reports/upgrades.md), most upgrades save them a few percent or nothing, and unlocking a booster doesn't make their next run faster at all. The Blessing is clearly worth it (42% sooner to castle level 3), and so are Supplies and Full holds (16% and 26%). Land rights (8%) and Town hall (25% sooner to level 4) show their worth too. For the rest, this list is reasoning, and your playing is the test.

## The list

### Before run 2: 4 relics

| Upgrade | Price | Should give |
|---|---|---|
| Blessing | 1 | +50% income of everything. Always first |
| Lumber mill, Mason's yard | 1 each | 10% more for each neighbour and level. Little at level 1, and the heart of a good layout later |
| Smelter, Windmill | 1 each | The same for metal and food, which matter from castle level 3 on |
| Supplies | 1, 2, 3 | A few minutes at the start of each run |
| Taller shelves | 1, 2, 3, 5, 8 | +40% room. For those who look in now and then |
| Castle cellars | 1 | A warehouse in the castle that costs no land and grows with it: 26,000 room at castle level 4. A convenience, and soon small next to a real one |
| Volunteers | 1, 2, 4, 7, 11 | 10% off churches. Nothing before run 3 |

### Before runs 3 and 4: 5 to 10 relics

| Upgrade | Price | Should give |
|---|---|---|
| +25% timber, stone, metal, food | 1, 2, 3, 5, 8 | +25% of one resource. After the Blessing that is 17% more for the first level, and 11% for the fifth |
| Apprentices, Stonemasons, Pit props, Farmhands, Carpenters | 1, 2, 4 | One kind of building 20% cheaper. A bit less than +25% income, but better when that building is what you buy most |
| Toothed saws, Block and tackle, Bellows, Wider sails | 2, 4, 8 | +5% for each level of the booster, so 14 to 22% more |
| Wooded slopes, Mountain paths, Hidden shafts | 1 to 2 | One more kind of land. More choice, and room for a better layout |
| Land rights | 1, 3, 6, 12, 20 | A free claim, worth less for each one |
| Tavern | 2 | A booster for every producer. Weaker, but paid with food, which there is plenty of |

### Before runs 5 to 8: about 20 relics each

| Upgrade | Price | Should give |
|---|---|---|
| Barns, Cleared meadows, Open skies, Mountain quarries, Mountain mines, Woodland sawmills | 3 to 7 | Land for the buildings that crowd each other. The best ones are for boosters |
| Town hall | 5 | About 10% more of everything at level 1, in a varied town |
| Full holds | 6, 10, 15 | 18,000 wood and stone each, so the first 10 to 20 minutes of a run |
| Choirs | 2, 3, 5, 8, 12 | +25% faith, or about one relic in a long run |
| Third level of the boosters, fourth of the +25% | 5 to 8 | Still a fair choice, no longer the obvious one |

### Before runs 9 to 13: about 30 relics each

| Upgrade | Price | Should give |
|---|---|---|
| +40% timber, stone, metal, food, +60% room | 6, 9, 13, 18, 24 | About 15 to 20% more of one resource |
| Twin saws, Stone cranes, Double bellows, Millraces | 10, 20, 40 | +5% again, so about a quarter more with grown boosters |
| Castle vaults | 3, 5, 8 | One level more for the warehouse in the castle, so nearly twice its room. All three make 160,000 at castle level 4 |
| Pilgrims | 10, 25, 50 | One relic more for each church, in every run. Pays for itself after 3 to 4 runs |
| Bridge | 8 | The far bank, with the ruins worth 8 relics |
| Master builders | 10, 16, 25 | The castle 15% cheaper |
| Sea chart | 20, after spending 40 on others | The second map. About a whole run's relics, and worth saving for |

### Later: 30 to 50 relics each

| Upgrade | Price | Should give |
|---|---|---|
| +100% timber, stone, metal, food, +150% room | 20, 30, 45, 70, 100 | About a third more of one resource at first |
| Giant saws, Master carvers, Blast furnaces, Tower mills | 40, 80, 160 | The last +5%. For whoever builds around boosters |
| Grand vaults | 10, 15, 25 | Two levels more each, so about 4 times its room. In the end one big warehouse that takes no land |
| Guilds | 25, 40 | 10% off, on top of the earlier discounts |
| Forest villages, Quarry towns, Mining towns, Farming villages | 10, 20, 40 | The next building of the same kind costs ×2.1, ×1.9 and at last ×1.7 instead of ×2.3. The first one costs the same. Room to specialise in a deep run |
| Storage yards | 6, 10, 15 | The same for warehouses and markets. Nothing for somebody who never leaves |
| Parishes | 20, 40, 60 | The next church costs ×3.25, ×3 and at last ×2.75 instead of ×3.5 |
| Old maps | 25, 50, 100 | Land gets more expensive by 24.7% each time, then 23.4%, then 22.1%, instead of 26%. The 25th claim is 22% cheaper with one level, the 50th 40% |
| Standard plans | 30, 60, 120 | Each level of a building costs 5% less extra: ×2.43 instead of ×2.5 at first. The strongest of these: a fifth less time to 60 relics with all three |
| Watermill | 25 | A booster on water, where nothing else fits |
| Market | 30 | Uses what would be lost above the cap |
| Bell towers, Cathedrals, Abbeys | 15 to 120 | For very long runs full of churches |
| Everything that costs gold | 5 to 100, and gold | For the coast. Not balanced yet |

**Do those about prices favour deep runs?** Yes. All of them together bring the bots to 10 relics 10% sooner (2 minutes), and to 60 relics 41% sooner (95 minutes). Standard plans, Parishes, Old maps and Forest villages save 15 to 22% each. The other villages save 6% at most, because a varied town has few of each kind: they are for whoever wants many of one. [`reports/deep.md`](reports/deep.md) has the numbers.

## What to watch when playing

1. Is there anything besides the Blessing that you buy first every time? Then it is too cheap, or the others are too expensive.
2. How many boosters does a producer of yours have? The prices stand or fall with that.
3. Do the first levels of the later upgrades tempt you, or do you finish the old ones first?
