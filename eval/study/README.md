# The context study: what was measured

What to believe about `lexis check`, and why. Everything here is synthetic:
**it does not show how lexis does on real code.** The rules were written down
first ([PROTOCOL.md](PROTOCOL.md)), including six dated amendments; the log is in
the working log, which is not published.

`scan` is lexis as it shipped then; `check` is the candidate.

**These are results of particular commits, not of the current version.**

| column below | measured on | tables in `results/` | made by |
|---|---|---|---|
| dev | the split used for tuning | `dev-candidate` | 93227db |
| held out | unseen, once | `held-final` | 93227db |
| (not in the table) | dev and held again, after two fixes; held was no longer unseen | `dev-after-fix`, `held-after-fix` | d822887 |
| recheck | a new split, unseen, once | `recheck-final` | d822887 |

The three tables of d822887 come out the same, byte for byte, up to **cd36434**; that was
run again there on 22 December 2026. After it the vocabulary was changed for `lexis audit`
(e16c85e and later), and they no longer do. What the later version gives on the same cases
is in [POST-STUDY.md](POST-STUDY.md): `check` does somewhat worse. Those runs are on cases
everybody has seen, and are no evidence about unseen ones.

## Results

| | goal | dev (tuned on) | held out (once) | recheck (once, after two fixes) |
|---|---|---|---|---|
| cases / documents | | 72 / 6,320 | 66 / 5,868 | 48 / 3,533 |
| ARI where contexts exist: `scan` / strict / **`check`** | G4: ≥ strict − 0.02 | 1.00 / 0.99 / **0.99** | 0.95 / 0.91 / **0.88 missed** | 0.88 / 0.85 / **0.87** |
| proposes although it should abstain: `scan` / **`check`** | G2: 0 | 10 / **0** of 12 | 5 / **0** of 6 | 9 / **2 missed** of 12 |
| proposes on scrambled text: `scan` / **`check`** | G3: ≤ 10% | 72 / **4** of 72 | 66 / **6** of 66 | 47 / **4** of 48 |
| ARI lost to another layout, mean (worst): `scan` | | 0.02 (0.72) | 0.02 (0.36) | 0.01 (0.44) |
| … **`check`** | G1: ≤ 0.05 | **0.00 (0.00)** | **0.00 (0.00)** ¹ | **0.00 (0.00)** |
| same partition after 10% dropped, mean (worst): `check` | G5: ≥ 0.80 | 0.95 (0.00) | 0.93 (0.00) | 0.94 (0.00) |
| same checks after a cosmetic edit | G5: all | 72/72 | 66/66 | 48/48 |
| planted problems found | G6: ≥ 0.7 | 43/43 | 123/127 | 52/54 |
| false alarms per 100 documents (precision) | G6: ≤ 5 | 0.06 (0.91) | 0.10 (0.95) | 0.17 (0.90) |
| gone after the repair | G7: ≥ 90% | 43/43 | 123/123 | 52/52 |

¹ Over valid pairs. Two cases changed their partition or their number of groups
with the layout (0.97 agreement over all cases); that was the leak below.

Sources: `results/dev-candidate*`, `results/held-final*`, `results/recheck-final*`
(`.md` summary, `.tsv` every case). Abstaining counts as ARI 0 where contexts exist.

## What was learnt

1. **Do paths supply the answer?** Not while code speaks. Where words are nearly
   absent (`whisper`, 88–95% glue), yes: `scan` falls from 0.96 to 0.61 when files
   are shuffled, and with path words off, imports alone still cost up to 0.21 in a
   case (`results/dev-baseline-3.md`). `grade-contexts --dirs` compared paths with
   themselves; it now warns, and `--truth FILE` grades against a file kept outside.
2. **Clustering always finds groups.** `scan` finds contexts in all 72 scrambled
   dev cases. Testing against re-dealt words removes nearly all of that, and costs
   silence where evidence is thin: on `whisper` `check` proposes in 1 case of 6.
3. **ARI here is a weak instrument.** Ten private nouns per context are easy;
   most arms sit at the ceiling. Equal ARI does not mean equal methods.

## What went wrong

| found by | defect | now |
|---|---|---|
| review | a channel weight of 0 kept its words at full strength | fixed, tested |
| all dev cases in one directory | with 15+ unequal contexts pairs were merged one after the other (ARI 0.00) | fixed: raw modularity is not comparable between shapes; `grown` added |
| dev | `mixed-concerns` had 20 hits and 102 false alarms | fixed: ignores words that are usual in the context, needs three different ones |
| **held out** | reading depended on directory names: `literacy.` was dropped as a module only if a directory `literacy` was imported | fixed, tested in five languages; recheck is invariant |
| **held out** | a context with more than half of the files loses its own words: `skewed` 0.28, later `one-giant` 0.50 | **open**. Raising the 50% cap helped it and hurt others as much. `check` names the words it left out |
| **recheck** | near-copied files look like contexts (`boilerplate`), and so did one `quiet-single` case | **open** |
| reading a packet | pilot units in alphabetical order put each context side by side | fixed: hashed order, tested |

Also open:

- **Words cannot separate twins.** Two contexts with one vocabulary read as one
  (`homonym-twins`), and lexis says so. Among other contexts they come out as one
  context in two directories; the `split-context` check then offers "different
  contexts that use the same words" as its first alternative. All 5 false alarms
  in `twins-in-crowd` are of this kind.
