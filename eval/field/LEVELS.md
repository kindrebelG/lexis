# Is altitude what readers see?

Until 2026-12-23 nobody had asked. `altitude` and `separation` were formulas over word lists,
and the reports led with them.

## Test

240 files, 20 drawn by chance from each of 12 repositories (40 to 500 lines, no tests or migrations).
Readers (a language model, one for four repositories) rated each file by `LEVEL.md`, without knowing of lexis:
a level from 0, only the machine, to 4, only the subject; and whether it mixes the two. A second reader
rated 60 of them again. The readers saw most files without imports and comments, with long lines cut.

| | level, rank correlation | mixes, kappa |
|---|---|---|
| reader and reader (60 files) | 0.91, all within one step | 0.44 |
| old altitude, old separation | 0.52 | none: AUC 0.55 by functions, 0.54 by files; 0.50 is chance |
| new altitude, new mixing | 0.68 (0.65 within a repository) | 0.42 |

Of two files of one repository two or more steps apart, the new altitude puts 90% in the right order.
Of the files said to mix, 52% do for the reader; of those that do for the reader, 67% are found.

## What was wrong

The words, not the formula. No weighting of business, glue and technical got past 0.60, nor did a
regression over 21 measures, nor word embeddings (0.55). To the old lists every unknown word was
business: `pagination` as much as `invoice`. Now 6120 words are graded from 0 to 4 (`WORDS.md`,
`dict/grades.txt`), a name is the average of its words, and a file of its names. The words of a repository's
own types count as its subject if the dictionary does not call them technical.

A file does both when it has six names about the subject and asks three things of the machine: names reached
through another, all of machine words, that are more than computing on values and that nobody here declares.

## What this does not show

The rules and both cut-offs were chosen on these files. So the same was done once more on 160 files of eight repositories
lexis had never seen (round 5):

| unseen | level, rank correlation | mixes, kappa |
|---|---|---|
| reader and reader (60 files) | 0.89 | 0.70 |
| old altitude, old separation | 0.44 | none: AUC 0.45 and 0.47 |
| new altitude, new mixing | 0.49 (0.47 within a repository) | 0.41 |

**Mixing holds. Most of altitude's gain does not:** 0.65 within a repository became 0.47, against a goal of 0.60. It is good on
Smartstore and outline (0.8) and says nothing on pocketbase and openmrs-core (0.06, 0.15). Of two files two or more steps
apart, 79% are in the right order. Read altitude for directories and extremes, not to compare two files.

## A third time, and a repair that did not hold

200 files by chance from ten repositories of rounds 7 and 8, of which no file had been rated. Two readers agree at 0.94 on 60 of them, all within one step; on mixing at kappa 0.77.

| unseen | level within a repository | all files together | two steps apart, right order | mixes, kappa |
|---|---|---|---|---|
| altitude as it is | **0.55** | 0.54 | 83% | 0.32 |
| with the subject learnt from the names of the collection's own types | 0.54 | 0.53 | 83% | 0.32 |

The second had gone from 0.47 to 0.55 on the repositories of round 5, and all 33 ways of doing it were better there. Here it helped hoppscotch and rubygems.org and hurt InvenTree, kanboard and monica.
It had to beat the first to stay, by a rule written down before, and was taken back. Over the 18 unseen repositories of both rounds altitude agrees at 0.51; the goal of 0.60 is missed.
Of the files said to mix, 38% do for the reader here, 55% in round 5: point at them, do not count on them.

## Tried and left out

- Machine work only by infrastructure words (AUC 0.61), or without names common in the repository (0.61 to 0.79): both worse.
- Machine things brought in by imports: no better (kappa 0.34 to 0.42).

# Can usefulness be told from the code?

No. 443 labelled claims of the earlier rounds: about 20 features (size, users, number of copies, drift, distance, altitude)
in a regression, always scored on repositories left out, tell useful from idle with AUC 0.54 (written-twice), 0.58 (against the grain) and
0.59 (entangled). Whether a true thing is worth doing depends on what its owners meant. What does tell is the kind: grab-bag 8 of 11
useful, entangled 32 of 61, against the grain 54 of 138, hub 9 of 30, written-twice 43 of 143. Kinds are listed in that order now.
`same-name-only` was useful in 0 of 9 and is gone.

# Contexts where directories are layers

On the eight repositories of round 5, mostly divided by technical layer, contexts agreed badly with readings (precision 0.23, ARI 0.22).
There the business is in the names of files. Grouping files by the subject in their path (`core/audit/areas.rs`) gives:

