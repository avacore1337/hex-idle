# How we work, and what to improve

**The owner's answers (2026-12-24):** yes to 1, 2, 5, 8 and 9. Number 4 once `CLAUDE.md` is good enough. No to 3, because they look in when they have time. 6 and 7 wait. Everything below is as it was written before that, and `CLAUDE.md` says how we work now.

Written by Claude on 2026-12-23. These are suggestions; nothing here has been changed. The numbers come from the log of our conversation, the repo and the output of the checks. What I couldn't confirm is marked **not confirmed**.

"Harness" means everything around the model: Claude Code, its settings and notes, the checks, the reviews and how changes reach you.

## The short version

The checks and reviews work well. The weak spots are around them:
- Your wishes live mostly in one very long conversation, and I don't always follow the ones I wrote down.
- You can't try a change on your phone before it is merged.
- You have to come back and look to find out that I'm done or stuck.

The first three suggestions fix most of that.

## What works, and should stay

| What | Evidence |
|---|---|
| **One command that checks everything** | `cargo xtask verify` takes about 49 seconds: formatting, rules, tests in Rust and in the browser. It was run about 200 times |
| **A separate review before a change is done** | 16 reviews whose results I could count found 50 problems, about 3 each. Examples: the Pixi map was drawn twice per frame, and "Welcome back" lost hours of news. All tests were passing at the time |
| **Small changes, one branch each** | About 130 commits and 35 merged branches in under a day |
| **Docs that say who decided what** | "decided", "default" and "tune" show what is yours and what is my guess |
| **Bots that measure the balance** | We can compare numbers before and after a change |

## What costs time or trust

**1. I don't reliably follow what you asked.** On the first day you asked why I edit files with complicated commands, because they trigger the automatic check. I saved a note to stop. Since then I have still done it often, today too: the log has roughly 200 such commands. A note was not enough.

**2. The project has no instructions file.** There is no `CLAUDE.md`. How we work (merge only on your word, a separate commit for docs, no moving camera, no puzzle game) is spread over the conversation, three saved notes and six documents. The conversation has been summarised 8 times, and each summary can lose something.

**3. One conversation for everything.** Each step makes me re-read about 227,000 tokens in the middle case, and up to 367,000. That uses up your limits faster, and old topics distract from the current one.

**4. Trying a change is awkward.** Your public page shows only what I publish by hand. While you are away you can only see unmerged work through my pictures and words. At home, your local page changes whenever I switch branches, and has shown old files.

**5. You don't know when to look.** You found out about finished work and open questions by checking in.

**6. Checks run only on this computer.** If I forget them or read the result wrongly, nothing else would notice.

**7. "Pull requests" are only links.** They open a comparison page. There is no place with the description, the review, your comments and the result together.

**8. The docs grow and overlap.** The six documents have about 13,000 words. The same subject can be in four of them; the river is in five.

**9. The browser tests are the slow part:** 46 of the 49 seconds. That is fine now, but it grows with each feature.

## Suggested changes, best first

### 1. Write a `CLAUDE.md`
- **Gives:** the rules are read at the start of every session, and again after every summary. The documentation confirms that. It fixes 2, and helps with 1 and 3.
- **What goes in:** how to run and check the game, how we branch, review and merge, your standing wishes for looks and play, and which document holds what. The documentation advises staying under 200 lines; I'd aim for 60 to 80.
- **Costs:** small. It has to stay short, or I follow it less well. It is guidance, not a lock.
- **You:** read it once and correct it.

### 2. Let GitHub check and publish, with previews
- **Gives:** every push is checked on a clean computer. `main` goes to your game page by itself, and each open branch gets its own address, such as `/hex-idle/preview/river/`. You could then try a change on your phone *before* you say "merge". Fixes 4 and 6.
- **Costs:** medium. Free for a public repo on GitHub's standard computers. They will probably be slower than yours; by how much is **not confirmed**.
- **Watch out:** all addresses share the browser's storage, so a preview would overwrite your real save. Each preview needs its own save slot, and that must be built first.
- **You:** decide if previews may be public. Change Settings > Pages > Source to "GitHub Actions" once.

