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
| 16 | Each warehouse level adds cap on top of the levels before | Trial, E2 | Owner's soft choice. Each level gives a little less room for its price than the one before, because with the same for each nobody needed a second warehouse | Fails E2 |
| 17 | Not a puzzle: a mediocre strategy still gets there, in about 4× the time | Firm | Owner's choice | - |
| 18 | At a reset, replay this map or go to a harder one that pays more | Firm | Owner's choice; quick runs against deep runs | - |
| 19 | Each building of a type raises the price of the next | Trial, E2 | Balance; discourages filling the map with one type | Fails E2 |
| 20 | Metal as third resource, and buildings that boost neighbours | Trial, E2 | More interesting choices per tile | Fails E2 |
| 21 | Water blocks early on | Firm | Owner's choice; shapes where you can grow | - |
| 22 | A dev UI with presets, speed control and cheats, updated by every ticket | Firm | Owner's choice; makes every stage of the game quick to test | - |
| 23 | A run lasts hours to days | Firm | Owner's choice | - |
| 24 | Destroying a building is free and refunds nothing | Firm | Owner's choice; refunds get strange with storage caps | - |
| 25 | A tutorial in the first run has the player build a warehouse, and a tooltip says when a price doesn't fit in the store. No extra rule against getting stuck | Firm | Owner's choice; in E1, one early warehouse was enough for the careless bot | Players still get stuck |
| 26 | Pictures rendered from KayKit packs (CC0): Medieval Hexagon, RPG Tools Bits and Resource Bits | Trial, E3 | Covers all our terrain and buildings in one style, and has bridges and rivers for later. The game loads only small images | Owner wants another style |
| 27 | One permanent upgrade tree, bought with relics between runs, without refunds. Levels add up | Firm | Owner's choice | - |
| 28 | A cap per resource, with a little storage in production buildings | Trial, E2 | Owner's choice | Fails E2, for example if warehouses stop mattering |
| 29 | Old saves aren't read in full until the game has players, but nobody loses their relics, gold or what their run had produced | Firm | Owner's choice; saves work, and those are 90% of a player's progress | The game gets players |
| 30 | Land beyond the core's reach costs ×2.5 more for each step, and higher core levels reach farther and give relics. Before 2026-12-25: a hard limit | Trial, E2 | Owner's idea; a goal for each run, and the map opens up step by step without a border | E2 shows that upgrading the core first is always best |
| 31 | A river cuts off one side of the island and bare mountains the other, and ocean surrounds it. Bridges and mountain passes cross them one place at a time | Trial, E3 | Owner's idea; all water is connected, and crossing it is something to work towards | The first runs get too little land to choose from |
| 32 | Setting sail needs a harbour, built on the river or the ocean | Trial, E3 | Owner's idea; the ship leaves from a place on the map | It feels like a chore in every run |
| 33 | GitHub checks every push and publishes to `gh-pages`: `main` as the game page, other branches as public previews | Firm | Owner's choice; changes can be tried on a phone before a merge. Pages keeps serving the branch, because its other mode serves one build at a time and needs a changed setting | `gh-pages` gets near GitHub's limit of 1 GB |
| 34 | Timber and stone are equals: 1 per second each at level 1, with mirrored prices for what makes or boosts them, and the same of both for the rest | Trial, until the owner has played it | Owner's idea; easy to understand, and stone alone decided when a church came | One of the two still runs out first in most runs |
| 35 | The player stays on one island. Goals in order: the bridge, the mountain pass, the Sea chart, which wins the game. Map 2 is for an expansion | Firm | Owner's choice (2026-12-25, notes 47 and 48) | We run out of fun things to add on the first island |
| 36 | Scouts find loose relics in ruins, by themselves or with orders. They never help with claiming, apart from one upgrade | Trial, until the owner has played it | Owner's idea; something to look for on a new island, that also works while away | Giving orders feels like a chore, or scouts give more than half of the relics |

**Note on 8.** A minimal C loop then stepped two resources through 30 days (26 million ticks) in about 90 ms, and plain JavaScript took 180-340 ms. The real core will be slower, so E1 still measures it.

**Note on 6.** The same benchmark means speed alone doesn't justify Rust here. It has to earn its place through fewer mistakes and better tests.

## E1. Core and engine

**When:** after tickets 1, 2, 3 and 5. This is the cheapest point to change, because nothing else depends on the core yet.
**Time limit:** half a day to measure. One day per trial, and only for a failed limit.

| Question | Measure | Keep if |
|---|---|---|
| Is the feedback loop fast? | `verify` after a one-line change / from clean | Under 60 s / 5 min |
| Is stepping fast enough? | `advance` over 30 days, in WASM in a browser | Around 1-2 s. A guideline: it is only noticed when catching up after time away |
| Is it deterministic? | 1,000 random replays, native against WASM | Zero differences |
| Do integers work? | Income over a full run against exact arithmetic | Within 0.1% |
| Is there headroom? | Largest amount expected over a whole game (`i64` holds about 9e12 units) | Under 1e12 units |
| Is the boundary cheap? | `dispatch` plus diff on 60 tiles, in a browser | Under 2 ms |
| Does Rust help or hinder the agent? | Failed attempts caused by language, build or WASM rather than game logic | Under 25% (few tickets so far, so read the cases, not just the number) |
| Is it easy to extend? | Add a production building using data only | No change in `core` |

**If a limit fails**

- *Stepping:* make the step itself faster. Skip-ahead is ruled out (decision 8).
- *Boundary:* return a full snapshot, or a compact buffer, and measure again.
- *Integers:* adjust the unit before considering floats.
- *Feedback loop or agent failures:* fix the build first. If it still fails, port tickets 2 and 3 to TypeScript in one day and compare both using the same replays.

## E2. Economy

**When:** after ticket 7, before the real map is built.
**Time limit:** one day.

| Question | Keep if |
|---|---|
| Is storage vs production a real choice? | Mixed play beats storage-heavy play by at least 15% |
| Can a careless player push through? | The careless bot finishes a first run within 4× the best time |
| Is low storage playable? | The production-heavy bot finishes a first run |
| Is reset timing interesting? | Runs last hours to days |
| Do upgrades change play? | At least two upgrades change the best bot's first eight claims |
| Does each of the three resources pull its weight? | Removing one makes the best and second-best next purchase clearly easier to tell apart |

The owner dropped two limits here on 2026-12-27, because the game has changed: mixed play against production-heavy play, and what it costs to sail 20% too early or too late.

**If a limit fails:** change numbers first, then formulas, then rules. Two rounds of changing numbers without passing means moving to the next level.

## E3. Playable slice

**When:** after ticket 10. The owner plays one full first run, plus the start of a second.

**Fun.** Set a timer for every 5 minutes and note: *was I weighing at least two options just now?*

| Question | Keep if |
|---|---|
| Are there real choices? | Yes at 60% or more of the timers |
| Is the reset tempting? | You hesitated over when to do it |
| Do you want another run? | You start the second one without having to |

**UI engine**

| Question | Keep Pixi if |
|---|---|
| Is it smooth? | 60 fps on a normal laptop |
| Is it worth having? | We plan effects that SVG or HTML would struggle with |

With about 60 tiles, SVG may be enough and is easier to test. Trial it for half a day only if the second answer is no.

**Maps**

| Question | Keep generated maps if |
|---|---|
| Is a random layout good enough? | With fixed inner rings, trying a few seeds gives a map that is fun to expand on |

Otherwise try fixed handmade layouts, or a new random layout each run.

**If fun fails:** change the rules and repeat E2 and E3. Don't add content or art.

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
