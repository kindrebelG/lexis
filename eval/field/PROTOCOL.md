# Field test: public repositories

Written on 2026-12-23, before lexis was run on any repository in `repos.tsv`.

## Question

Does `lexis audit` say true and useful things about separation of concerns, consistent
abstraction, decoupling and cohesion, and does `lexis check` find bounded contexts, in code
its author has never seen?

## Split

`dev` is for finding faults and changing rules. `sealed` is pinned by commit and is not
fetched, read or run until the rules are frozen in a commit named in the working log. It is
then run **once**. A fault found there is reported, not repaired and measured again on it.

## Truth, in three kinds

1. **Contexts.** The modules the maintainers themselves drew, written into `truth/` from
   documents and top-level structure before lexis runs. lexis must not see directories: files
   are renamed and shuffled into one flat layout. Scored with ARI and with pairwise precision and recall.
   Shared and wiring code is left out of the truth, and listed.
2. **Planted faults.** Edits to real code, made by a script with a fixed seed: a reversed dependency,
   two directories tied both ways, a machine matter written into a business file, two unrelated files made
   one, a type copied and changed. Each is compared with the same repository unedited:
   found = a new claim of the right kind that names the right place.
   Harmless edits (renames, comments, reordered files) must change no claim.
3. **Reading.** For each repository an analysis is written *before* lexis runs: the main
   boundaries and what is wrong with them, with lines. Then every claim (or 12 drawn by seed) is
   read in the source and labelled: `true-useful`, `true-idle`, `false`. What the analysis
   had and lexis did not is counted as missed.

The reader is the author of the rules. That is a weakness; the labels are kept with their
reasons so that others can disagree.

## Goals for `sealed`

| | goal |
|---|---|
| F1 | claims labelled `false`: at most 5% |
| F2 | claims labelled `true-useful`: at least 60% |
| F3 | planted faults found: at least 80%, no kind under 60% |
| F4 | harmless edits that change a claim: 0 |
| F5 | contexts, where maintainers drew them: mean pairwise precision at least 0.8 when it proposes, and it proposes in at least half |
| F6 | same output twice, byte for byte: all |
| F7 | `sealed` no more than 10 points below `dev` on F1 to F3 |

Rules may not name a repository, a framework or a project's words. A change to a rule needs
a reason that holds without the repository that showed it, and is run against all of `dev`.
