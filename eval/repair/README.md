# Repair: does the code end up better?

`eval/benchmark` shows that faults are found. This asks whether they get repaired, without harm. Written before any run.

- **Code**: the ten copies of the benchmark, each with ten planted faults (`../benchmark/key.json`). Nothing in lexis was tuned on them.
- **Agents**: Sonnet 5.6, low effort, one run a side and repository, 20 runs. The same task: find the worst breaches of the architecture, repair up
  to ten, keep the behaviour, leave no reference dangling. One side is given `lexis audit --brief` (the build `lexis-exact`: 0.3.1 and the
  links of the syntax trees). No time limit; nothing of the repositories is run or installed.
- **Judging**: one Sonnet judge a repository gets both changes as X and Y, in an order drawn by a fixed seed, and the list of planted faults, not which side is which.
  For each fault and side: *repaired* (the breach is gone, and not just moved elsewhere), and for each side the *breakages* (a name or file no longer there but still used,
  behaviour lost) with file and line. I check every breakage and ten of the repairs by hand.
- **Primary**: planted faults repaired, of 100. Clear if the 95% interval by repository of the lead is above zero **and** the side with lexis has no more
  breakages than the other. Also: other repairs that a careful maintainer would want, output tokens, minutes.
- No runs are added after seeing numbers. A run that fails counts as it stands.

What it cannot show: the faults are of the kinds lexis looks for; judges read and do not run the code.

## Result, 27 December: missed

| 10 runs a side | with lexis | without |
|---|---|---|
| **planted faults repaired, of 100** (judges) | **47** | 36 |
| the same by script (`gone.py`) | 49 | 36 |
| **repositories left with code that no longer compiles or tests that fail** | **5** | **0** |
| other repairs, worth it | 52 of 55 | 57 of 62 |
| output tokens a run | 14,742 | 15,262 |
| seconds a run | 106 | 112 |

Lead in repairs 11 (95% 7 to 15): clear. But the second half of the mark, no more breakages than the other side, is missed, so the test is.
By kind, with and without: reversed 14 and 12, tangle 9 and 10, leak 3 and 3, copied-type 2 and 0, copied-directory 19 and 11. Eight of the eleven are copied
directories, which are repaired by deleting them.

The judges named 16 and 10 breakages. Most are formatting, papers or what outside users of the package would notice. What breaks the code itself, all read by hand,
is all on the side with lexis: a name no longer exported (OpenWA), the same import twice (Piik), five files that import a file that was moved (dokploy),
two test files that do (pentagi), a test that patches a name that is gone (QuantDinger). `dead.py`, which looks for imports that lead nowhere on both sides alike,
finds the same three TypeScript cases and none on the other side. All of them are uses left behind by a move, which a tool that knows every use could have named.

## Practice round with `lexis review` (rules written before it)

The same ten copies, afresh, the side with lexis only: build 0.4.0, and the task now ends with `lexis review` and a search for what still uses the old name.
Ten Sonnet runs, counted by script (`gone.py`, `dead.py`) and by reading the five kinds of break of the first test. It is no proof: the
copies are used and there is no other side. It decides whether the full test on ten new repositories is worth its price: only if at most one of
the ten is left broken and at least 40 of the 100 faults are gone (49 by the same script before).

### Result, 27 December: passed

| the side with lexis, ten runs, by script | first round | with `lexis review` | mark |
|---|---|---|---|
| repositories left with a break of the kinds seen before | 5 | **0** | at most 1 |
| planted faults gone, of 100 | 49 | **48** | at least 40 |
| output tokens a run | 14,742 | 15,640 | |

Every agent ran `review`, 1 to 5 times. `dead.py` and `other_breaks.py` find all five breaks of the first round. In the practice round they named two repositories,
and both were mistakes of the scripts (`export * as`; a name that two modules share), read by hand. The first is mended; `other_breaks.py` still names one line of QuantDinger, which patches the right module.
No judge read these changes: a break of another kind, or in Rust and Go where little is checked, would not show here. The task also asked for a
search for old names, so it cannot be told how much is owed to `review` and how much to that sentence. The full test has to give that sentence to both sides.
