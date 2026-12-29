# Does lexis make an agent better?

60 runs of Claude Haiku 5.5 on ten repositories lexis had never seen (`repos.txt`), half of them told of `lexis audit`, otherwise the same words.

## Five planted faults in each of 20 copies

Both arms were told which five kinds to look for. Names of the planted code were made ordinary. Scored by a key.

| found, of 20 each | with lexis | without | lexis alone |
|---|---|---|---|
| reversed dependency | 12 | 13 | 13 |
| tangle | 10 | 7 | 13 |
| leak | 6 | 6 | 3 |
| copied type | 15 | 11 | 16 |
| copied directory | 20 | 20 | 20 |
| **all of 100** | **63** | **57** | **65** |
| output tokens a run | 20,100 | 34,300 | |
| tool calls a run | 22 | 35 | |
| minutes a run (14 at a time) | 1.9 | 3.4 | |

- The difference of 6 may be chance: 95% range by repository -4 to 16; better on 9 copies, equal on 6, worse on 5. The saving is not small: about 40% fewer output tokens and calls.
- **It anchors.** Of the 35 faults lexis missed, agents with it found 6, agents without 13. Lexis or the plain agent, taken together, would have 78.
- **It is not all used.** 8 faults that lexis had were not in the answer; 7 of them stood in its default output. Every run cut that output with `head`.
- **Leaks: 3 of 20.** Round 8 of the field test had 82%, with planted code called `saveOrderToDatabase`. With ordinary names (`archiveOrder`) lexis mostly does not see it. That earlier figure flattered.

## The four worst problems of untouched code

79 claims, read against the code by the author of lexis (a language model) with the arm hidden and sentences on the tool removed.

| | with lexis | without |
|---|---|---|
| claims | 40 | 39 |
| true / partly / false | 38 / 1 / 1 | 38 / 1 / 0 |
| worth acting on | 29 | 30 |
| output tokens, calls a run | 9,300, 10 | 13,000, 18 |

No difference in quality; about 30% fewer tokens.

## Mind

The planted kinds are the kinds lexis looks for, which favours it. One run for each copy and arm. All agents saw the notes and messages of the session and so knew that lexis exists; none without it used it, and none went near the key.

## Second duel: what changed, frozen before new repositories were fetched

- A driver brought in among business files is a leak whatever the functions are called, unless the files beside it bring in such a library too. On the 20 copies above 3 -> 10 (seen now); on 43 real repositories 4 new claims.
- `lexis audit --brief`: one screen, sure claims first, and what was **not** checked.
- Test: ten new repositories, two copies each, both arms once, 40 runs. The leaks are planted with other libraries than before. Asked: does the arm with lexis find more, does it still find less than the plain one
  where lexis is blind, and how many leaks does lexis find by itself.

## Third to fifth duel

**Third** (`third/`, 20 copies, 96 faults, brief with leads): 71 found with lexis, 56 without; 95% by repository 5 to 25.
The ten repositories had all been used in earlier rounds of the field test, which was noticed only during the run. It counts as practice.

**Fourth** (`fourth/`, 20 copies, 98 faults, same frozen build, ten repositories never used before): 74 with, 64 without;
95% by repository −3 to 23. **Not clear.** Output tokens 18,100 against 40,800, calls 21 against 41. The brief showed 88 of the 98.

Two other layouts of the brief were then tried on the same copies: 70 and 68. No better.

**What the task measures.** Agents had two guesses for each kind and were to name what "looks put in". Many of their misses are true
breaches that nobody planted: in pixelfed a model imports a controller and calls it. A tool that shows more true breaches makes that guess harder.

### Fifth duel: written down before it was run

The task is changed after seeing these results, so it is fixed here first, and run once, on ten repositories never used before (`fifth/pins.txt`,
checked by a script against every list).

- Task: list *every* breach of the five kinds that can be confirmed in the code, at most 40. Nothing says that faults were planted.
- 20 copies, 100 planted faults, two runs for each side: 80 runs of Haiku 5.5.
- **Primary:** planted faults found, right kind and right place, mean of the two runs. lexis wins clearly if the 95% interval by repository
  (bootstrap of the ten differences) lies above zero.
