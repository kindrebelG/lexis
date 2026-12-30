---
name: lexis
description: Read the structure of a repository with the lexis program. Use when asked to judge or improve the architecture, coupling, cohesion or layering of a codebase, to find what a concept or a symbol touches, to review a branch for boundary problems, or before merging branches or worktrees that were changed at the same time.
---

lexis reads TypeScript, JavaScript, Rust, Python and Go, takes about a second, and changes nothing. If the command is missing, say so and go on without it.

| Question | Command |
|---|---|
| How is this repository built, what is it about | `lexis model .` |
| What is wrong with its design, with the lines | `lexis audit . --brief`, then `--page 2` |
| Everything about one name | `lexis about . NAME` |
| Did I break an import, or bend a boundary (run it after every move or rename) | `lexis review`, or `lexis review main..HEAD` |
| Did the architecture get worse: new loops, relative imports that now lead nowhere, a core that touches files or a database | `lexis fitness main` |
| Does what others changed break what I wrote, though git merges it | `lexis conflicts --branches` before merging; without arguments, against all worktrees |
| What much of the code leads to and no test runs | the end of `lexis model .`, once tests have written `lcov.info` or `coverage/lcov.info` (else `--runs FILE`) |
| A page for a person | `lexis model . --html FILE --open` |
| The same, following every save; it runs until stopped, so start it only when asked | `lexis live . --open` |

How to use what it says:

- They are facts about names and links, not verdicts. Open the lines it names before acting; some are so on purpose.
- **Its list is not the whole of it.** It does not see behaviour, values put together at run time, or a stored column nobody created. Do the check you would have done without it: read what changed, look at queries, migrations and settings, build and test.
- "Nothing found" means only that these checks found nothing.
