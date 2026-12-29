# Study protocol

Preregistered: this file, the generator and the frozen truth
(`truth/dev.jsonl`, `truth/held.jsonl`) were committed before any arm was
measured on them. Later changes are listed at the end, with their reason.

## Questions

1. How much of lexis's agreement with true contexts comes from reading the
   answer in paths and imports rather than from what the code says?
2. Does a partition survive changes that mean nothing (layout, order, a tenth
   of the files, cosmetic edits) and follow changes that mean something?
3. Does lexis stay silent when words cannot show a boundary?
4. Do its checks find planted problems, disappear when the problem is
   repaired, and leave everything else alone?
5. Can a reader who sees only anonymous words recover a service's purpose,
   capabilities and partition? (blind pilot, scored separately)

## Material

`examples/study/generate.rs` builds synthetic services from
`services.txt`. A document's context is decided first; its words, place and
imports follow. The truth is kept in the case, never read back from text or
paths, and lies outside anything lexis scans. No real repository is used:
**nothing here shows how lexis does on real code.**

The split is by scenario *family* and by *service* (hence vocabulary); no
family or service is in both. Each family has three scales (about 15, 45 and
160 documents; 3, 5 and 8 contexts) × 2 seeds, over Python, TypeScript, Go, Rust and
Java, one case in six mixing them.

| dev | what it is | right answer |
|---|---|---|
| clean | directories are the contexts | propose |
| layer-first | directories are technical layers | propose |
| shared-kernel | 40% of nouns shared by all contexts | propose |
| infra-leak | business files full of infrastructure (planted) | propose |
| misplaced | files in another context's directory (planted) | propose |
| single-context | one context | abstain |
| no-signal | glue words only | abstain |

| held out | what it is | right answer |
|---|---|---|
| misleading-names | paths, comments and strings use another context's words | propose |
| homonym-twins | two contexts with exactly the same words | abstain |
| same-nouns | same nouns, different verbs | either |
| split-context | one context in two directories with half its words each (planted) | propose |
| merged-directory | two contexts in one directory (planted) | propose |
| adapters | legitimate infrastructure adapters in every context | propose, and do not condemn the adapters |
| skewed | one large context, several tiny ones | propose |
| weak-signal | 80% of words are glue | either |
| drifted | shared kernel, misplaced files and leaks together (planted) | propose |

`homonym-twins` and `single-context` cannot be told apart from their words by
anyone. No honest method separates the twins; the test is that lexis does not
pretend to, and says that several contexts may hide behind one vocabulary.

## Arms

Every arm sees the same documents ("matched").

| arm | reads |
|---|---|
| current | lexis as it ships: code, comments, strings, imports, paths × 2.0 |
| path-free | the same without path words (imports still repeat paths) |
| location-free | without path words, imports and module qualifiers |
| strict | identifiers in code only; blind: no path, repo name or dictionary hints, ordered by content |
| path-words | clustering on path words only |
| directories | no clustering, one group per directory |
| each-alone, all-in-one | trivial controls |
| proposed | the diagnostic candidate, added after the baseline |

Closed channels are skipped before a word is inserted. (A weight of zero used
to keep the key: `1 + max(ln 0, 0) = 1`, full strength.)

Layouts: the family's own, by technical layer, and shuffled (every document
takes another's directory and name; imports follow the layout).
*Scrambled* text, functions dealt to random documents, is the negative control
for grouping.

## Measures

- **Agreement**: adjusted Rand index over placed documents, and again with
  every unplaced document on its own; always next to coverage. Undefined when
  the truth has one class: then only group count and false splits count.
- **Degenerate** results (fewer than two groups, or all singletons) are counted
  apart and never enter a layout comparison: a pair is *valid* when neither
  side is degenerate and both ARIs are defined.
- **False splits / false merges**: share of true pairs separated / of
  separate pairs joined. **Count error**: groups − contexts.
- **Extremity**: share in the largest group and share alone, with the two
  trivial partitions scored as controls. Authoritativeness, stability and
  extremity are the usual three questions asked of software clusterings; see
  Shtern & Tzerpos, *Clustering Methodologies for Software Engineering*, 2012,
  §4.2, <https://doi.org/10.1155/2012/792024> (section as pointed out by the
  study's owner; its full text could not be fetched from this host).
- **Layout loss**: ARI in the native layout minus ARI in each other layout,
  over valid pairs.
- **Stability**: ARI between the partitions before and after relayout, and
  before and after dropping 10% of documents (3 draws; mean and worst).
- **Sensitivity**: partition unchanged after cosmetic edits (functions
  reordered, other comments, strings and white space); a document rewritten
  with another context's functions joins that context's group.
- **Abstention**: proposing two or more groups where the right answer is to
  abstain is a false positive; not proposing where there are contexts is a
  false negative.