- **Guard:** of the other findings, 100 for each side are drawn at random and judged without knowing the side: is it true, is it a breach.
  The win does not count if the share of true breaches with lexis is more than 10 points below that without.
- Tokens and calls are reported, not judged.

### Fifth duel: result

80 runs, none empty, no agent saw the key.

| planted faults found, of 20 (mean of two runs) | with lexis | without | on lexis's screen |
|---|---|---|---|
| reversed | 8 | 1.5 | 14 |
| tangle | 9 | 1.5 | 12 |
| leak | 9 | 6.5 | 7 |
| copied type | 12.5 | 12.5 | 15 |
| copied directory | 20 | 15.5 | 20 |
| **all 100** | **58.5** | **37.5** | 68 |

- **Primary: passed.** Difference 21, 95% by repository 7 to 33. Better on 15 copies, equal on 2, worse on 3. Runs: 57 and 60 against 36 and 39.
- **Guard: passed.** Of 100 other findings a side, drawn at random and judged blind, 57 and 57 were true breaches (98 and 92 were true as stated). The interval of that
  difference is −14 to 14, so a small loss of quality cannot be ruled out. Judges were Sonnet; 18 verdicts were checked by hand against the code before the sides were known, and all stood.
- 24,600 output tokens and 16 calls against 50,500 and 38.
- Worse with lexis on two of the ten repositories: baserow (2.5 against 5) and druid (5 against 6).

**What this does not show.** One small model, one task, planted faults of the kinds lexis looks for, made and scored by its maker. In the task before, with two guesses for each kind, the lead on unseen
repositories was 10 of 98 and not clear.

## Sixth duel: Sonnet instead of Haiku. Written down before it was run

Same 20 copies, same task, same frozen build as the fifth (`c76012e`); no rule of lexis has changed since those repositories were first seen. One run for each side, 40 runs of Sonnet.

- **Primary:** planted faults found; lexis wins clearly if the 95% interval by repository lies above zero.
- **Guard:** 60 other findings for each side, judged blind; the share of true breaches with lexis is not more than 10 points lower.
- Also asked: which faults that lexis shows does Sonnet still leave out, and which does it find that lexis does not show. These are for improving lexis; after that the copies are spent.

### Sixth duel: result

40 runs of Sonnet, none empty, no agent saw the key.

| planted faults found, of 20 | with lexis | without |
|---|---|---|
| reversed | 15 | 12 |
| tangle | 12 | 7 |
| leak | 15 | 10 |
| copied type | 18 | 16 |
| copied directory | 20 | 18 |
| **all 100** | **80** | **63** |

- **Primary: passed.** Difference 17, 95% by repository 9 to 24. Better on 12 copies, equal on 7, worse on 1.
- **Guard: passed, but narrowly.** Of 60 other findings a side, judged blind, 37 were true breaches with lexis and 42 without: 8 points lower, where 10 was the limit. The 95% interval, −25 to 8 points,
  allows a real loss. 12 verdicts were checked by hand before the sides were known; all stood.
- **No saving:** 19,700 output tokens and 23 calls with, 20,400 and 21 without. Haiku halved its tokens with lexis; Sonnet does not.
- With lexis, Sonnet left out 4 of the 68 faults on the screen and found 16 of the 32 that were not. Without it, Sonnet found 12 of those 32, 5 of them leaks.

The copies are spent: whatever is learned from them must be tested on others.

## The scripts

One set, in `tools/`, for all rounds; what differs between rounds is an argument. The keys and answers are in this directory, so every table above can be worked out again:

    DUEL=fifth python3 -I eval/duel/tools/score.py

`DUEL` is empty for the first round, else `third`, `fourth`, `fifth` or `sixth`. The scripts used to be copied for each round and read their keys from a temporary directory; lexis reported the copies.
The merged ones gave all published scores again.