- **Worst-case stability is poor.** Dropping 10% can flip a borderline case between
  proposing and abstaining (worst 0.00).
- **Code not made by the generator: two samples, not encouraging.** Both sit at the
  threshold, and the verdict flipped between versions of the candidate.
  - `tests/fixtures/shop` (16 files, hand-written; a person sees billing and catalog
    at once): first no proposal, now two contexts rated *weak*, one of which mixes
    billing with infrastructure files.
  - lexis itself: first no proposal, then four mostly weak contexts with four
    `mixed-concerns` reviews that the author judged mostly homographs (`rust`,
    `python`, `document` are subject matter here), now no proposal again.

  Read *weak* as "do not act on this".
- Methods in Java and C# have no declaring keyword, so responsibilities are missing.
- Import detection is lexical, and which files are read still depends on names
  (tests, `build/`, generated files are skipped).

## Changed after the study

None of this was tuned on, or measured by, the splits. The numbers above are those of
the frozen versions and were not touched. Up to cd36434 all study tables (`dev-after-fix`,
`held-after-fix`, `recheck-final`) and all pilot packets come out byte for byte the same
with the changed code, because generated sources contain none of the cases below. So the
study neither supports nor speaks against these changes; `tests/mutations.rs`,
`tests/packets.rs`, `tests/evidence.rs` and `tests/mcp.rs` do.

| found by review of 165ea57 | now |
|---|---|
| a generated-file marker or a very long line in a comment or string dropped the file, also from a packet | admission is a policy of its own: `packet` looks at code only; `check` honours a marker in a comment and says so |
| `require(` or `import(` in a comment, a string or a longer name hid the whole line; brackets in comments stretched an import; code after an import on its line was lost | imports are found in code whose comments and strings are blanked, and end where the statement ends |
| `import Walrus from …; Walrus.settle(x)` gave the module's name away | names given to whole modules are left out as qualifiers |
| found by a second look at 26ebf81: the same leak through `from` on the next line, `default as`, a typed binding, `lazy(() => import(…))`, `importlib.import_module` | left out as well |
| `compare` called 101 of 102 files, or a check with another level, the same | exact membership, level and confidence; `reassessed`, `gained`, `lost` (`lexis.changes/2`) |
| `.lexis.dict` could be a link out of the MCP root; parent and user ignore files had a say | nothing outside the directory is read |
| nested lists, ids and errors were unbounded | bounded, with `more` and `shortened` |
| `packet --key` could overwrite a file | only a new file outside the scanned directory |

| found by a third look, at 8c01378 | now |
|---|---|
| a packet took words from YAML, TOML, HTML, Vue, TSX, shells and other formats that are not plain code | an explicit list of five languages, `src/adapters/packet_languages.rs`; the rest is left out |
| Rust multi-line and raw strings, nested comments, Java text blocks, Go raw strings and nested templates could put text into a packet, or hide the code after them | a lexer for packets only, `src/core/reading/strict.rs`, that refuses what it cannot place |
| a shortened text had 401 characters; a single large item was not held to the size limit | 400, and the limit holds for one item, too |

The third set concerns `packet` and the size of answers. `check` reads as before (rules 3),
with the tolerant scanner; the README says what that means. `tests/packets.rs` has the cases.

Snapshots carry `reading.rules`, and `compare` gives a caution when two differ:

| rules | written by | |
|---|---|---|
| none, 1 | up to 7ece1b6 | the study's version |
| 2 | 26ebf81 | blind reading corrected |
| 3 | 8c01378 to cd36434 | more import forms |
| 3, wrongly | e16c85e to c967214 | already the vocabulary of `lexis audit` |
| 4 | after c967214 | the same reading, with a number of its own |

**A snapshot that says 3 does not tell which of the two readings made it.** Comparing two of
them gives a caution as well. Make both snapshots again with one version of lexis.
Still lexical: see *What is read* in the main README for what is not recognised.

## Decision proposed

Ship `check`, `compare` and `mcp` as **advisory** tools next to an unchanged `scan`,
and do not fail builds on them. Do not replace the clustering behind `scan`.

*What would prove this wrong:* take five repositories whose owners write down
their contexts and known misplacements **before** seeing any output. Withdraw the
checks if fewer than half of the `review` checks are accepted by the owners, or if
`check` abstains on more than two of the five. Nothing here predicts that outcome.

## Reproduce

The published tables, each from its own commit, in a directory that does not exist yet:

```sh
git worktree add --detach ../lexis-study d822887         # 93227db for the first two tables
cd ../lexis-study
cargo run --release --example study -- run recheck final # dev after-fix, held after-fix;
                                                         # at 93227db: dev candidate, held final
T=eval/study/results/recheck-final.tsv                    # some tables were committed later, so
git show main:$T | cmp - $T && echo same                 # compare with those on main
```

(The `.md` summaries also hold milliseconds and differ in those.) On the current version:

```sh
cargo test                                               # truth, canaries, MCP, pilot integrity
cargo run --release --example study -- run dev LABEL     # LABEL must be new; also: held, recheck
cargo run --release --example study -- delta LABEL eval/study/results   # against the published ones
cargo run --release --example study -- emit CASE DIR     # look at a case
(cd eval/study && sha256sum -c SHA256SUMS)               # protocol, truth and published tables
```

The blind pilot is in [../pilot](../pilot/README.md): 0 of 6 answers were valid by the
protocol; [SCORES.md](../pilot/SCORES.md) has a sensitivity score decided afterwards.
