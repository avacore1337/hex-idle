# Decisions and evaluations

## Rules

1. **Keeping is the default.** We change a decision only if it fails a limit below, or if a simpler option passes the same tests.
2. **Limits come first.** They are written before measuring and aren't adjusted to fit the result. They are Claude's guesses, though: a missed number starts a discussion with the owner, and only the owner calls it a failure.
3. **Change one thing at a time**, with the golden replays as proof that behaviour is the same.
4. **The agent measures and recommends. The owner decides.**
5. **Work stops at an evaluation** until its result is recorded here.
6. **Closed means closed.** A decision is reopened only when its "reopen when" condition happens.

Possible results: **keep**, **adjust** (same idea, new values) or **replace** (after a time-boxed trial).

## Decision log

*Firm* is settled. *Trial* is in use but must pass its evaluation.

| # | Decision | Status | Why | Reopen when |
|---|---|---|---|---|
| 17 | **Not a puzzle:** a mediocre strategy still gets there, in about 4× the time | Firm | Owner's choice | - |
| 1 | One base, tile claiming, resets | Firm | The game we want to make | E3 shows it isn't fun |
| 2 | One active map at a time, more unlock later | Firm | Owner's choice; keeps state and saves simple | - |
| 3 | The first run always has the same layout, and later runs take turns among 20 checked ones. Before 2026-12-25: the same map every run | Firm | Scouts need something to find, and no memorized opening works every time | One layout is much better or worse than the others |
| 4 | Core separate from UI, no rules in the UI | Firm | Makes bots and tests possible | - |
| 5 | Fixed ticks, 10 per second | Firm | Exact replays | - |
| 6 | Rust core compiled to WASM | Firm | Strict compiler, test tooling, owner has shipped this setup; passed E1 | - |
| 7 | Integers in millionths | Firm | Same result on native and WASM; passed E1 | The game becomes endless |
| 8 | Step every tick, no skip-ahead | Firm | Owner's choice; easier code | - |
| 9 | Small API returning diffs, around five calls | Firm | Small boundary; the exact number doesn't matter; passed E1 | - |
| 10 | One building per tile: production, storage, later boosts and refining | Trial, E2 | Creates the main choice | Fails E2 |
| 11 | Smooth softcap from 1× to 3× cap, no steps | Trial, E2 | Low storage stays playable, without sudden changes | Fails E2 |
| 12 | Relics from churches: a base per level, and faith over time where each relic needs more than the last. Replaces a reward from total production | Trial, E2 | Owner's idea; a goal to build towards that competes for land | Fails E2 |
| 13 | Pixi for the map | Firm. The old map stays as a plain and static "performance mode" | Owner's choice; it looks better, and leaves room for effects | It is too slow on common phones |
| 14 | One-ticket agent loop with an outside merge script | Trial, E4 | The agent shouldn't approve its own work | Fails E4 |
| 15 | Maps with fixed inner rings and the rest from terrain mix and seed | Trial, E3 | A reliable start, and easy to test without handmade content | Fails E3 |
| 16 | One warehouse isn't enough past the first few levels, unless upgrades make up for it. Each level gives less room for its price than the one before | Trial, E2 | Owner's choice. How many warehouses to build, and how many other buildings instead, must be a choice. And the storage upgrades at the shrine need a purpose, preferably not only for long-term players | Fails E2 |
| 19 | Each building of a type raises the price of the next | Trial, E2. **Needs close attention in the next balance pass** | Balance; discourages filling the map with one type. So far it hardly holds the owner back early in the game | Fails E2 |
| 21 | Water blocks early on | Firm | Owner's choice; shapes where you can grow | - |
| 22 | A dev UI with presets, speed control and cheats, updated by every ticket | Firm | Owner's choice; makes every stage of the game quick to test | - |
| 23 | A run generally lasts 30 minutes to days | Firm | Owner's choice | - |
| 24 | Destroying a building is free and refunds nothing | Firm | Owner's choice; refunds get strange with storage caps | - |
| 25 | A tutorial in the first run has the player build a warehouse, and a tooltip says when a price doesn't fit in the store. No extra rule against getting stuck | Firm | Owner's choice; in E1, one early warehouse was enough for the careless bot | Players still get stuck |
| 26 | KayKit for all pictures. Packs used so far: Medieval Hexagon, RPG Tools Bits, Resource Bits, Halloween Bits, Dungeon Remastered, Adventurers and Character Animations | Firm | One style for everything, and free to use (CC0). The game loads only small images | Owner wants another style |
| 27 | One permanent upgrade tree, bought with relics between runs. Levels add up. No refunds for now, but the owner is open to a button that resets the tree | Firm, except for refunds | Owner's choice | - |
| 28 | A cap per resource, with a little storage in production buildings | Trial, E2 | Owner's choice | Fails E2, for example if warehouses stop mattering |
| 29 | Old saves aren't read in full until the game has players, but nobody loses their relics, gold or what their run had produced | Firm | Owner's choice; saves work, and those are 90% of a player's progress | The game gets players |
| 30 | Land beyond the core's reach costs ×2.5 more for each step, and higher core levels reach farther and give relics. Before 2026-12-25: a hard limit | Trial, E2 | Owner's idea; a goal for each run, and the map opens up step by step without a border | E2 shows that upgrading the core first is always best |
| 31 | A river cuts off one side of the island and bare mountains the other, and ocean surrounds it. Bridges and mountain passes cross them one place at a time | Trial, E3 | Owner's idea; all water is connected, and crossing it is something to work towards | The first runs get too little land to choose from |
| 32 | Setting sail needs a harbour, built on the river or the ocean | Trial, E3 | Owner's idea; the ship leaves from a place on the map | It feels like a chore in every run |
| 33 | GitHub checks every push and publishes to `gh-pages`: `main` as the game page, other branches as public previews | Firm | Owner's choice; changes can be tried on a phone before a merge. Pages keeps serving the branch, because its other mode serves one build at a time and needs a changed setting | `gh-pages` gets near GitHub's limit of 1 GB |
| 34 | Timber and stone are equals: 1 per second each at level 1, with mirrored prices for what makes or boosts them, and the same of both for the rest | Trial, until the owner has played it | Owner's idea; easy to understand, and stone alone decided when a church came | One of the two still runs out first in most runs |
| 35 | The player stays on one island. Goals in order: the bridge, the mountain pass, the Sea chart, which wins the game. Map 2 is for an expansion | Firm | Owner's choice (2026-12-25, notes 47 and 48) | We run out of fun things to add on the first island |
| 36 | Scouts find loose relics in ruins, by themselves or with orders. They never help with claiming, apart from one upgrade | Trial, until the owner has played it | Owner's idea; something to look for on a new island, that also works while away | Giving orders feels like a chore, or scouts give more than half of the relics |

