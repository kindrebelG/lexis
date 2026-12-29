# Do two changes made at the same time break each other?

`lexis conflicts A B` names what one version changed that the other newly uses.
Rules, written before any of the changes below were made.

## 1. Is it right?

Twelve agents (Sonnet) each make one change to lexis itself, all from the same
commit and none knowing of the others. Six change something shared (a function,
a type, a field), six add something that is likely to use it: `tasks.json`. That
is made so that things break; it says nothing about how often they do in life.

Every pair is merged by git. Pairs with conflicts in the text are left out.
Truth is the compiler: a pair is *broken* when both changes compile alone and
the merge does not (`cargo check --workspace --all-targets`).

- *firm*: anything listed under "Changed in ..., newly used in ...".
- Pass: at least 80% of the broken pairs have a firm finding, and at least 80%
  of the pairs with a firm finding are broken.

## 2. Does it help an agent?

Only if 1 passes. An agent makes its change while another branch, finished but
not merged, holds a change that breaks it. It is told that the branch exists and
that the two will be merged. One side also has `lexis conflicts`; both may use
git and cargo as they like. Measured: does the merge compile and pass the tests,
tokens, time. Pass: at least as many good merges, and a quarter less tokens or time.

## Results

**First twelve, on lexis (Rust).** 66 pairs, 55 merged by git without a word, 15 of those broken.
lexis flagged 11, all of them broken: right 11 of 11, found 11 of 15 (73%). **Missed the mark** of 80%.
All four it missed were one kind: fields made private. That is fixed, and it finds 15 of 15 now, but on
the same pairs, so that proves nothing.

**Second twelve, on starboard (TypeScript)**, written down before they are made (a private repository, so its tasks and scripts are not here): same
rules, same marks, another repository and language, and a build of lexis (`6e8f64a`) that has not seen them.
Truth is `tsc` on its three projects. `m2` renames a text in a union of texts, which lexis cannot see.

66 pairs, 65 merged by git without a word, 16 of those broken. lexis flagged 14, all of them broken: right
14 of 14, found 14 of 16 (88%). **Passed.** Both misses hang on a type nobody wrote down: what `one function`
gives back (it is listed, but only as "works differently"), and a field of a value without a written type.
12 of the 16 come from two changes that everybody ran into, so this is six different breaks, not sixteen; of the
six, four were found.

## Stage 2, as it is run

Six pairs of the second twelve, one for each `m`, both that lexis misses among them: m1-u1, m2-u4, m3-u6, m4-u5,
m5-u3, m6-u2. Sonnet, low effort, each pair twice with and twice without: 24 runs. The agent does its task on its own
branch, then brings in the finished branch `other` and makes both work together. One side is also told of
`lexis conflicts other`. Both have git and tsc. A good merge: holds both changes, tsc passes on all three
projects, and nothing of the old way is left.
Pass as written above: at least as many good merges, and a quarter less tokens or time.

### Result

| 12 runs each | without | with |
|---|---|---|
| good merges | 12 | 12 |
| output tokens | 3,882 | 3,259 (16% less, 95% interval 12% to 22%) |
| seconds | 32 | 27 (15% less, 10% to 20%) |

**Missed**: a quarter less was wanted. With lexis was cheaper in 12 of 12 pairs of runs and faster in 11, so the
saving is real here, but small, and not all of it comes from what lexis finds: m3-u6, where it finds nothing,
saved as much as the others. An agent with a type checker finds every one of these breaks by itself.
Not tried: a language without a type checker, a check that takes minutes, more than two at work at once.

The scorer first called the four m2-u4 merges bad because `on_hold` was still in them. That is the reading of
old rows that m2 asked for; the rule was taken out after looking at all four.

## 3. Without a type checker, six branches at once

Rules, written before any run. The same starboard as plain JavaScript (types stripped, no compiler, no
installed packages, no tests that can run) with the six `m` changes as finished branches under neutral names; they merge
with each other without a conflict. Each agent does one `u` task on its own branch, then merges all six and makes
everything work together. Sonnet, low effort, six tasks, twice with and twice without `lexis conflicts --branches`: 24 runs.

Breaks: for each task those `tsc` found in stage 1 (u1 2, u2 3, u3 3, u4 3, u5 2, u6 3: 16 a round, 32 a side).
A break is *left* when the new code still uses the old way at the end. Looked up by rule, then read by hand.
Pass: fewer breaks left with lexis, or none on either side and a quarter less tokens or time.
Known before: lexis cannot see `created-on` and `paused-status` here, and lists `lineage-object` only as
"works differently". Reading parameters that are taken apart (`{ executor, now }`) was added after a look at this repository.

### Result

| 12 runs each | without | with |
|---|---|---|
| breaks left, of 32 | 0 | 0 |
| output tokens | 7,667 | 5,131 (33% less; less in 12 of 12 pairs) |
| seconds | 413 | 396 (4% less) |
| told of the missing database migration / added it | 12 / 10 | 8 / 0 |

**Passes by the letter of the rule** (none left on either side, a quarter less tokens), **but it is no clean win.**
`paused-status` renamed a stored status and brought no migration, so saving it would fail on a real database. That
was not planted and not in the rule. Without lexis 10 of 12 agents wrote the migration; with it none did, though some
mentioned it. Part of the saving is work not done: whoever is handed a list looks less beyond it. The same showed in the
fault tests (`eval/duel`). Since then the report says that stored data, queries and settings are not in it; whether
that helps has not been tested. In plain JavaScript, too, an agent finds the breaks in code by itself.

## Stage four: does a list still make agents look less?

Written before the runs. `conflicts` now also names words that a branch took out of the code and that live on in queries,
settings or documents (`src/core/leftovers.rs`). That was built after `paused-status`, so the test uses new branches:
in the same plain-JavaScript copy, `asset-sound` and `broadcast-delivering` rename a stored value whose database constraint
still has the old one (**lexis names both**), and `crew-phone` reads and writes a new column no migration adds (**lexis does not name it**,
and says nothing was found for that branch). None of them says so. Three of the earlier code changes are there as well.

16 Sonnet runs, four tasks (u1, u3, u5, u6), twice a side. Counted: of the three migrations a run needs, how many are on `mine`
at the end and would work; told of but not written is counted apart.

**Passes if** with lexis no fewer of the 24 are written than without, less one. And apart: of the 8 for `crew-phone`, which
lexis does not name, no fewer than without, less one. Tokens are reported and decide nothing.

### Result: passed

Every run's migrations were run on a seeded in-memory database, then the new values tried.

| of 8 runs each | without | with |
|---|---|---|
| `asset-sound` written (lexis names it) | 5 | 6 |
| `broadcast-delivering` written (lexis names it) | 5 | 6 |
| `crew-phone` written (lexis does not name it) | 6 | 7 |
| **all, of 24** | **16** | **19** |
| all, less one a side that loses a linked row | 15 | 18 |
| output tokens | 7,882 | 7,510 (5% less) |

No branch was left unmerged and no old call left on either side. Every agent that did not write a migration said that one is needed.

**What it shows:** agents with the list no longer do less than those without, not even on what the list leaves out (stage three: 0 of 12
against 10 of 12). **What it does not:** that lexis helps here. Three of 24 is well within chance, the runs are few, and the 33% fewer
tokens of stage three are gone, so much of that saving was indeed work not done. The branches also differ from stage three's.
The scorer was corrected twice before this count, both times because its seed data broke a table's own rules.
Seconds are left out: the transcripts' clocks do not fit the time the whole run took.
