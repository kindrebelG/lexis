# Loose ends: imports a change left leading nowhere

`lexis review` names every import that led somewhere before a change and leads nowhere after it, tests included. Made after the
[repair test](../repair/README.md), where agents left such imports behind in three of ten repositories.

Measured on the last 400 commits of twelve public repositories (excalidraw, nest, query, trpc, vite, helix, ripgrep, trigger.dev, redash,
pretalx, traefik, immich):

| | |
|---|---|
| real commits, half of which take away a file of code (`run.py`) | first draw: 1 alarm in 166, and it is right; second draw, after the last change: 0 in 166 |
| real moves with the change of one importing file undone (`forgotten.py`) | first draw 42 of 47 told; second 43 of 47 |
| the 20 repaired copies | all 8 dead imports `dead.py` finds, in the same 3 repositories, and nothing else |

The rules were changed twice on the repaired copies (names handed on from a module nobody can see; files on disk that git ignores) and
once after the first draw (Rust's `mod name;`), so the second draw is the fairer one; the two may share commits. What is missed lies in directories that are not
read (`build`, `.mocks`) or behind an alias of a framework (`$lib`).

An earlier run said 0 of 143 on clones without file contents. It showed nothing and was thrown away.

Not seen: a name imported twice, a member that is gone, a test that patches a name by its text, a Go name missing from a package that is there. A compiler sees more; this needs none, and nothing installed.