## Seventh duel: Opus at low effort. Written down before it was run

The same 20 copies, task and frozen build (`c76012e`) as the fifth and sixth, so that the three models can be compared; no rule by which lexis finds these faults has changed since. 40 runs of Opus 5.6, one for each side of each copy.

- **Primary:** planted faults found; lexis wins clearly if the 95% interval by repository lies above zero.
- **Guard:** 100 other findings for each side (60 last time left too much open), judged blind by Sonnet; the share of true breaches with lexis is not more than 10 points lower.
- **Helpful** means both hold. If only the guard holds and the work is at least a quarter less, it is cheaper but not better. Otherwise it is not helpful for this model.

One change: each agent has a directory of its own for notes. Before, they shared one, where saved output of lexis lay about; the transcripts of all 60 earlier runs without lexis were searched, and none had seen any.

### Seventh duel: result

40 runs of Opus 5.6 at low effort, none empty. No agent saw the key, none without lexis saw anything of it.

| planted faults found, of 20 | with lexis | without |
|---|---|---|
| reversed | 15 | 15 |
| tangle | 13 | 10 |
| leak | 19 | 15 |
| copied type | 18 | 16 |
| copied directory | 20 | 19 |
| **all 100** | **85** | **75** |

- **Primary: not passed.** Difference 10, 95% by repository −2 to 23. Better on 8 copies, equal on 10, worse on 2. Discourse and matomo give 9 of the 10.
- **Guard: passed.** Of 100 other findings a side, 79 were true breaches with lexis and 83 without (95% of the difference: −15 to 7 points).
- **Not cheaper either:** 16,700 output tokens and 18 calls against 19,000 and 19: 12% less, where a quarter was asked.
- **So, by the rule: not shown to be helpful for this model.** More runs were not added to push the interval over the line.

A first round of judging was thrown away whole: the claims had been moved and most judges found no file. In the second one claim was skipped; the grader judged it before the sides were known, and checked 15 others, which stood.

### The three models side by side

| | with lexis | without | lead, 95% | other findings that are true breaches | output tokens |
|---|---|---|---|---|---|
| Haiku 5.5 (two runs) | 58.5 | 37.5 | 21, 7 to 33 | 57% and 57% | 24,600 and 50,500 |
| Sonnet 5.6 | 80 | 63 | 17, 9 to 24 | 62% and 70% | 19,700 and 20,400 |
| Opus 5.6, low effort | 85 | 75 | 10, −2 to 23 | 79% and 83% | 16,700 and 19,000 |

The better the model, the less lexis adds. Averaged over the three the lead is 16 (7 to 24), a sum made afterwards and not a test that was fixed before.
In none of the three were the other findings better with lexis. All three used the same ten repositories, so this is one sample of code seen by three readers.

## Eighth and ninth duel: against the clock, several times over. Written down before they were run

Asked for: does lexis help a strong model, how long do things take, and is the result steadier with it? What was wrong with the rounds before: nobody was timed, each copy was run once, and the planted code had a style of its own. In the seventh, 5 of 20 runs on each side searched for that style (`archive|purge`), so part of what was found was the planter.

- **Copies:** ten repositories never used before (`eighth/pins.txt`), one copy each. Sonnet agents that were told nothing of lexis wrote two faults of each kind into each, inside existing functions, in the style of the code around (`tools/plant.js`): 99 faults. Every change was held against the original, and the diffs read. lexis was not run on them before its build was frozen.
- **Clock:** 120 seconds from an agent's first command, the run time of lexis included. Findings go on a pad that stamps each and shuts when the time is over (`tools/box8.py`). Only the pad counts.
- **Runs:** Sonnet 5.6 at low effort, three a side for each copy (60). Then Opus 5.6 at low effort, two a side (40). The same frozen build for both, whatever the first shows.
- **Primary:** planted faults on the pad when time is up, the mean over the runs of a copy; clear if the 95% interval by repository lies above zero.
- **Time:** the same at 30 and at 60 seconds, and the second at which the side with lexis has what the other side has at the end.
- **Steadiness:** of the planted faults that either of two runs found, the share both found; clear if the interval lies above zero. Beside it, the share of all findings that both runs name, the spread of the score, and the spread of the grade from 1 to 10 that agents give the code. A side that finds next to nothing is steady too, so these are read beside the score.
- **Guard:** 100 other findings a side, judged blind; the share of true breaches with lexis is not more than 10 points lower.