Numbers stay with their decision, so some are missing: 18 (harder maps that pay more) is now a core idea of the expansion, in [`docs/expansion.md`](docs/expansion.md), and 20 (metal, and buildings that boost neighbours) is simply part of the game.

## E1. Core and engine: done

Measured on 2026-12-22, and everything was kept: Rust in the browser, whole numbers, stepping every tick, and the small API. It was fast enough, gave the same result everywhere, and a new building needed only data. Only the limit for Rust was missed, because most failed attempts were about the language or the build and not the game. They were small, and the owner accepted that. The questions, limits and numbers are in [`evaluations/e1`](evaluations/e1/README.md).

## E2. Economy

**When:** at the end of every balance pass, with the bots.

| Question | Keep if |
|---|---|
| Can a careless player push through? | The careless bots finish a first run within 4× the best time |
| Is low storage playable? | The production-heavy bot finishes a first run |
| Is the number of warehouses a choice? | Mixed play beats storage-heavy play by at least 15%, and somebody who looks in now and then does best with more than one warehouse |
| Do the storage upgrades have a purpose? | At least one of them is worth its price within the first few runs |
| Do you mix buildings? | No kind fills more than half the land in the best runs |
| Does each resource pull its weight? | Timber, stone, metal and food are each what you wait for at some point, and none just piles up |
| Do upgrades change play? | At least two of them change what the best bot builds early in a run |
| Do run lengths vary? | Runs generally last 30 minutes to days, and both short and long ones pay |

The questions were brought up to date on 2026-12-27. The limits are Claude's guesses.

**If a limit fails:** change numbers first, then formulas, then rules. Two rounds of changing numbers without passing means moving to the next level.

## E3. Is it fun?

**When:** whenever the owner has played a new version for a few runs. Only they can answer.

| Question | Keep if |
|---|---|
| Are there real choices? | You often weigh at least two options |
| Is the reset tempting? | You hesitated over when to do it |
| Do you want another run? | You start the next one without having to |
| Does a new island feel new? | You plan differently, and no island feels unfair |
| Is it pleasant on a phone? | It runs smoothly, and nothing is in the way |

**If fun fails:** change the rules first. More content or pictures don't fix it.

## E4. Unattended work

**When:** after 10 supervised tickets, before the first overnight run.

| Question | Allow unattended runs if |
|---|---|
| Does the agent finish the work? | At least 7 of 10 merge without the owner editing code |
| Does `verify` catch mistakes? | It catches at least 9 of 10 bugs planted by the owner |
| Which effort level? | Low, medium and high compared by cost per merged ticket |
| Is the cost acceptable? | Average cost fits the nightly budget |

**If a limit fails:** each missed bug becomes a new check. Run 10 more supervised tickets.

## Results

| Date | Evaluation | Result | Changes |
|---|---|---|---|
| 2026-12-22 | E1 | Keep everything. The owner accepted the missed limit for Rust | None. Report in `evaluations/e1` |