### 3. Messages to your phone
- **Gives:** a notification when work is done or I need an answer. Fixes 5. I can also send screenshots to the conversation, which I should do for every visible change.
- **Costs:** nothing to build.
- **You:** install the Claude app and sign in with the same account. Then turn on "Push when Claude decides" and "Push when actions required" in `/config`. It only works while remote control is on and your computer is awake. If the computer sleeps, the session reconnects when it wakes.

### 4. A new session for each larger ticket
- **Gives:** less usage and a clearer head. The official advice is also to clear between unrelated tasks. Fixes 3.
- **Costs:** you type `/clear` and name the ticket. Anything that was only said in the conversation is lost, so do number 1 first.
- **You:** do it when a ticket is merged. I should remind you.

### 5. Lock the rules that matter, instead of only writing them down
- **Gives:** a "hook", a small program that Claude Code always runs. One could stop a commit unless the checks passed for exactly those files. Another could catch most edits made through complicated commands. Fixes much of 1.
- **Costs:** small to medium. The commit lock is reliable. The second can't recognise every case, and could sometimes stop something harmless.
- **You:** approve it, because it changes the settings of this project.

### 6. Real pull requests
- **Gives:** one page per change with description, pictures, review results and your comments. You can read and merge from your phone. Fixes 7.
- **Costs:** small.
- **You:** install GitHub's `gh` tool and sign in once.

### 7. Two saved routines
- **Gives:** "finish a ticket" (check, review, fix, docs, pictures, push, short report) and "publish" become fixed steps, called skills. They run the same way each time and only take up space when used.
- **Costs:** small. "Publish" isn't needed after number 2.
- **You:** nothing.

### 8. Tidy the docs
- **Gives:** less to read. Proposal: `DESIGN.md` says how the game *is*, `TICKETS.md` what comes next, `FEEDBACK.md` what you said, and `IDEAS.md` the rest. `PLAN_REVIEW.md` is folded into those and removed. Finished tickets become one line. Fixes 8.
- **Costs:** small, about one change to review.
- **You:** agree to the split.

### 9. A separate folder for my work
- **Gives:** your local page always shows `main`, while I work in a second copy of the repo. It also lets two tasks run at once without disturbing each other. Fixes the rest of 4.
- **Costs:** small. The second copy needs its own installed packages and disk space.
- **You:** nothing.

## Working in parallel

It suits research, reviews and changes that don't touch the same files, as with this document. It doesn't suit our normal tickets so well: most touch the same panels, map and docs, so they would have to be merged by hand. Each extra agent also uses your limits. I'd use at most two at a time, each in its own copy, and only for work that is clearly separate.

## Not worth it now

- **Automatic reviews by Anthropic on GitHub:** only for Team and Enterprise plans. The review we use now works on any plan.
- **Claude running inside GitHub:** possible with your subscription, but its app asks for wide access to your repository, and it adds little for one person.
- **Scheduled work in the cloud:** it runs with your computer off, but we have nothing that needs a schedule yet. A weekly balance report could be the first.
- **More permission rules:** I found only one command that you refused, and most work already runs without asking. A narrow rule for the check command would help a little.

## A possible order

1. Numbers 1 and 3 right away. They are small, and help from the next message on.
2. Number 2 before the river is merged, because you will want to try that on your phone.
3. Numbers 5, 6 and 8 together, between two tickets.
4. Number 4 from then on, and 7 and 9 when they are needed.

## Sources

Claude Code documentation: [instructions and notes](https://code.claude.com/docs/en/memory), [best practices](https://code.claude.com/docs/en/best-practices), [remote control and phone notifications](https://code.claude.com/docs/en/remote-control), [hooks](https://code.claude.com/docs/en/hooks-guide), [skills](https://code.claude.com/docs/en/skills), [automatic permission checks](https://code.claude.com/docs/en/permission-modes), [separate agents](https://code.claude.com/docs/en/sub-agents), [reviews](https://code.claude.com/docs/en/code-review), [Claude in GitHub](https://code.claude.com/docs/en/github-actions), [schedules](https://code.claude.com/docs/en/scheduled-tasks).
GitHub documentation: [publishing Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site), [what Actions costs](https://docs.github.com/en/billing/concepts/product-billing/github-actions).