Two rounds of practice on old copies came first (Sonnet, 24 runs each); their numbers are not part of the result.

### What came out

| 99 planted faults, 120 seconds | Sonnet with | without | Opus with | without |
|---|---|---|---|---|
| **Found when time is up** | **43.0** | **23.0** | **50.0** | **46.5** |
| lead, 95% by repository | 20.0 (11.3 to 28.0), clear | | 3.5 (−9.5 to 16.5), not clear | |
| found at 15 s | 27.0 | 2.0 | 19.5 | 7.0 |
| found at 30 s | 40.3 | 13.3 | 40.0 | 26.0 |
| lead at 30 s | 27.0 (22.7 to 31.3), clear | | 14.0 (4.5 to 23.0), clear | |
| found at 60 s | 43.0 | 22.0 | 49.5 | 45.5 |
| **Of the faults either of two runs found, both found** | **84%** | **33%** | **81%** | **56%** |
| lead in points | 51 (40 to 62), clear | | 25 (7 to 44), clear | |
| all findings named by both runs | 55% | 17% | 60% | 31% |
| spread of the score (sd) | 0.49 | 1.48 | 0.71 | 0.92 |
| spread of the overall grade (sd) | 0.23 | 0.17 | 0.14 | 0.14 |
| output tokens a run | 4,344 | 5,772 | 4,791 | 5,888 |
| other findings that are real breaches (100 a side) | 48% | 52% | 58% | 58% |

- **Score:** clear for Sonnet, not for Opus.
- **Time:** the side with lexis has what the other ends with after 15 seconds (Sonnet) and between 45 and 60 (Opus). After a minute hardly anybody adds anything, so a longer box would not have changed this.
- **Steadiness:** what is found is steadier with lexis for both models. The grade from 1 to 10 is not: it hardly moves on either side.
- **Guard:** held in both rounds (4 points lower and equal), but the intervals are wide: −15 to 8 and −13 to 13.
- **Copied types** are where lexis cost Opus something: 1.0 with, 4.5 without. The copies had been renamed, and this build only looked for the same name.

Limits: whoever built lexis also wrote the rules and did the scoring; the faults are of kinds lexis looks for; one low effort level; one side without lexis handed in an empty pad in each round. The judges' verdicts were checked by hand on 12 findings, and only after the sides were known; all 12 held. The Mac slept that night, but in none of the runs.

## Tenth and eleventh duel: the same again on ten new repositories. Written down before they were run

Why again: the build of the eighth and ninth missed every renamed copy of a type and more than half of the leaks. That was put right on those ten copies, so they can prove nothing any more. In practice on them, Sonnet with the new build found 49 instead of 43 (20 runs).

- **Build:** `35a447d`, frozen before any of the new repositories was downloaded. It is used for both duels, whatever the first shows, and is not run on the copies before they start.
- **Copies:** ten repositories never used before (`tenth/pins.txt`), one copy each, faults planted by Sonnet agents that are told nothing of lexis, as in the eighth (`tools/plant.js`).
- **Clock, pad, prompts:** as in the eighth, 120 seconds.
- **Runs:** two a side for each copy: Sonnet 5.6 at low effort first (40), then Opus 5.6 at low effort (40).
- **Primary, Opus:** planted faults on the pad when time is up; clear if the 95% interval by repository lies above zero.
- **Time:** the same at 30 seconds. This was clear in the ninth duel, but only looked at beside other numbers; here it is asked for in advance.
- **Steadiness:** of the planted faults that either of two runs found, the share both found; clear if the interval lies above zero.
- **Guard:** 100 other findings a side, judged blind; the share of true breaches with lexis is not more than 10 points lower. A sample is checked by hand before the sides are known.
- **Void:** a run during which the Mac slept counts for neither side, and is run again.
- No further runs are added after seeing the numbers.

