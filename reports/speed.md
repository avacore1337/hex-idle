# How fast the engine is

**Measured on 2026-12-25** on the owner's computer (AMD Ryzen 7 5800X, WSL2), on one thread and outside the browser. All with full optimization, not a debug build. These numbers get old: rules, maps and code change. Measure again before deciding anything on them, and put the new ones here with their date and commit.

## Now

From `cargo xtask profile <what>`, 10 seconds each. They differ by some percent from one try to the next.

*Before* is commit `a331af7`, with the island of 127 tiles. *Now* is the branch `scouts`, with 271 tiles and scouts.

| What | Before | Now | Most of the time goes to |
|---|---|---|---|
| `page`: what the page asks for at every update, on a full map | 3,100 updates per second | 1,500 | writing the whole map as text, and reading each tile |
| `bot`: the simple bot | 0.39 games of 12 hours per second | 0.25, also because it thinks more often now | trying out every possible purchase, about 75% |
| `search`: the searching bot | 1,300 plans per second | 1,340 | counting tick by tick until it can pay, and adding up income and storage |
| `time`: time that passes on a full map | 78 days per second | 36 | the soft cap, 99% |

The page needs 10 updates per second, so there is plenty of room. Thirty days away take 0.8 seconds outside the browser.

In the browser, with `everything_built`, all code of the page takes about 31 ms per second, or 3% of the time. It was 18 on the smaller island, measured the same way. Three scouts on the way add nothing that can be measured. Drawing isn't in that: without a graphics card, both islands get the same 6 pictures per second. **Nobody has measured the pictures per second on a real phone yet.**

## Larger maps

With a level 10 building on nearly every tile, measured with a program that wasn't kept. In milliseconds:

| Tiles, with sea | A day that passes | One update | Listing the whole map |
|---|---|---|---|
| 169 (the maps before scouts) | 10.0 | 0.13 | 0.3 |
| 582 | 10.3 | 0.47 | 1.1 |
| 1,114 | 10.6 | 0.93 | 2.1 |
| 2,159 | 11.5 | 1.80 | 4.0 |

Time that passes hardly depends on the map, because the income is added up once and not at every tick. The rest grows with the number of tiles.

## What could be faster

Ideas, none of them built. The gains are estimates.

- **The page only gets the tiles that changed.** Now it reads the whole map 10 times per second. Worth it before maps get beyond about 500 tiles, or to save battery.
- **The simple bot remembers the totals before a purchase.** It works them out again for each one that it tries. Maybe a fifth faster.
- **The searching bot waits in larger steps** instead of tick by tick. The largest gain for it, but the result must stay exactly that of the real game.
- **Remembering the income between updates** does little for the bots: nearly every time they ask, they have just bought something that changes it.
