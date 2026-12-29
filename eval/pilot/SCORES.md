# Scores of the blind pilot

Written by `cargo run --release --example study -- scores`; do not edit.

Packets, keys and questions are the ones frozen in commit 165ea57. Six fresh
sessions of Claude Opus 5.6 (high effort) got one packet each. Whoever ran them
reports that every session's event stream was complete and shows no tool, command
or file activity. That is a check of events, not proof of isolation at the provider.

## Primary: the answer as it came

The question asked for "this JSON and nothing else". Every subject wrapped the JSON
in a Markdown fence. By the protocol such an answer is missing.

**0 of 6 answers are valid.**

| answer | primary score |
|---|---|
| P1.opus-5-6 | missing: the response is not JSON: score it as missing |
| P2.opus-5-6 | missing: the response is not JSON: score it as missing |
| P3.opus-5-6 | missing: the response is not JSON: score it as missing |
| P4.opus-5-6 | missing: the response is not JSON: score it as missing |
| P5.opus-5-6 | missing: the response is not JSON: score it as missing |
| P6.opus-5-6 | missing: the response is not JSON: score it as missing |

## Sensitivity, decided after seeing the answers

The same scorer after removing exactly one outer fence (first line and last line)
and nothing else. This is **not** the preregistered score.

| packet | boundaries: right answer / given | ARI | false splits / merges | coverage | contexts named with one of their words | purpose: program's verdict | cited words not in their units | Brier (statements) |
|---|---|---|---|---|---|---|---|---|
| P1 | proposed / proposed | 1.0 | 0.0 / 0.0 | 1.0 | 5/5 | true | 0 of 54 | 0.005 (7) |
| P2 | proposed / proposed | 1.0 | 0.0 / 0.0 | 1.0 | 3/3 | true | 0 of 33 | 0.008 (5) |
| P3 | cannot-tell / cannot-tell | – | – / – | – | – | true | 0 of 0 | 0.038 (2) |
| P4 | cannot-tell / cannot-tell | – | – / – | – | – | true | 0 of 0 | 0.065 (2) |
| P5 | cannot-tell / cannot-tell | – | – / – | – | – | true | 0 of 0 | 0.016 (2) |
| P6 | proposed / proposed | 1.0 | 0.0 / 0.0 | 1.0 | 5/5 | true | 0 of 59 | 0.003 (7) |
| **all** | | | | | | | 0 of 146 | 0.013 (25) |

Brier: 0 is perfect, 0.25 is always saying 0.5. The total is pooled over statements
from the rounded rows; computed from the unrounded confidences it is 0.01338.
Score sheets: `scores/`.

## Judgements by a person: pending

Whether each purpose and each capability is *right* (2, 1 or 0, see README) has not
been judged. The fields are `"judge": null` in the score sheets. Nobody has filled
them in, and no program did so in a person's place.

## What this does and does not show

- By the rule fixed beforehand the pilot produced **no valid answer**. What follows
  rests on a repair chosen afterwards, however small.
- The three partitions are perfect, and so is lexis's own partition of the same
  packets (`BASELINE.md`). The packets are too easy to tell the two apart.
- The purpose and naming columns are substring matches: they would accept a wrong
  sentence that contains the right word. For P5 the right purpose is "cannot-tell".
- "0 unsupported" means that each cited word occurs in the cited units. It does not
  mean that what a subject says the system *does* is true: that prices are matched
  against competitors', for example, is a guess from the words `match` and
  `competitor`, and nothing checked it.
- Six answers, one model, one generator, English textbook vocabulary, and stated
  confidences on 25 decisions of which all were right: too little to judge calibration.
- Nothing here says anything about real repositories.