### What came out

| 100 planted faults, 120 seconds | Sonnet with | without | Opus with | without |
|---|---|---|---|---|
| **Found when time is up** | **41.5** | **25.0** | **47.5** | **46.5** |
| lead, 95% by repository | 16.5 (2.5 to 30.0), clear | | 1.0 (−11.0 to 13.5), **not clear** | |
| found at 15 s | 30.0 | 4.0 | 15.0 | 13.0 |
| found at 30 s | 41.0 | 12.0 | 36.5 | 26.0 |
| lead at 30 s | 29.0 (15.0 to 42.5), clear | | 10.5 (−1.5 to 23.5), **not clear** | |
| found at 60 s | 41.5 | 24.5 | 46.5 | 43.0 |
| **Of the faults either of two runs found, both found** | **93%** | **36%** | **79%** | **69%** |
| lead in points | 59 (41 to 78), clear | | 9 (−13 to 32), **not clear** | |
| all findings named by both runs | 45% | 16% | 52% | 33% |
| lead in points | 28 (19 to 38), clear | | 19 (9 to 27), clear | |
| spread of the overall grade (sd) | 0.28 | 0.21 | 0.21 | 0.21 |
| output tokens a run | about 4,200 | about 6,500 | 5,374 | 7,293 |
| other findings that are real breaches (100 a side) | 48% | 47% | 47% | 51% |

- **Opus: no.** The primary, the lead at 30 seconds and the steadiness of planted faults all miss their mark. The clear lead at 30 seconds of the ninth duel did not come back. Only the share of all findings that two runs both name is clearly higher.
- **Sonnet: yes**, on all three.
- **The grade** from 1 to 10 is no steadier with lexis for either.
- **Guard:** held (1 point higher, 4 lower); intervals −19 to 20 and −15 to 8.

**Why not Opus** (`tenth/why.py`, looked at afterwards). The brief shows 47 of the 100 faults, `--all` 22 more, 31 are not seen at all. In 40 runs:

| Chances to find a fault that lexis | Opus with | without |
|---|---|---|
| shows in the brief | 82 of 94 | 60 of 94 |
| keeps for `--all` | 4 of 44 | 14 of 44 |
| does not see | 9 of 62 | 19 of 62 |

What Opus gains on the first line it loses on the other two: it works through the list and looks no further. The limit of 40 findings adds to that: 17 of 20 runs with lexis filled it, 15 of 20 without. In repositories with this many breaches of their own, part of the score is which 40 are picked.

**Void runs.** The Mac slept through 21 of the 40 Sonnet runs, and through their first repeat. Both attempts are in `tenth/void/`; they were picked out by time alone (`tools/void.py`) before anything was scored. The second repeat and all Opus runs are clean.

**The judges.** One verdict of 355 was a placeholder; it was decided by hand before the sides were known. Of 14 claims judged by hand beforehand (`tenth/own.json`), the judges agree with 11 on whether they are true, but with only 7 on whether they are a real breach. They were stricter each time, and on three they had read the code better. So the level of that last row is soft; the comparison between the sides is less so, as nobody knew them.

Limits as before: whoever built lexis wrote the rules and did the scoring, the faults are of kinds lexis looks for, and only low effort was tried.

## Twelfth and thirteenth duel: a brief that sends the reader on. Written down before they were run

Changed since: the brief shows more in the same room, tells readers to choose and then to search for what it cannot see, and takes 8 seconds instead of 35 on the largest repository. In practice on the ten copies of the tenth, which it was tuned on, Sonnet found 49 instead of 41.5 (20 runs), and 8 of 70 instead of 0 of 70 of what the brief does not show.

