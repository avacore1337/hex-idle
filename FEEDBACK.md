# Feedback

What the owner said while playing, as long as something is still to be done or watched. **The owner** is what they said. The rest is Claude's, and not decided.

- New notes go under "Open", with the next number (73) and the date. While a branch waits for a merge, a note says whether it is about that branch or about the game in general.
- **When a note is done, it goes away.** How the game works then is in `DESIGN.md`, and what is left to build is in `TICKETS.md`. If a wish behind it still counts, it goes under "What the owner wants".
- **A number the owner once picked isn't a wish.** It fitted the game of that day. Only what they wanted to reach with it counts.
- Notes that other files mention and that aren't here are in git: `git log -p FEEDBACK.md`. The first large clean-up was on 2026-12-27.

## Open

### 45. Building away from the centre, and a reward for active play (2026-12-25)
**The owner:** I want more choice in area. Building further away should be a choice if there is some nice land. Churches pretty much only reward passive play, so something with a reward for active play is interesting. It shouldn't be strictly needed.

- **Partly built:** the larger island between a river and mountains, better ruins farther out, and scouts, who are faster near your land.
- **Still true:** far land itself is no better than near land. Ideas for that are in [`docs/outward.md`](docs/outward.md).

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

**Warehouses**
- **The owner,** several times: they are too good, and one is enough. Since then their levels became much more expensive, and their room was cut in half (2026-12-27).
- Check whether a second one is worth its land now, and whether coming back in the morning of the first run still is.
- The castle's own warehouse got better in comparison, because it doesn't pay for levels.

**Churches and long runs**
- Churches give more than half of the relics in long runs, and the guideline is that nothing does. In the owner's run of 7 hours, on the old island, it was 33 of 40.
- After about 2 hours, only the next church was left to wait for. Long runs need a second goal, best one that uses food, because most of it was left over.
- Castle level 5 gives only 1 relic more than level 4, for as much as two or three churches. It needs a better reason.
- **Faith was made stronger without measuring:** its boosts doubled, and Hymns are new. They multiply each other: together they turn 9 relics from faith into about 30, by hand. Check that waiting doesn't become better than playing.
- Cathedrals and Parishes pay for themselves only after about 29 and 51 runs, by hand, and the game is won after 15 to 19. Bell towers and Abbeys are probably too expensive too.

**Scouts and ruins**
- Loose relics run out after about 4 hours, so a second or third scout only brings them sooner. Should ruins hold more, or are scouts for the start of a run?
- The first scout is strong: 41 relics after 8 hours in run 4 instead of 30. The owner wanted to see how that feels.

**Smaller things**
- **Metal** was cut by 20%, with fewer but better rich mountains, and not measured. How much later does castle level 3 come, and does anybody still build mines on hills?
- **Supplies:** are levels 2 and 3 worth 2 and 3 relics now? They were raised twice, and the last time wasn't measured.
- **Careless play** takes 6 to 10 times as long as the best, and the target is 4. Two of the five careless bots need about 15 hours for their first 4 relics.
- **Boosters:** for the same percent, smelters and windmills cost a bit more than mills and yards. 57 timber and stone for each would make them equal, and 70 food for the tavern.

## What the owner wants
Wishes that outlive the numbers, and aren't in `CLAUDE.md` or `DESIGN.md`.

- **Short and deep runs may take turns being the best.** Players who rush and players who push one run for long should both find upgrades for them at the shrine.
- **Upgrades for more places to build** needn't be strong. They take away some frustration, and that is worth something too.
- **The player looks in** about once a minute at first, and every 30 minutes later.
- **The birds are gone** because they were distracting. They come back only if they get much better.
