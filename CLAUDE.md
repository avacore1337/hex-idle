# Hex idle

A free idle game on a hex map, made as a hobby. Rust core compiled to WASM, Vue and Pixi in the browser. The owner decides and plays; Claude builds, measures and recommends.

Keep this file under 100 lines. Rules go here only if they apply to most tasks.

## Where things are

| File | Holds |
|---|---|
| `DESIGN.md` | How the game is. Rules, architecture, the invariants (section 4), balance targets (section 6) |
| `TICKETS.md` | What comes next, and how to balance |
| `FEEDBACK.md` | What the owner said while playing, and what came of it |
| `IDEAS.md` | Loose ideas and open questions. Nothing there is decided |
| `DECISIONS.md` | Why each choice was made, and what would reopen it |
| `SHRINE.md` | What each permanent upgrade should cost and give |
| `reports/` | Measured by the bots. `docs/` has research |

Read only what the task needs. Tags: **[decided]** is the owner's word, **[default]** is Claude's guess, **[tune]** is a number to adjust. Write each thing in one file only, and update it in the same change. Write down decisions and ideas that matter, not small variations of numbers. A number that once failed is not forbidden.

## Commands

Claude's shell starts with an old Node, so begin with `. ~/.nvm/nvm.sh && nvm use`. Without it, `verify` fails and says so.

- `cargo xtask verify`: every check, about a minute. Run `cargo fmt` first. Send the output to a temporary file and read the end.
- `cargo xtask tables`: after changing `data/costs.toml` or prices in `data/buildings.toml`.
- `cargo xtask keep "<date> before <what>"`: before a balance round, for the wiki page to compare with. The page (`wiki.html` next to the game) takes all numbers from `data/` through `core`.
- `cargo run --release -p hex-sim -- report | upgrades | deep | news`: the bots' reports. `reports/plans.md` says how to run the searching bot.
- `cargo xtask profile page | bot | search | time`: which functions take the time, in 10 seconds, and a flame graph in `target/profile/`. Measure before making something faster. Earlier numbers, with dates, are in `reports/speed.md`.
- `cd web && npm run dev`: the game on http://localhost:5173. After changing Rust or `data/`, `npm run wasm` reloads it, and the game is kept.

New fields in `data/` need `#[serde(default)]`, because the golden replays use a frozen copy of the data. New terrain and buildings need a picture: `web/art/README.md`.

## Folders and branches

- **`hex-idle` stays on `main`** and serves the owner's game on port 5173. Don't build or switch branches there while they play. The exception is updating it after a merge.
- **`../hex-idle-work` is where Claude works**, one branch per change. Show a branch with `npx vite --port 5174`, which has its own saved game.
- There is no `develop`. One pull request per change into `main`. No `gh` here: give the link `https://github.com/avacore1337/hex-idle/compare/main...<branch>?expand=1`.
- **Merge into `main` only on the owner's word.** Pushing branches is fine without asking. Changes to only tickets, notes and ideas in `.md` files can be merged when they are done.
- **GitHub runs `verify` on every push and publishes the game**: `main` to https://avacore1337.github.io/hex-idle/ once it passed (without cheats, and with the dev menu in `/dev/`), any other branch right away to `/hex-idle/preview/<branch>/` with its own saved game. Delete a merged branch on GitHub too, and its preview goes away. Never build `gh-pages` by hand. `.github/PUBLISHING.md` says how to see how a run went.
- To merge: bring `main` into the branch in the work folder, run `verify` there, then fast-forward `main`. No hook checks a merge that git does by itself.
- Changes to `.md` files get their own commit, before the code.

## A change, from start to end

1. Make a branch in the work folder.
2. Build it, with tests. Keep the dev menu current: whatever is new can be set, triggered or inspected there, with a preset if it takes long to reach by playing. Name the branch and the best preset for trying it in `web/start.mjs`: the preview and port 5174 then open with it.
3. Look at visible changes yourself, on a computer and a phone screen.
4. `cargo xtask verify`, then the code-review skill (medium) for anything beyond numbers and text. Fix what it finds.
5. Commit, push, and report: what changed, what to try and where, and whether a new game is needed.

Two hooks watch this. A commit is refused if its files haven't passed `verify` as they are (`.md` files are free). Shell commands that edit project files are stopped.

## How to work

- **Edit files with Edit and Write**, not with scripts or `sed -i`. Keep shell commands short and simple.
- **Quick iterations.** Answer "would this change much?" with an estimate or a quick check, not with a new balance round. While building features, only check quickly that the game is roughly playable. Some drift is fine. Full balance passes come when the owner asks, and ideas for the next one go into note 59 of `FEEDBACK.md`.
- Notes about balance go into `FEEDBACK.md`. Change numbers when the owner asks for it.
- The owner judges results and reads `.md` files, not code. Report in plain words, short, with numbers that matter in the game.
- They look in when they have time. Don't wait for small answers: pick the sensible option and say so. Send no notifications.
- **Keep new things few.** Don't add kinds, names or pictures that the owner didn't ask for. Take the simplest version, and suggest the rest.
- Never loosen a check or a balance target to make something pass. Ask.
- Golden replays may be recorded again after a deliberate rule change. Find the exact cause first, and tell the owner why.
- Old saves don't have to keep working. Say when a new game is needed.
- A larger ticket deserves a new session. Whatever the next one must know belongs in these files.

## What the game should be

- **Not a puzzle.** A mediocre plan still gets there, in about 4 times the time. Nobody gets stuck.
- It starts restrictive and opens up bit by bit, with something new about every run.
- The first reset comes after 60 to 120 minutes. Then a few visits a day are enough.
- Limits only nudge. Nothing forces long runs.
- **Assume that players know the genre.** Keep tooltips and other text in the game short: what is special here and the numbers, not how idle games work.
- **The game describes, it doesn't talk to the player.** No "you" or "your". Such as "Above cap of 995: income slows down. Build warehouses."
- **The first few runs come first.** Don't balance island 2, gold or the Sea chart until the owner is happy with those.

## How it should look

- The camera never moves by itself, and nothing jumps or changes size under the mouse.
- No thick black lines and no distracting movement. Calm motion such as windmill sails is fine. No evening or night.
- Pictures come from the KayKit packs, in one style. Models used as they are need no approval, also when placed, turned or resized. Minor changes to a model, such as a new colour or the windmill's separate sails, are fine to make, but the owner approves each one before it is merged. Show them a picture.
- It must work on a phone: tap instead of hover, compact panels, easy on the battery.
- No rules or prices are worked out in `web/`. `core` says what is possible and why not.