- **Build:** `7eb6029`, frozen before the new repositories were downloaded, used for both duels.
- **Copies:** ten repositories never used before (`twelfth/pins.txt`), planted as in the tenth.
- **Runs:** Sonnet 5.6 low, two a side (40), then Opus 5.6 low, two a side (40), 120 seconds each.
- **One change to the task, for both sides:** at most 60 findings instead of 40. 32 of the 40 Opus runs filled the 40, so the limit decided part of the score.
- **Primary, Opus:** planted faults on the pad when time is up; clear if the 95% interval by repository lies above zero.
- **Also asked in advance:** the same at 30 seconds; the share of faults either of two runs found that both found; the spread of the overall grade.
- **Guard:** 100 other findings a side, judged blind; the share of real breaches with lexis not more than 10 points lower.
- **Void** runs as before. No runs are added after seeing the numbers.
- **This is the third try on Opus.** Whatever it shows is reported beside the two that failed, not instead of them. With three tries, one interval just above zero is weaker evidence than it looks.

### Results

All 80 runs are clean: none slept through, none without lexis used it.

| Of 100 planted faults | Sonnet with | without | Opus with | without |
|---|---|---|---|---|
| **found at 120 s** | **48.5** | **24.5** | **55.5** | **50.5** |
| lead (95%) | 24.0 (17.0 to 31.0), clear | | 5.0 (−7.0 to 17.0), **not clear** | |
| found at 30 s | 45.0 | 14.5 | 39.0 | 30.5 |
| lead at 30 s | 30.5 (23.0 to 40.0), clear | | 8.5 (−2.5 to 19.5), **not clear** | |
| of the faults either run found, both found | 80% | 57% | 78% | 76% |
| lead in points | 24 (7 to 43), clear | | 3 (−9 to 14), **not clear** | |
| all findings named by both runs | 40% | 24% | 57% | 35% |
| lead in points | 15 (5 to 26), clear | | 22 (14 to 30), clear | |
| spread of the overall grade (sd) | 0.00 | 0.28 | 0.14 | 0.14 |
| other findings that are real breaches (100 a side) | 40% | 42% | 42% | 51% |

- **Opus: no**, for the third time.
- **Sonnet: yes**, for the third time.
- **Guard:** held by the rule for both (2 and 9 points lower), but for Opus only just, and the interval (−18 to −1) lies below zero: its other findings were probably somewhat worse with lexis.
- **The brief** shows 46 of these 100 faults, `--all` 20 more, 34 are not seen. Opus found 87 of 92 chances of the first kind with lexis and 66 without; of the rest 24 of 108 with and 35 of 108 without. Telling it to search further did not cure that.
- **The judges** agree with 9 of my 12 verdicts stored beforehand on what is a real breach, and with 11 on what is true. They were again the stricter ones.

### The three timed tests together

Worked out afterwards, not planned (`tools/pool.py`): 30 repositories, 299 faults, lead per 100 faults.

| | at 30 s | at 120 s |
|---|---|---|
| Sonnet | 28.8 (23.2 to 34.6) | 20.2 (14.1 to 26.1) |
| Opus | 11.0 (4.5 to 17.5) | 3.2 (−4.0 to 10.5) |

So lexis makes Opus faster in the first half minute, not better after two. The builds and the limit of findings differ between the tests, so read this as a summary, not as a fourth result.

## Practice for a fourteenth: more on show, no more found. No duel was run

Lexis was changed to show more (a second page, copied types by what they hold, cache and database handles): 210 of the 300 planted faults of the three timed tests on two pages, instead of 166 on one. It was tuned on those repositories. Before spending Opus runs, 20 Sonnet runs on the ten copies of the twelfth (build `90834ae`, `fourteenth-practice/`), against the 20 with the earlier build there:

| Of 100 planted faults | new | earlier |
|---|---|---|
| at 30 s | 39.0 | 45.0 |
| at 120 s | 46.5 | 48.5 |
| difference at 120 s (95%) | −2.0 (−7.0 to 2.0) | |

