# Does the list of what no test runs help an agent?

## Rules, written before any run

- **Task:** in a copy of lexis at `01c6d56`, name the eight functions outside tests that no test runs and that most other code
  depends on, directly or through others. Read only; nothing is built or run.
- **Both sides have the same report** of the tests, `coverage/lcov.info`. One side is also told of `lexis model .`, which ends with such a list.
- **Runs:** Sonnet, five a side.
- **Right** is a named function that is really there and that the report says never ran. That is checked against the report, not against lexis.
- **It helps if** with lexis at least as many of the 40 are right, and the median of the tokens an agent used is at least a quarter lower.
- Whether much depends on a function is only described: lexis's own count would be the judge of itself.

One repository, and it is lexis: this can show that the list is of use, not how much elsewhere.

## Result: missed

| five runs each, medians | without | with |
|---|---|---|
| right, of 40 | 40 | 40 |
| **all tokens used** | 349,692 | 336,536 (4% less; a quarter was wanted) |
| of these written by the agent | 6,395 | 4,753 (26% less) |
| seconds | 48 | 40 |
| tool calls | 9 | 7 |

The rule said "tokens used" without saying which. All of them is the plain meaning, so it is missed. That the written ones alone
pass is no win: it was looked at afterwards, and five runs a side overlap widely.

**What it shows:** an agent that has the report finds such functions without lexis, all of them right, by joining it with a search
of the source. Both sides named `mark_partial` and `project` in all five runs. The list saves a little work and finds nothing that is otherwise missed.
`score.py` checks the answers against the report itself.
