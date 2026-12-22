# Hex idle: design

Status: draft 2, 2026-12-22. Working title.

Tags: **[decided]** agreed. **[default]** assumed until someone objects. **[tune]** a starting number that the simulator should change.

`DECISIONS.md` says why each choice was made, when it is evaluated and what would change it.

## 1. The game

You grow one base on a hex map. You choose which tile to take next, what to build on it and what to upgrade. When growth slows, you choose when to reset for permanent upgrades.

The three decisions that must stay interesting:

1. **Which tile next?**
2. **Production or storage?**
3. **Reset now or push on?** And after a reset: this map again, or the next, harder one?

A feature that doesn't sharpen one of these doesn't go in.

**This is not a puzzle game.** Good choices make you faster, but a mediocre strategy must still get there by pushing through. Taking about 4× the expected time is fine. Getting stuck is not. [decided]

**Not in this game:** combat, several bases, multiplayer, real-money purchases, build timers.

## 2. Run rules

### Tiles
- One core base in the middle. Any revealed tile next to owned land can be claimed. [decided]
- Claiming a tile reveals the tiles around it, 2 steps away for now. Each claim costs more than the last. [decided; tune: distance]
- Terrain types: plains, fields, forest, hills, forested hills, bare mountain, rich mountain, water. [decided: types; tune: list]
- Water blocks: you see it but can't claim it early on. Later you may cross it by building a bridge. [decided: blocks; default: bridge, ticket D10]
- Terrain limits which buildings a tile accepts. [decided]
- A visible tile shows what can be built on it, also before you own it. Buildings that don't fit aren't mentioned, unless an upgrade could make them fit later: those are greyed out, with what they need. [decided]
- Neighbouring tiles affect each other. [default]
- Each tile holds **one building**, of any kind. [decided]

### Buildings
- Three resources: timber, stone and metal. [default]

| Building | Stands on | Does |
|---|---|---|
| Lumberjack | forest, forested hills | timber |
| Quarry | hills, forested hills, rich mountain | stone |
| Mine | hills, forested hills, rich mountain | metal |
| Warehouse | plains, fields, bare mountain | raises the cap of every resource |
| Lumber mill | plains, fields, forest | boosts neighbouring lumberjacks |
| Smelter | plains, fields, hills | boosts neighbouring mines |

- The table is a starting point. [tune]
- **Each building makes the next one of the same type more expensive**, exponentially. Upgrade costs don't depend on how many you have. [decided: growing price; default: upgrades unaffected]
- A building can be destroyed for free, leaving an empty tile. Nothing is refunded. [decided]
- Later: more boosts, refining one resource into another, farms, and food and gold as resources. [ideas from the owner, not designed yet]
- Since a tile holds one building, every kind competes for the same land. That is where the choice comes from.
- Buying and upgrading are instant. [default]

### Soft storage cap [decided: smooth softcaps; tune: curve]

Below the cap, income is 100%. Above it, income falls along a smooth curve, not in steps. A small drop right at the cap is allowed if it plays better.

Caps are rounded down to whole units.

Starting curve: `income × ((3 × cap - stock) / (2 × cap))²`, and zero from 3× cap.

| Stock | Income |
|---|---|
| Up to 1× cap | 100% |
| 1.5× cap | 56% |
| 2× cap | 25% |
| 2.5× cap | 6% |
| 3× cap and above | 0% |

Offline time follows the same rules at full speed, so storage is also what limits offline gains. There is no separate offline limit. [default]

### Reset
- Resets the run: tiles, buildings, resources. Keeps permanent upgrades and unlocked maps. [decided]
- Reward: `max(0, isqrt(total_produced / K) - OFFSET)`, using integer square root. `total_produced` counts only income actually received. [tune]
- The offset is essential. Without it, very short runs pay best (section 6).
- `OFFSET` must also grow as permanent upgrades raise income, or later runs become too short. The rule is open (ticket D2).
- The UI shows the reward now, points per minute so far, and time to the next point.

### Permanent upgrades
- Mostly change how you play: extra starting tiles, see one ring further, new buildings, a softer cap curve, passes to closed regions. [default]
- All flat multipliers together stay at or below ×20. [tune]

## 3. Maps

- **Maps are part fixed, part random.** The rings around the core are fixed by hand (two on map 1). The rest comes from a size, a terrain mix and a seed. If a layout is bad, pick another seed. [decided for now, evaluated in E3]
- **Map 1 is the same every run**, because its seed is fixed. 61 tiles. [decided: same map; tune: size, mix, seed]
- **More maps unlock later.** [decided]
- One map is active at a time. [decided]
- **At a reset you choose:** play this map again, or move on to the next one, which is harder but pays more. Quick runs on an easy map compete with deep runs on a hard one. [decided]
- Permanent upgrades apply on all maps. [default]
- Revealed tiles stay revealed after a reset. [default]
- Each new map has one rule that changes the storage/production balance. [default for now; to be worked out further, ticket D7]

**Main risk:** on a fixed map, players may repeat one memorized opening. Permanent upgrades must therefore change the best route, for example by opening a region behind a mountain pass. Section 6 tests this.

**Ending** [default]: each map has a landmark to complete. Finishing all of them ends the game, after several resets. With runs of hours to days, that is weeks of real time.

## 4. Architecture