The rule was: Opus only after a clear improvement. There is none, so it was not run.

**Why.** Page 2 did not help: of 28 chances to find a fault that only it shows, 10 were taken, against 9 of 28 by runs that never had it. 4 of the 20 runs did not open it, all four in the two largest repositories. Most runs had 50 to 60 findings from page 1 by then, the limit, and nearly all stopped within a minute. The repositories hold far more real breaches than fit in 60, so another planted one on show competes with those for a place. In the first 30 seconds the Mac was also slower than in the earlier round, by about half.

What limits the score is no longer only what lexis detects, but which findings a reader picks. This kind of test cannot tell a planted breach from a real one of the repository that was picked instead.

## Practice for a fifteenth: reviews of one change

Another task, because the audit of a whole repository is saturated by real breaches. Ten changes: some recent commits of each repository of the twelfth (56 to 1,324 added lines) with one planted mistake of each kind among them, 50 in all. Agents get the diff and the code before and after, 90 seconds, at most 12 findings. With lexis they run `lexis review before after` first. Sonnet 5.6 low, two runs a side, 40 runs, build `d72db4b`, `fifteenth-review/`.

| Of 50 planted mistakes | with | without | lead (95%) |
|---|---|---|---|
| at 30 s | 34.0 | 37.5 | −3.5 (−20.0 to 10.0) |
| at 90 s | 46.5 | 41.5 | 5.0 (−1.0 to 11.5), **not clear** |
| found by either run and by both | 94% | 89% | |
| the grade of the change, difference between two runs | 0.50 | 0.50 | |

- **Lexis alone** names 44 of the 50 in 5 to 10 lines a change, in 1 to 11 seconds, the same every time and without a model.
- **The task is too easy to tell the sides apart.** Without lexis Sonnet has 83% and writes its last finding down after 21 seconds on average; next to nothing it names is not a planted mistake. Opus was not run: it would have less room still.
- **Where lexis helps most** is the single file that reaches back (85% against 55%), looked at afterwards: the diff does not show which way two directories usually depend on each other.
- These are the repositories the command was developed on, and the planted mistakes stand out in a diff more than real ones may.

Making the changes larger until one side wins would be looking for a test, not testing. What this supports is `lexis review` as a check that runs by itself on every change; it does not show that it makes a strong model better.

## Sixteenth: one minute in all. Written down before it was run

- **Question** (asked by the owner): with at most one minute a run, how does each side do?
- **Task and copies:** the audit of the twelfth, on its ten copies, at most 60 findings. Agents are told that they have 60 seconds.
- **Build:** `7eb6029`, as in the twelfth: frozen before these copies were downloaded. Later builds were tuned on them.
- **Runs:** Sonnet 5.6 low, two a side, 40 in all.
- **Counts:** what is on the pad 60 seconds after the agent was started, its first thinking and the run of lexis included. The pad itself shuts 60 seconds after the first command; both numbers are given.
- **Also:** faults found by both runs of a side, and the spread of the grade.

### Results

40 runs, none slept through, none without lexis used it. The first command came 2.5 s after the start on average, 3.4 at most.

| Of 100 planted faults, seconds since the agent was started | with | without | lead (95%) |
|---|---|---|---|
| 15 s | 20.0 | 3.5 | 16.5 (3.5 to 31.5) |
| 30 s | 39.0 | 12.0 | 27.0 (16.0 to 40.0) |
| 45 s | 43.5 | 19.5 | 24.0 (13.5 to 36.0) |
| **60 s** | **43.5** | **20.0** | **23.5 (13.5 to 35.0), clear** |

- Counted from the first command it is the same at 60 s (43.5 and 20.0).
- Steadiness: of the planted faults either run found, both found 71% with and 48% without; all findings named by both 41% and 24%, a lead of 17 points (8 to 26).
- The overall grade is the same twice in 8 of 10 repositories with, 9 of 10 without.
- With two minutes Sonnet had 48.5 and 24.5 on the same copies: half the time costs each side about 5.
- Other findings were not judged for this round.

