# Benchmark

## Rules, written before anything was planted or run

- **Question:** does lexis do something, and does it do more than it used to?
- **Repositories:** ten, drawn with a fixed seed from the 60 fetched on 27 December (`repos.json`; popular applications in no earlier
  list): three TypeScript, three Python, two Go, two Rust, each with 200 source files or more. No rule for finding faults was made or
  tuned on them. (The connection note, since removed, was judged on the 60.)
- **Faults:** Sonnet agents write ten into a copy of each, two of each kind, the way a developer in a hurry would, with the
  text of the twelfth duel (`../duel/tools/plant.js`). They know nothing of lexis. A fault that does not meet its own description is
  struck out before any run, by a check of the changed files and by reading.
- **Build:** 0.3.1 as released. Nothing in lexis changes until everything below is counted.
- **Part 1, lexis alone, over time:** builds from the first night to 0.3.1 on the same copies, each with the output it had for
  the purpose. Counted: planted faults whose place is on the first page, with the length of that page. No model is involved.
- **Part 2, an agent with and without:** Sonnet 5.6 at low effort, 60 seconds in all, two runs a side, 40 runs, the task of the
  sixteenth duel. **Primary:** planted faults written down 60 seconds after the start. Lexis helps if the 95% interval of the lead, by repository, lies
  above zero. Also: at 30 seconds; the share of findings both runs name; output tokens.
- No run is added or repeated after the numbers are seen, except one that failed for a reason outside the test, and that is said.
- Known tilt: the kinds of fault are the ones lexis looks for, and its author runs and scores the test.

## Results

### Part 2: Sonnet with and without lexis, 60 seconds

40 runs, none failed, none without lexis used it. All 100 faults were kept: 99 passed the check of the files, the hundredth and seven whose
direction the script could not settle were read.

| 20 runs each | with | without | |
|---|---|---|---|
| **planted faults at 60 s, of 100** | **62.5** | **24.0** | **lead 38.5 (95% 30.0 to 46.0): clear** |
| at 15 s | 48.5 | 7.0 | 41.5 (33.5 to 50.5) |
| at 30 s | 61.0 | 17.5 | 43.5 (33.5 to 52.5) |
| found by both runs, of those either found | 58 of 67 | 14 of 34 | |
| all findings named by both runs | 57% | 25% | 33 points (17 to 49) |
| output tokens a run | 3,382 | 4,249 | 20% fewer (6% to 32%) |
| output tokens for each planted fault found | 541 | 1,770 | |
| tool calls a run | 7.5 | 9.7 | |
| findings a run | 32.8 | 22.0 | |
| the same overall grade twice, of 10 | 7 | 6 | |

| of 20 each | with | without |
|---|---|---|
| reversed | 11.5 | 7 |
| tangle | 13.5 | 5.5 |
| leak | 9 | 2 |
| copied-type | 10.5 | 1 |
| copied-directory | 18 | 8.5 |

### Part 1: lexis alone, over time

Found = a line of the page names the place of the fault, and the untouched repository does not get that line (`over_time.py`).

| build | found of 100 | reversed | tangle | leak | copied-type | copied-directory |
|---|---|---|---|---|---|---|
| 22 Dec 00:38, first night (4aec750) | **1** | 0 | 0 | 0 | 0 | 1 |
| 22 Dec 16:30, first audit (e16c85e) | **18** | 9 | 2 | 0 | 2 | 5 |
| 24 Dec, first brief (lexis3) | **52** | 15 | 9 | 7 | 3 | 18 |
| 25 Dec (7eb6029) | **79** | 17 | 17 | 16 | 11 | 18 |
| 0.3.1, page 1 | **82** | 18 | 17 | 15 | 14 | 18 |
| 0.3.1, everything | **85** | 18 | 18 | 17 | 14 | 18 |

After the benchmark the audit was given the links of the syntax trees as well (developed on older repositories, not on these ten):

| build | found of 100 | reversed | tangle | leak | copied-type | copied-directory |
|---|---|---|---|---|---|---|
| exact links | **82** | 18 | 17 | 15 | 14 | 18 |
| exact links, everything | **86** | 19 | 18 | 17 | 14 | 18 |
| the trees decide | **83** | 19 | 17 | 15 | 14 | 18 |
| the trees decide, everything | **86** | 19 | 18 | 17 | 14 | 18 |

*The trees decide* (28 December): between two files the syntax trees have read, a link guessed from names no longer counts unless
an import confirms it. This was developed on these ten repositories, so 83 compares builds and says nothing about new code. Leaving the
guesses out first cost four faults, all in one repository, and led to four kinds of imports the trees did not follow: `tsconfig.oss.json`
and its like, `imports` in `package.json`, packages under another name (`"sentry": "workspace:..."`), and Rust programs that start where
`[[bin]] path` says. Resolved uses: pangolin 25,478 to 65,644, sentry 383,316 to 509,054, ripgrep 16,097 to 19,648. On 22 other
repositories 93 claims went and 45 came, of about 3,700. Of 24 that went, read in the source, most rested on another thing of the same name (`LRUCache`
from a library, `Config` of another package); a few rested on real imports and were not followed up.

Then the audit took in what the trees find repeated (`model`'s list), only where the page has room left: still 83 and 86.

**Corrected on 27 December.** This table first read 3, 16, 46, 60, 62. That count (`alone.py`) dropped every fault whose place the page of
the untouched repository names anywhere, for whatever reason; a tangle of two directories that are both mentioned somewhere could then
never count. It made reversed (11) and tangle (6) look like the weakest kinds, which they are not: leak and copied-type are.
The rules' own count, any mention at all, gives 5, 33, 58, 78, 82, 84. Part 2 is not affected.

### Are the other findings any good? (added after the runs)

Up to five a side and repository that are no planted fault, drawn by a fixed seed, mixed, judged by Sonnet without the side (`others.json`).

| | with | without | difference (95%) |
|---|---|---|---|
| true | 44 of 48 | 44 of 47 | −9 to 4 points |
| and a real fault of the design | 23 of 48 | 18 of 47 | −4 to 20 points |

No difference that can be told from chance: a run with lexis names half as many findings again, and they are as good. About half of what either side
names beside the planted faults is on purpose or harmless.

### What this does not show

The faults are of the kinds lexis looks for, planted by one model and found by the same; its author made and scored the test. One
model, one minute, whole repositories. With Opus an earlier test of a minute was clear at 30 seconds and not at the end. That faults are found says
nothing yet about code getting better: the tests of that (`../clarity`) showed no clear gain.
Part 1 also shows where the work of 26 and 27 December did not go: 79 to 82.