| ARI | tuning (10) | round 1 (12) | round 2 (8) | round 5 (8) |
|---|---|---|---|---|
| contexts, by directories and links | 0.70 | 0.69 | 0.54 | 0.22 |
| areas, by names | 0.40 | 0.60 | 0.43 | 0.49 |
| the better of the two, if one knew | 0.72 | 0.78 | 0.68 | 0.52 |

One does not know. Six signals were tried to tell the two kinds of repository apart without a reading; the best has a rank correlation of
0.22 with what would be gained. So lexis shows both and says what each goes by. The readings of round 5 were themselves made from paths and names, not from
the source, which flatters areas; those of the other rounds were not.

Round 6, eight more unseen repositories, readings made from excerpts, declarations and imports: contexts ARI 0.14, areas 0.43, better of the two 0.43 (goal 0.60).
Areas were better on all eight. They are a start for finding contexts, not a map of them.

# What tells a false claim

Three rounds in a row ended near 9% false, each for new small reasons. Over the six unseen rounds:

| claim rests on | claims | false |
|---|---|---|
| against the grain, one name | 117 | 21% |
| against the grain, two or more | 79 | 8% |
| entangled, three or more | 73 | 1% |

A claim about an exception looks for just the links that are wrong, and one name in common is often chance. So what rests on
one name is now a hunch, whatever its kind. With that and four repairs (names brought in and never used, imports that spell out another
place, names a neighbour gives, released library files), the labelled claims of rounds 1 to 6, which these rules have seen, fall so:
stated 341, 9 false (2.6%); hunches 136, 10 false (7%); no longer made 85, 41 false. Seven of the nine are classes with one role
in several places (`AdminMenu` of each plugin). A rule for those caught one of seven, demoted 25 claims, and was dropped.

# Contexts: what was tried and did not hold

Scores here are strict: a file that was put nowhere is a group of its own. Seen: 45 repositories. Unseen: the ten of round 8, once.

| | seen | unseen |
|---|---|---|
| contexts (directories, links, words) | 0.46 | 0.16 |
| areas as they are | 0.27 | 0.20 |
| areas named by what is no role (`tools/roles.txt`), the rest by links | 0.46 | 0.21 |
| two readers with each other (round 6) | | 0.77 |

- One word per file, chosen in ten ways: 0.18 to 0.32. Groups of files, words and links by modularity: 0.20 to 0.35.
- "A directory that shares its vocabulary with its neighbours is a layer, one that has its own is a context": 0.48 on 37 seen, 0.26 on the eight held out, where areas had 0.25.
- A list of role words helped on every seen round and failed on the next, whose channels were called `http`, `grpc`, `mcp`, `sdk`, `cmd`, `os`. To find such words in the collection itself helped nowhere.
- With the right word for each file and perfect joining 0.41 would be reached; what is missing most is what to do with files whose path says nothing.
- No signal tells which of the two views is right for a repository (best, by links: +0.03 held out).

So names, paths and links do not give bounded contexts in code that is laid out by layers. Meaning would have to come from elsewhere: a person who names them, or a model.

# Contexts that somebody names

If the names of the contexts are given, how many files go to the right one? A reader's names and one line on each are given to
lexis, and its placing is compared with that same reader's. Weights chosen on the other repositories; round 8 scored once.

| strict ARI | tuning | round 8 (10, held back) |
|---|---|---|
| found by lexis alone, better of two views | | 0.28 (as it is now) |
| only the names given | 0.54 | 0.37, 57% of files right |
| names and a line on each | 0.62 | **0.54**, 73% right (59 to 85) |

- **This is not finding contexts**, and 0.54 is still under the goal of 0.60. A person has to say what they are.
- It flatters: the one who wrote the lines also placed the files. With the names of one reader and the drawing of the other it was
  0.53 against 0.57 on round 6 (seen).
- Round 8 had been used once before, to refuse the new areas; nothing here was chosen on it.
- `tools/namedrs.py` does it through `lexis audit --contexts` itself: 0.541, as the experiment (0.538).

# Altitude: weights learnt from the ratings

599 rated files of 30 repositories, a weight for every word learnt from the readers' levels, alone or on top of altitude (`tools/learnt_words.py`).
Each repository was scored by weights, and settings, chosen without it: 0.572 against 0.571 for altitude as it is; gain 0.002 (95% -0.056 to 0.062), better on 15 of 30.
Six hundred ratings teach nothing the graded words do not have already. What is missing is not better weights for words.