Rust core, WASM in the browser, TypeScript with Vue for panels and Pixi for the map. [decided for now: Rust is evaluated in E1, Pixi in E3]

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
meta  permanent upgrades, points, unlocked maps, revealed tiles per map
run   map id, seed, tick, tiles, resources, total_produced
```

### API

```text
new(map, seed) | load(text) | save() -> text
dispatch(action) -> Result<Diff, Reason>
advance(ticks)   -> Diff
```

Everything crosses the boundary as JSON. Amounts are exact decimals in text, such as `"1.5"`.

A save is JSON in the browser's storage. When a player exports it, it becomes gzip + base64 text, as in the owner's other games. Importing reads that text, and dev builds also accept plain JSON. [decided]

A save holds the run's tile layout, so changing `maps.toml` doesn't break old saves, and every action so far, so any save can be replayed from the start of its run. If the rules or numbers have changed since, the replay says that it ends differently.

The number of calls may grow, but should stay around five.

Actions: `Claim`, `Build`, `Upgrade`, `Destroy`, `Reset { map }`, `BuyPermanent`.

### Invariants

1. **Ticks only.** 10 per second. The web shell converts real time to ticks, carries the remainder, and clamps negative time to zero.
2. **Integers only.** `i64` in millionths of a unit. No floats in `core`. Growing costs come from integer tables generated by `xtask` and checked in.
3. **Every tick is stepped.** There is no skip-ahead. A tick uses the stock at its start to find the income on the soft cap curve.
4. **No hidden order.** `BTreeMap`, not `HashMap` iteration. No `usize` in saves or hashes.
5. **No rules in the UI, dev panel included.** The core returns costs, affordability and the reason something is locked.
6. **Every save has a version** and every old version still loads.

## 5. Starting numbers [tune]

| Item | Value |
|---|---|
| Starting stock | 30 timber, 15 stone |
| Core income | 1.0 timber/s, 0.5 stone/s |
| Claim cost | 40 timber + 20 stone, ×1.26 each |
| Lumberjack | 15 timber + 5 stone, +1.0/s per level |
| Quarry | 10 timber + 12 stone, +0.7/s per level |
| Mine | 25 timber + 20 stone, +0.4/s per level |
| Warehouse | 18 timber + 12 stone. Upgrades from level 3 on also cost metal, starting at 10 |
| Lumber mill | 30 timber + 20 stone + 10 metal, +25% per level to each neighbouring lumberjack |
| Smelter | 30 timber + 35 stone, +25% per level to each neighbouring mine |
| Next building of the same type | ×1.15 for each one you have |
| Upgrade cost | ×1.45 per level |
| Cap | 100 + warehouses; level 1 adds 80, each further level adds ×1.45 more than the one before (level 2 adds 116, for 196 in total) |
| Reset | K = 400, OFFSET = 12 |

**Keep warehouse capacity growth close to warehouse cost growth** (both ×1.45 here). In the rough simulation, faster capacity growth meant one giant warehouse was best, and slower growth meant filling most slots with small ones.

## 6. Balance targets

### What the rough simulation showed

These results are for runs of about an hour, which is now far too short: a run should last hours to days. The starting numbers in section 5 must be slowed down to match (E2).

A throwaway greedy bot played one 75-minute first run with the numbers above. It had no terrain, metal, boosts, permanent upgrades or growing price per building type, so treat the results as direction, not proof. Strategy results shift by a few percent from tiny rounding changes.

| Check | Result |
|---|---|
| Tiles claimed | 24, of which 6 were warehouses |
| Longest wait between purchases, first hour | 56 s |
| Best reset time | about 65-70 min |
| Resetting 20% early / late | loses about 6% / 4% |
| Production-heavy play | loses 36-52% |
| Storage-heavy play | loses only 0-13% (**too little**) |
| Plain square-root reward, no offset | best reset at about 15 min (**broken**) |
| Same reward with 2× / 4× / 8× income | best reset drops to 33 / 16 / 8 min (**broken**, ticket D2) |

### Targets for `verify`

The numbers here and in the evaluations are Claude's guesses, not the owner's. Only lines tagged [decided] are requirements. A missed number is a reason to talk, not a failure.

- A mixed strategy beats production-heavy and storage-heavy play by at least 15%. *Storage-heavy currently fails.*
- Neither extreme gets stuck.
- A careless bot, which buys at random, finishes the first run within 4× the time of the best bot.
- **A run lasts hours to days.** [decided] First guess: the best first reset comes after 3-6 hours, and deep runs on harder maps take days. [tune]
- Missing the best reset time by 20% costs less than 10%.
- Later runs on the same map may be shorter, but the best reset time stays above 1 hour. [tune]
- The longest wait for a purchase is under 3 minutes in the first 30 minutes. Later, a player who checks in three times a day always has something to buy. [tune]
- No building type fills more than half the tiles in the best runs.
- On map 1, the best first eight claims in run 4 differ from run 1 in at least three places.
- No amount can exceed 1e12 units.

Bots can show that choices matter. Only playing shows whether they are fun.

## 7. Development rules

- Work in WSL2, with Node 20 or newer (`nvm use` picks the right one). Unattended runs happen in a container that mounts only this repo.
- The outer script, not the agent, runs `verify` and merges to `main`. There is no `develop` branch.
- The agent can't edit `verify`, balance targets or golden replays. It proposes changes as a ticket.
- Work stops at each evaluation in `DECISIONS.md` until the owner records a result.
- A dev UI with presets, speed control, tick stepping and cheats is kept current by every ticket (ticket 5b). [decided]
- Three failed attempts park a ticket for the owner.
- First release: itch.io, desktop browser, local saves with text export. [default]