## Seventeenth: one minute in all, Opus. Written down before it was run

- As the sixteenth in everything but the model: Opus 5.6 low, build `7eb6029`, the ten copies of the twelfth, two runs a side, 40 in all, 60 seconds.
- **Primary:** planted faults on the pad 60 seconds after the agent was started; clear if the 95% interval by repository lies above zero. **Also:** the same at 30 seconds, all findings named by both runs, the grade.
- **This is the fourth timed test on Opus**, and the second on these copies. The three with two minutes showed no clear lead at the end of their time. Whatever this shows holds for one minute and does not replace them.
- No runs are added after seeing the numbers.

### Results

40 runs, none slept through, none without lexis used it.

| Of 100 planted faults, seconds since the agent was started | with | without | lead (95%) |
|---|---|---|---|
| 15 s | 6.5 | 0.0 | 6.5 (0.0 to 13.0) |
| 30 s | 37.5 | 12.0 | 25.5 (10.5 to 40.5), clear |
| 45 s | 43.5 | 26.5 | 17.0 (3.5 to 30.5) |
| **60 s** | **46.0** | **40.0** | **6.0 (−5.0 to 16.5), not clear** |

- **Primary: missed**, for the fourth time. By the end of the minute Opus without lexis has caught up.
- **30 s: clear**, but partly by how it is counted. Without lexis Opus thinks for 12.2 s on average (up to 21.3) before its first command, which writes a long search; with lexis 2.7 s. Counted from the first command, as in the tests with two minutes, the lead at 30 s is 11.5 (−2.0 to 25.5), not clear. In a minute in all the thinking counts, so the first number answers the question asked.
- **Steadiness:** all findings named by both runs 61% with and 34% without, a lead of 28 points (20 to 36), clear. Of the planted faults either run found, both found 84% and 54%; no interval was worked out for that.
- **The overall grade** is the same twice in 9 of 10 repositories with, 7 of 10 without: too few to tell.
- Other findings were not judged for this round.

## Eighteenth: taking findings over by number. Practice, written down before it was run

- **Why:** in the seventeenth, 768 of 893 findings of Opus with lexis were items of its page, written out again path by path, half of them after the 27th second. Of the planted faults the page does not show, Opus found 11% with lexis and 24% without.
- **Change:** `lexis audit --brief --numbers FILE` writes down what each number stands for, and the pad has `take 1-9,12`. The agent is told to judge first, and to use the time that is left for what the page does not show. The limit of 60 stays.
- **Practice only:** the ten copies of the twelfth, known by now and used for tuning. Sonnet 5.6 low, 60 seconds in all, two runs, with lexis only: 20 runs. Held against the sixteenth (43.5 with lexis).
- **The build is newer too** (49 planted faults on its page instead of 46), so up to 3 of a gain may be the build's.
- **Goes on to Opus only if** the 95% interval of the difference to the sixteenth, by repository, lies above zero at 60 seconds. Otherwise it ends here.
- **Also counted:** how much of the page is taken over unjudged, by the share of its items taken, and planted faults found that the page does not show. A gain that comes from taking everything is lexis alone, not an agent helped by it, and will be called that.

### Results: no gain at the end, Opus not run

| Of 100 planted faults, seconds since the start | by number | before (sixteenth) | difference (95%) |
|---|---|---|---|
| 15 s | 33.5 | 20.0 | 13.5 (5.5 to 22.5) |
| 30 s | 43.0 | 39.0 | 4.0 (−4.5 to 12.0) |
| **60 s** | **44.0** | **43.5** | **0.5 (−7.0 to 7.0): missed** |

- **The time saved was not used.** The last finding came after 26 s on average, though the task said to use the rest of the minute.
- Of the planted faults the page does not show, 11 of 110 were found (two runs together).
- Not a rubber stamp: 54% of the page's items were taken, 21% to 70% by run. The first 60 items taken unread would give 36.
- `--numbers` stays in lexis: it gets the same findings down sooner. It does not make an agent find more.
