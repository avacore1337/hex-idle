# Feedback

What the owner said while playing, as long as something is still to be done or watched. **The owner** is what they said. The rest is Claude's, and not decided.

- New notes go under "Open", with the next number (73) and the date. While a branch waits for a merge, a note says whether it is about that branch or about the game in general.
- **When a note is done, it goes away.** How the game works then is in `DESIGN.md`, and what is left to build is in `TICKETS.md`. If a wish behind it still counts, it goes under "What the owner wants".
- **A number the owner once picked isn't a wish.** It fitted the game of that day. Only what they wanted to reach with it counts.
- Notes that other files mention and that aren't here are in git: `git log -p FEEDBACK.md`. The first large clean-up was on 2026-12-27.

## Open

### 59. For the next big balance pass (2026-12-26)
All of this waits until the owner asks for the pass (ticket 21). Add new ideas for it here.

**The owner:** no full passes in the middle of building features. The balance may drift a bit.

**The player who looks in now and then**
- **The owner (2026-12-27):** three times a day is a bit too little. Such a player still plays for up to 10 minutes at a time in the beginning, and has the longer waits towards the end. They complete the game with far less effort than somebody who is always there.
- The bot for this plays for an hour at the very start, and after that comes back only three times a day, also right after starting a new run. Give it more visits early on and fewer later. How many is open, and so is the target of 4 to 7 days.
- Do this first. The bot now needs 7½ days, since warehouses hold half as much, but that says little before it plays like such a person.

**Income**
- **The owner:** it should probably rise by a factor for each level too, and not by a small constant.
- Now each level adds the same amount, twice what level 1 makes, and its price is ×2.5 the one before. So each level takes about 2.5 times as long to pay for itself as the last.
- The factor has to stay below that ×2.5, or higher levels pay off faster than lower ones. With ×1.8, level 8 makes 61 instead of 15. With any factor up to ×2, levels 2 and 3 make less than now, unless level 1 makes more.
- High levels then matter more and land less, and stores fill faster.

**More of the same kind: needs the closest attention**
- **The owner (2026-12-27):** the way I've played it, it hasn't held me back very much at all early in the game. I might want a steeper curve, and upgrades that counter it later on, but that depends on how it feels now.
- Now it is ×2.3 for each one you have. Four upgrades already bring it down to ×1.7, for one kind of producer each, but they come late. With a steeper curve they are worth more, and a first level could come earlier.
- Watch the careless bots. At ×2.6, two of the five needed 17 and 18 hours for their first 4 relics, on the old island.

**Warehouses**
- **What the owner wants:** one isn't enough past the first few levels, unless upgrades make up for it. How many to build, and how many other buildings instead, is a choice. The storage upgrades at the shrine have a purpose, preferably not only for long-term players.
- For that, their room was slashed several times until 2026-12-27, and their levels became much more expensive. Check whether it is enough now, and whether coming back in the morning of the first run is still worth it.
- The castle's own warehouse got better in comparison, because it doesn't pay for levels.

**Churches and long runs**
- **The owner (2026-12-27):** long runs are church runs. So it's fine that churches give most of the relics there.
- Castle level 5 gives only 1 relic more than level 4, for as much as two or three churches. It needs a better reason.
- **Faith was made stronger without measuring:** its boosts doubled, and Hymns are new. They multiply each other: together they turn 9 relics from faith into about 30, by hand. Check that waiting doesn't become better than playing.
- Cathedrals and Parishes pay for themselves only after about 29 and 51 runs, by hand, and the game is won after 15 to 19. Bell towers and Abbeys are probably too expensive too.

**Scouts and ruins**
- Loose relics run out after about 4 hours, so a second or third scout only brings them sooner. Should ruins hold more, or are scouts for the start of a run?
- The first scout is strong: 41 relics after 8 hours in run 4 instead of 30. The owner wanted to see how that feels.

- **Watchtowers and markets** are switched off since 2026-12-27. Once the rest is tuned, see whether anything is missing without them.

**Smaller things**
- **Metal** was cut by 20%, with fewer but better rich mountains, and not measured. How much later does castle level 3 come, and does anybody still build mines on hills?
- **Supplies:** are levels 2 and 3 worth 2 and 3 relics now? They were raised twice, and the last time wasn't measured.
- **Careless play** takes 6 to 10 times as long as the best, and the target is 4. Two of the five careless bots need about 15 hours for their first 4 relics.
- **Boosters:** for the same percent, smelters and windmills cost a bit more than mills and yards. 57 timber and stone for each would make them equal, and 70 food for the tavern.

## What the owner wants
Wishes that outlive the numbers, and aren't in `CLAUDE.md` or `DESIGN.md`.

- **Short and deep runs may take turns being the best.** Players who rush and players who push one run for long should both find upgrades for them at the shrine.
- **Building away from the centre should be a choice,** and active play should have some reward without being needed. The larger island and the scouts have almost solved this. More encouragement may come later, see "Land" in `IDEAS.md`.
- **Upgrades for more places to build** needn't be strong. They take away some frustration, and that is worth something too.
- **The player looks in** about once a minute at first, and every 30 minutes later.
- **The birds are gone** because they were distracting. They come back only if they get much better.