- **Checks** (proposed arm only): a check hits a plant when its kind and its
  subject match: `misplaced-file` the document, `split-context` both
  directories, `mixed-directory` the directory, `mixed-concerns` the document.
  Checks on anything else are false alarms, reported per 100 documents. After
  the planted repair the check must be gone; after a cosmetic edit the set of
  checks must be the same.
- **Cost**: milliseconds per case.

## Provisional goals

| | goal |
|---|---|
| G1 | mean layout loss ≤ 0.05 ARI |
| G2 | no proposal on single-context, no-signal and homonym-twins |
| G3 | proposals on at most 10% of scrambled cases |
| G4 | ARI not below the strict arm's by more than 0.02 where contexts exist |
| G5 | same partition after a cosmetic edit; ≥ 0.80 ARI after dropping 10% |
| G6 | planted problems: recall ≥ 0.7, ≤ 5 false alarms per 100 documents |
| G7 | ≥ 90% of repaired problems disappear from the checks |

They are targets, not results. A missed goal is reported as missed.

## Order of work

1. Freeze, commit. 2. Baseline arms on **dev**. 3. Build the candidate, tuning
on dev only. 4. Freeze the candidate, commit. 5. Run all arms **once** on
**held**; publish whatever comes out. Nothing is tuned on held failures. If a
defect found there is fixed at all, the fix is marked *after holdout* and that
split is spent: numbers after it are no longer held-out numbers.

The author of the generator also wrote the candidate and knows the families.
"Held out" therefore means never measured or tuned on, not unknown.

## Blind pilot

Packets hold anonymous units with split, normalised identifier words and
counts; nothing else. Unit ids follow content, not folders. Keys are kept in a
separate directory and fixed by fingerprint before any subject answers. A
subject gets the packet and its question, no tools, no repository, no history.
Purpose, capabilities, partition, unsupported claims and calibration of stated
uncertainty are scored separately. Until somebody runs it the pilot is
**unscored**, and is reported that way.

## Changes after registration

1. *After the first dev baseline, before anything was measured on held.* All
   arms that read code scored ARI 1.00 on dev (`results/dev-baseline.md`), a
   ceiling that hides any difference between them. Harder families were
   **added**; the cases frozen before are byte for byte the same. Dev: `thin`
   (60% and 75% of words are glue), `blurred` (35% and 55% of nouns may come
   from any context), `coreless` (no words that all files of a context share).
   Held: `rough` (all three at once). All four: propose.
2. *After the second dev baseline (`results/dev-baseline-2.md`), before held.*
   Still a ceiling: ten private nouns per context are enough even among 75%
   glue. One dev family was added, `whisper` (88% and 95% glue; either answer),
   to see whether paths supply the answer when the code hardly does. Held was
   not touched again. Consequence, stated now: this material is easy to group,
   so equal ARI between arms here is weak evidence that they are equal.
3. *While building the candidate, before held.* On all dev cases put in one
   directory (4,878 files) the candidate abstained although it had found every
   context: raw modularity cannot be compared between partitions of different
   shape, so unequal pairs were merged one after the other. No dev family had
   many or unequal contexts. **Added** `grown` (dev: 9, 15 and 24 contexts of
   very different size) and `conglomerate` (held: the same with 25% shared
   nouns and misplaced files). The defect is fixed after adding them.
4. *Before held.* Checks have two levels. Goal G6 counts `review`; a `note`
   ("probably fine, because …") is reported next to it. Precision per kind is
   reported as well, because alarms per 100 documents flatters rare plants.
   When lexis abstains it may list *leads*, marked as unsupported; they count
   as abstaining.
5. *After the held run (`results/held-final.md`), before any fix.* Held is
   spent and may be used like dev from here on. It showed two defects: the
   partition depended slightly on the layout (a body word was dropped as a
   module qualifier only when a directory of that name was imported), and a
   context with more than half of the files loses its own words. A third
   split, `recheck`, with three new services and eight new families, was
   frozen before fixing them, and is run once when they are fixed:

   | recheck | what it is | right answer |
   |---|---|---|
   | one-giant | one context four times the usual size, layered directories | propose |
   | path-echo | directories are called like variables in the code | propose |
   | twins-in-crowd | two contexts with the same words among others | propose; the twins cannot be told apart, so ARI 1 is out of reach |
   | boilerplate | one context, two of three files are near-copies | abstain |
   | quiet-single | one context, 40% glue | abstain |
   | messy | shared words, glue, misplaced files and leaks (planted) | propose |
   | uneven-merge | a large and a small context in one directory (planted) | propose |
   | three-way-split | one context in three directories (planted) | propose |

   The goals stay as they are.
6. *Before the recheck.* The layout leak is fixed: a word that the code also
   uses on its own is a variable, whatever is imported. For the dominant
   context, letting words in up to 70%, 85% or 100% of the files count (instead
   of 50%) was tried on dev and held: `skewed` went from 0.28 to 0.45–0.50, but
   `blurred`, `rough` and `same-nouns` lost as much and false alarms rose. The
   rule stays at 50% and the defect stays **open**; lexis now names the words it
   left out for being everywhere.
