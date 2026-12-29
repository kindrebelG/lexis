# After the study: the same cases with a later version

**Not a study result.** The vocabulary was changed for `lexis audit` after the study was
closed. These are the three splits run again on that version, to see what the change did
to `scan` and `check`. All three splits had been seen, the published numbers were known,
and nothing was tuned before or after. No subject of the blind pilot was asked again.

| | |
|---|---|
| published tables | `dev-after-fix`, `held-after-fix`, `recheck-final`; made by d822887, the same up to cd36434 |
| later run | label `post-ecad07a`; made by ecad07a, the integration baseline |
| tables | `results/{dev,held,recheck}-post-ecad07a*` |
| again | `git worktree add --detach DIR ecad07a`, there `study run dev post-ecad07a`, `held`, `recheck`; then `study delta post-ecad07a DIR/eval/study/results` with a version that has `delta` |

What it shows:

- `scan` and the plain grouping move little. `check` moves more: at its thresholds one word more or
  less decides. In the generated cases looked at, that word is `buffer`, which went from glue
  to a technical category and now takes part in grouping.
- **Worse**: a context with most of the files is now missed in three more cases (`skewed` twice,
  `one-giant`), and near-copied files pass for contexts in two more (`boilerplate`): 4 of 12
  wrong proposals on recheck, where the goal was none. Both weaknesses were known.
- **Better**: two planted problems more are found.
- Goals on these runs: G2 is missed on recheck, G4 on held (0.856 against 0.909 − 0.02).

Written by `study delta`; do not edit. `a → b`: published → later run. One value: no change.

| split | arm | ARI where contexts exist | cases with contexts and no proposal | proposes although it should abstain | proposes on scrambled text | same after 10% dropped | rows that differ |
|---|---|---|---|---|---|---|---|
| dev | `scan` | 0.999 | 0/54 | 10/12 | 72/72 | 0.97 | 8/72 |
| dev | strict | 0.994 | 0/54 | 11/12 | 72/72 | 0.95 | 21/72 |
| dev | `check` | 0.987 | 0/54 | 0/12 | 4/72 | 0.94 → **0.95** | 10/72 |
| held | `scan` | 0.951 | 0/48 | 5/6 | 66/66 | 0.96 | 11/66 |
| held | strict | 0.909 | 0/48 | 6/6 | 66/66 | 0.90 → **0.89** | 26/66 |
| held | `check` | 0.891 → **0.856** | 4/48 → **6/48** | 0/6 | 5/66 | 0.91 → **0.90** | 12/66 |
| recheck | `scan` | 0.884 → **0.864** | 0/36 | 9/12 | 47/48 | 0.93 | 10/48 |
| recheck | strict | 0.848 | 0/36 | 12/12 | 48/48 | 0.89 → **0.88** | 15/48 |
| recheck | `check` | 0.869 → **0.841** | 3/36 → **4/36** | 2/12 → **4/12** | 4/48 | 0.94 → **0.87** | 11/48 |

| split | planted found | gone after repair | false alarms | notes | same after a cosmetic edit | cases that differ |
|---|---|---|---|---|---|---|
| dev | 43/43 | 43/43 | 4 | 347 | 72/72 | 0/72 |
| held | 123/127 → **124/127** | 123/123 → **124/124** | 6 | 311 → **308** | 66/66 | 4/66 |
| recheck | 52/54 → **53/54** | 52/52 → **53/53** | 6 → **7** | 131 | 48/48 | 6/48 |

`check`, every case whose groups or agreement differ:

| case | right answer | true contexts | groups | ARI |
|---|---|---|---|---|
| same-nouns-s-1 | either | 2 | 2 → **1** | 1.00 → **0.00** |
| same-nouns-l-0 | either | 2 | 2 | 0.97 → **1.00** |
| skewed-l-0 | propose | 8 | 9 → **1** | 0.67 → **0.00** |
| skewed-l-1 | propose | 8 | 8 → **1** | 1.00 → **0.00** |
| one-giant-m-1 | propose | 5 | 5 → **1** | 1.00 → **0.00** |
| boilerplate-m-1 | abstain | 1 | 1 → **2** | – |
| boilerplate-l-0 | abstain | 1 | 1 → **5** | – |
