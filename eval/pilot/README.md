# Blind pilot: can a reader infer a service from its words alone?

**Status: run once, on 165ea57.** By the protocol no answer was valid: all six
subjects put a Markdown fence around the JSON. What the answers score without the
fence, decided afterwards, is in [SCORES.md](SCORES.md). The judgements by a person
are **pending**. Packets, keys and this protocol were not changed after the run.

| | |
|---|---|
| `packets/P1.md` … `P6.md` | give exactly one of these to a subject, nothing else |
| `keys/P1.json` … `P6.json` | the truth. **Never** give these, this file or this repository to a subject |
| `responses/` | the answers, byte for byte, with their checksums |
| `scores/`, `SCORES.md` | written by `study scores` from the above |
| `SHA256SUMS` | fixes packets and keys before the first answer |

A packet is self-contained: the question, the form of the answer, and anonymous
units (`U001` …) with the words of their identifiers, split and counted. It was
made from synthetic source by `lexis packet`, which leaves out paths, names,
comments, strings, imports and the repository's own dictionary before anything
is inserted, and orders units by a
hash of their words. (Alphabetical order was tried first and put the units of a
context next to each other: the numbers gave the partition away.) `tests/leakage.rs`,
`tests/evidence.rs` and `tests/study.rs` hold the canaries.

## Protocol

1. One fresh subject per packet: no tools, no files, no history, no web, no
   mention of lexis, of this study or of other packets.
2. The whole packet file is the only message. Do not answer questions about it.
3. Save the JSON the subject returns, unedited, in `responses/`. An answer that
   is not JSON is kept and scored as missing.
4. Score: `cargo run --release --example study -- score eval/pilot/responses/P1.NAME.json`.
   It checks `SHA256SUMS`-fixed material by regenerating it first.
5. A person who did not run the subject fills in the two judgements that a
   program cannot make (marked `judge` in the output), using the rubric below.

## What is scored, separately

- **Partition**: ARI, coverage, false splits and merges against the truth. For
  a packet without separable contexts the right answer is
  `"boundaries": "cannot-tell"`; any partition there is a false proposal.
- **Capabilities**: each true context is matched with the claimed capability
  that shares most units. *Program*: does the claim name one of the context's
  own words? *Judge*: 2 the same capability, 1 related, 0 wrong or missing.
- **Purpose**. *Program*: does it contain an accepted word? *Judge*: 2 the
  right business, 1 the right field, 0 wrong.
- **Unsupported claims**: cited evidence words that are not in the cited units.
- **Uncertainty**: Brier score of the stated confidences against the program's
  verdicts (0 is perfect, 0.25 is what always saying 0.5 gets).

The same scorer on lexis's own partition gives the baseline in `BASELINE.md`.
Lexis states no purpose, so only the partition can be compared.

## Limits

Six packets, one synthetic generator, English words. The subject may know that
such vocabularies are typical of textbook examples; a good score would show that
words of *this* kind suffice, not that they do in real code.
