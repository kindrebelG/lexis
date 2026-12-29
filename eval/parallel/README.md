# Can work be split here?

A score earns its place only if it says something about later work that the
size of the code does not. `research.txt` holds what we found in tools and
papers, each finding with the verdict of a second reader.

## Rules, written before any outcome was looked at

Twelve TypeScript and Rust repositories, checked out as they were on the main
line before 2025-12-27. Scores come from that code alone; outcomes from the
commits after it (no merges, 2 to 30 code files for pairs, at most 30 for
modules). A module is a directory. Tests, generated code and files that did not
exist at the snapshot count on neither side.

- Tuning: nest, trpc, query, helix, ripgrep, vector.
- Held out, scored once: excalidraw, vite, redux-toolkit, trigger.dev,
  rust-analyzer, bat.

**A. Does a change stay inside the module?** Outcome: of the commits that touch
a module, the share that touch no other. Modules with at least 5 such commits.
Candidates: internal code (lines in files with no link across the boundary),
hidden code (lines in files nobody outside uses), interface share (definitions
used from outside / all), depth (lines per definition used from outside), reach
(files that depend on it, directly or not), neighbours (modules linked), and
context (lines of outside definitions it uses / its own lines).
Measure: Spearman within a repository, with lines, files and commits held fixed.
Pass, held out: mean at least 0.20 in the expected direction, and that
direction in at least 5 of 6.

**B. Will work on two modules touch each other?** Outcome: a pair of modules
changed in the same commit at least twice. Modules with at least 5 commits.
Baseline: lines, commits and closeness of paths. Candidate: baseline plus links
between the two (direct, and definitions both use). Weights are fitted on the
tuning repositories only. Measure: AUC within a repository.
Pass, held out: at least 0.03 above the baseline on average, and above it in at
least 5 of 6.
Co-change in the year before is reported beside it, as what history alone knows.

## Result

Held out, scored once (`final.txt`). bat has 3 modules with enough commits, so
it could be scored on neither question; "5 of 6" means all five others.

**A passes for two of seven.** Neighbours: -0.23, right way in 5 of 5 (tuning
-0.26, 5 of 5). Context: -0.24, 5 of 5 (tuning -0.14, 4 of 5). Interface share
(-0.30), depth (0.24) and hidden code (0.23) point the wrong way or nowhere in
trigger.dev or rust-analyzer; internal code, the best in the literature, gave
0.16. In trigger.dev, the largest TypeScript repository, no measure says much
(neighbours -0.06). Seven candidates were tried, so one of two could be luck;
neighbours, right in all ten repositories, is the one to lean on.

**B misses.** Mean AUC of the five: baseline 0.849, with links 0.866 (+0.017,
wanted 0.03), better in 3 of 5. History instead of links: 0.872. Both: 0.880.
Size, activity and closeness of paths already say most of what links say about
which modules change together.

Changing together is not the same as breaking each other. Nothing here shows
that agents do better with any of this.

`lexis parts` is what came of it. New uses between directories, a year apart:
helix 2, vite 7, excalidraw 95, rust-analyzer 236, trpc 259, trigger.dev 2825
(uses by and of new directories included).
