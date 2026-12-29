# Evaluation

- [study](study/README.md): do the contexts and checks of `lexis check` hold up?
  Preregistered, synthetic, with held-out families and what went wrong. Results of
  the commits named there; [later numbers](study/POST-STUDY.md) are kept apart.
- [pilot](pilot/README.md): can a blind reader infer a service from its words?
  Run once: no answer valid by the protocol; a sensitivity score and its limits.
- below: word classification, and context discovery on mixed real repositories.

All numbers are reproducible with the commands shown (repos are local to the
author's machine; the gold files record which repo each word came from).

## Word classification (`lexis grade`)

- `terms.tsv`: 298 words, top words per layer from 7 repos, hand-labelled.
  Used for tuning.
- `heldout.tsv`: 204 words from 4 other repos, labelled before any further
  tuning. The honest number.

`lexis grade eval/heldout.tsv --repos ~/code` (in-context, real pipeline):

| version | accuracy | domain precision | domain recall |
|---|---|---|---|
| dictionary only (start) | 69.6% | 40.0% | 100% |
| + verb lemmas, plurals, vendor/platform lists | 74.3% | 45.0% | 97.3% |
| + library background (≥4000 ppm → common) | 77.5% | 62.7% | 97.4% |
| + not-English → jargon | 80.6% | 72.0% | 97.3% |
| + repo keyness rescue (×32) — **default** | 80.1% | 69.2% | 97.3% |

`time` and `math` words count as glue since they are value vocabulary (a due
date, price × quantity). The 30 gold words in those categories were relabelled
T → G to match (25 tuning, 5 held-out); held-out accuracy did not change.

Tried and left out: nearest-neighbour voting over static word embeddings
(potion-base-8M) scores 58% held-out alone. As a tie-breaker its best threshold
would gain about 5 of 191 words, but that threshold was read off the held-out
set and it flips real business words in media apps (`intensity`, `trail`).

The rescue costs ~1 point held-out but restores tuning-set recall from 82% to
88% (`scenario` in a scenario simulator), so it is on.

Background table: `lexis background` over ~62k library files (Rust crates,
two node_modules trees, Python stdlib + site-packages) → `dict/background.tsv`.

## Context discovery (`lexis grade-contexts`)

`--dirs REPO` alone takes the truth from the directories while path words are
weighted, which is circular (it now warns). `--dirs REPO --truth FILE` grades against
`path<TAB>context` lines kept outside the repository and reports ARI.
The results below used `--mix`: repository names were hidden, inner paths were not.

Planted monorepos: six unrelated repos mixed under neutral prefixes (`r0`…),
repo names ignored; truth = source repo. Purity matters most (a context must
not blend businesses); completeness is naturally low because real repos have
several contexts each.

| setting | mix 1 cov / purity / NMI | mix 2 cov / purity / NMI |
|---|---|---|
| start | 0.67 / 0.78 / 0.45 | 0.84 / 0.88 / 0.34 |
| decl ×3, path words ×2, min 2 terms | 0.82 / 0.78 / 0.47 | 0.93 / 0.90 / 0.40 |
| + technical words at 0.3 — **default** | 0.99 / 0.77 / 0.48 | 1.00 / 0.90 / 0.42 |
| + LSA 100 dims (`--latent 100`) | 0.99 / 0.79 / 0.49 | 1.00 / 0.90 / 0.40 |
| damping library-common words | worse at every strength | — |
| default, after `time`/`math` became glue | 0.99 / 0.79 / 0.50 | 1.00 / 0.90 / 0.43 |
| + word embeddings at 0.2 (`--embed`) | 0.99 / 0.77 / 0.50 | 1.00 / 0.92 / 0.43 |
| + barrel/manifest files left out (`--skip-hubs`) | 0.92 / 0.77 / 0.45 | 0.98 / 0.90 / 0.41 |

Mix 1: burnrate, phood, drake-infra, starboard, sama, vara.
Mix 2: mood-boy, truthbox.tv, cranium, honesty-live, synema-v3, sround.

## Separation, on lexis itself

The ports-and-adapters rewrite was scored with the scorer, dictionaries and
`.lexis.dict` frozen as they were before it (functions / files / whole repo):

| | before | after |
|---|---|---|
| repo | 54 / 39 / 26 | 61 / 52 / 38 |
| core (`src/domain` → `src/core`) | 59 / 54 / 50 | 66 / 62 / 62 |

The scanner does not read CSS, and the rewrite moved styles out of
`report.html`; counting them, the repo scores 60 / 51 / 38. Output was compared
with the old binary on five repos: equal but for the order of categories that
tie at two decimals.

What is left in the core is mostly `file`, `path` and `infrastructure`: system
words elsewhere, the subject matter here. With `file path infrastructure infra
language` declared as domain words, before → after is 70 / 61 / 54 → 76 / 69 / 63,
and the core reaches 89 / 85 / 85.
