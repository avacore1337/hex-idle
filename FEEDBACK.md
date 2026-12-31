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
- Since the branch `balance-pass`, the bot for this leaves when little happens and stays away longer as income flattens. It is there for about 15% of the time.

**The full pass of 2026-12-31, on the branch `balance-pass`**
- Time to win on 20 islands: always there 22 to 23 hours in 22 runs, semi-idle 39 to 44 hours in 19 (two islands: 60), looking in 69 to 95 hours in 15 runs.
- That is 3 to 4 days when looking in, against the target of 4 to 7, and 15 runs against 12 to 14.
- **The owner played the first run and is happy with it (2026-12-31):** 4 relics in 1 hour 20 minutes, with time skips. The bot that is always there takes 1 hour 44 minutes, because it doesn't save for the castle. The search that tries many plans takes about 55 minutes.
- **The owner's second run (2026-12-31):** 4 relics in 45 minutes, thanks to Blessing and boosters of more than +60% on almost all tiles. The search that tries many plans takes 38 minutes with Blessing, Lumber mill, Mason's yard and Smelter.
- **`budget` makes short runs look too weak:** it tries too few plans. For the first run it found 3 relics after 1½ hours, and a longer search finds 4 every time. Measure again before using it to compare lengths of runs.

**Income**
- **The owner:** it should probably rise by a factor for each level too, and not by a small constant.
- On the branch `balance-pass` it is ×1.6 per level. Levels 2 to 6 make less than before, and from level 7 on they make more. So the first run takes a bit longer.
- Upgrades from the shrine then keep paying off, and 12 hours in a few short runs bring more than starting with one of 6 hours.

**More of the same kind: needs the closest attention**
- **The owner (2026-12-27):** the way I've played it, it hasn't held me back very much at all early in the game. I might want a steeper curve, and upgrades that counter it later on, but that depends on how it feels now.
- On the branch `balance-pass` it is ×4 for each one you have. The bots that plan well are no slower than at ×3, and the one that looks in wins up to a day sooner.
- **It hurts in short runs, but not in long ones.** There, buildings are at level 13 to 18, and those levels cost far more than the tenth building of a kind. So Forest villages, Quarry towns and Mining towns save nothing, not even at ×5. When one level takes away 90% of the increase, it's 0 to 4% (2026-12-31). A real pain there takes another rule.
- The careless bots all get through: 7 to 15½ hours for their first 4 relics, and 5 times as long as the best one. It was 8 times.

**Warehouses**
- **What the owner wants:** one isn't enough past the first few levels, unless upgrades make up for it. How many to build, and how many other buildings instead, is a choice. The storage upgrades at the shrine have a purpose, preferably not only for long-term players.
- For that, their room was slashed several times until 2026-12-27, and their levels became much more expensive. On the branch `balance-pass`, a good player builds 1 to 3.
- **For whoever looks in once an hour,** Full holds saves 11 to 14% of the time and Castle cellars about 19%. Somebody who is always there saves 3 to 9% with the first, and nothing with the second. Carpenters and Barns save nothing for either.

**Churches and long runs**
- **The owner (2026-12-27):** long runs are church runs. So it's fine that churches give most of the relics there.
- Castle level 5 gives only 1 relic more than level 4, but a good player with some upgrades has it after 1½ hours anyway. More relics or income there change neither the number of runs nor the time to win (2026-12-31).
- **Faith was made stronger without measuring:** its boosts doubled, and Hymns are new. They multiply each other: together they turn 9 relics from faith into about 30, by hand. Check that waiting doesn't become better than playing.
- On the branch `balance-pass`, Cathedrals and Abbeys cost a third of what they did. Parishes are stronger and don't need Cathedrals any more.

**Scouts and ruins**
- Loose relics run out after about 4 hours, so a second or third scout only brings them sooner. Should ruins hold more, or are scouts for the start of a run?
- The first scout is strong: 41 relics after 8 hours in run 4 instead of 30. The owner wanted to see how that feels.

- **Watchtowers and markets** are switched off since 2026-12-27. Once the rest is tuned, see whether anything is missing without them.

**The first ship that wants 5 relics (collecting feedback, nothing changed yet)**
- **The owner (2026-12-31):** whoever takes only 4 relics in the first runs hits a wall in the third one, which needs 5. The game must tell them what to do.
- The first 4 relics are castle level 3 and the two nearest ruins. What comes next is a church, for 1 relic, or the third ruin, 5 steps away: 50,000 metal for 2 relics. Which one is quicker depends on the upgrades, so a hint should name both.
- **The owner's third run:** 4 relics after 38 minutes, 5 after 1 hour 3 minutes with a church, 7 after 1 hour 25 minutes with the third ruin. They bought nothing for 14 minutes before the church, while metal stood still at 12 per second. With the same upgrades, the search has 5 after 43 to 48 minutes. Wooded slopes was bought and never used.

**Fewer places to build at the start (collecting feedback, nothing changed yet)**
- **The owner (2026-12-31):** Mason's yards shouldn't be possible on hills at the start. I want to start with more restrictions, or the upgrades for more places to build have no value.
- At the start, five land buildings fit on two kinds of land: the mine on hills and rich mountains, the Mason's yard on plains and hills, and the Smelter, the Tavern and the Town hall on plains and fields.
- No upgrade gives any of these second places, so each one taken away needs an upgrade that gives it back, or stays away for good.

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
