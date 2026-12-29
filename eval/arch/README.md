# Three re-architectures of lexis, graded

Three Sonnet agents each got a worktree of `ada32ac`, one idea, and a frozen build of lexis to score `src/`. Output on six repositories and lexis itself had to stay identical,
and all tests had to pass. Both were checked again by the grader, as was that dictionaries, thresholds and reports were left alone. All three held.

| | before | features | interfaces | levels | merged |
|---|---|---|---|---|---|
| Modularity (typical from 34%) | 26% | 29% | 24% | 28% | 28% |
| Consistent abstraction, files that mix | 8, worse than most | 6, typical | 7, typical | 3, typical | 3, typical |
| Cohesion, separation of concerns, coupling | better than most | the same | the same | the same | the same |
| Reaches into `links.uses` from outside `links/` | 26 | 26 | 17 | 26 | 17 |
| **Grade of the design** | | **B** | **B+** | **A−** | |

The grades are one reader's (Claude Opus 5.6, who also wrote most of the code), given with the scores known.

- **Levels, A−.** The only one that took the hard parts to pieces: the leak rule lost its closures about the neighbours to `Company`, the long `Links::between` lost `ways` and `fields`,
  and rules written twice (`Rarity`, `families`) are written once. Against it: `leak()` is still long, `impl Scene` lies in three files, and there are 60 more public functions.
- **Interfaces, B+.** Small and careful; `Links` answers questions (`taken`, `only_types`, `may_take`) where claims used to walk its map. The large functions are as they were, and some methods have one caller.
- **Features, B.** What an audit is, how it judges and its use case lie together, and the architecture test got stricter in places. But the largest functions moved house whole,
  use cases are now told apart by a file name, and it changed every path for that.

Merged: levels, with the questions to `Links` from interfaces and the test that every directory has a rule from features.

## What it says about lexis

- **Consistent abstraction agreed with the grades:** fewest files for the design judged best. Part of the gain is smaller files falling under the threshold, as two of the agents said themselves.
- **Modularity did not.** It scored interfaces lowest and features highest. It counts how many uses cross a border, not how much one side must know of the other,
  so hiding a table behind a question earns nothing. Three designs a few points apart prove little, but this is a real gap in the measure.
- Modularity is still worse than most. The crossings left are the command line choosing adapters and the audit using links, both intended; none of the three designs found an honest way to remove them. The fourth, below, did for some.

## A fourth, by the grader: homes, B+/A−

None of the three got modularity to typical, so the crossings were counted pair by pair. Four causes stood out, each a fault whatever the score says:

- `links` had one user in the core, `audit`, and `space` hardly any but `contexts`. They live there now.
- `sampling.rs` held a random stream for the diagnosis and a fingerprint for texts, which have nothing to do with each other.
- The command line called itself the composition root, but eight of its files chose adapters themselves. `cli/wiring.rs` does it now. Which report a command prints is still its own choice.
- `application/analyze.rs` was a use case and also the library the other use cases read with. The second half is `application/intake.rs`.

| | before all | after the merge | now |
|---|---|---|---|
| Modularity | 26%, worse than most | 28%, worse than most | **38%, typical** |
| Consistent abstraction, files that mix | 8, worse than most | 3, typical | 3, typical |
| Cohesion, separation of concerns, coupling | better than most | the same | the same |

Output is identical on the seven code bases, and the commands those do not cover were compared one by one with the build from before.

Against it: `cli/quality.rs` still sets up a mixed source by itself, `audit` is now the largest part by far, and `diagnosis` reaches into `contexts/space`. Most of the gain is moving a part
to its only user, which the score rewards directly; the wiring and the intake are the changes that make the next change easier. The grade is the author's own, so weigh it accordingly.

### After it: four files parted along their lines, B+

Consistent abstraction still named six files. Four had two things in them that change for different reasons: `concerns.rs` two claims (`leak.rs` is the second), `qualities.rs` the judging and
the arithmetic of modularity, the terminal two screens (`dashboard.rs` is `--details`), and `cli/quality.rs` the flags (now with the arguments) and a mixed source (now in `wiring`).
Two more, of the frozen study, were left alone, and `leak.rs` and `dashboard.rs` are each still named in one of the two scans: no line was found in them.

| the same scorer | whole repository, at the start | now | `src/`, at the start | now |
|---|---|---|---|---|
| Modularity | typical (46%) | better than most (53%) | worse than most (26%) | typical (40%) |
| Cohesion | typical (1) | better than most (0) | better than most (0) | the same |
| Separation of concerns | better than most (0) | the same | better than most (0) | the same |
| Consistent abstraction | typical (8) | better than most (3) | worse than most (8) | better than most (1) |
| Coupling | better than most (0) | the same | better than most (0) | the same |

In brackets the findings. None can be fewer than 0, so separation of concerns and coupling had nowhere to go.
Smaller files fall under the threshold more easily, so part of the last step is size. And the author of a scorer who works until it is content has fitted his code to it:
that lexis likes lexis is no evidence that lexis is right.
