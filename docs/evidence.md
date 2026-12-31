# What we tested

The README has the short version. This is the longer one, with links to the write-ups and raw answers in [`eval/`](../eval).

Three things to keep in mind while you read it:

- The planted faults are the kinds lexis looks for: dependencies that run backwards, folders that use each other, storage code in an
  odd place, copied types and copied folders.
- Whoever built lexis also made these tests and did the scoring. Many of the readers and judges were AI models.
- For the tests with agents, the pass mark was written down before the runs. "Missed" means that mark was missed.

## Is what it says true?

| | Result |
|---|---|
| Links (who uses what), against the TypeScript compiler | 99% right, 87% found ([by repository](#links-against-the-typescript-compiler)) |
| Links in Rust, against rust-analyzer | nearly all right, about nine in ten found. That's from the message of commit `aeaaef1`; the numbers weren't kept |
| Links in Python and Go | not measured |
| Suggestions of `lexis model` | 56 of 58 true, 38 of 58 worth acting on or thinking about ([notes](../eval/notes/README.md)) |
| Its suggestion that a step is repeated by hand in many places | **missed** twice: 27 of 34 and 27 of 35 true, where 90% was wanted. Now listed after everything else ([repeated](../eval/repeated/README.md)) |
| Its question whether two parts do the same job | **missed**: it named 4 of 10 real cases, where 5 were wanted. Silence means nothing here ([twins](../eval/twins/README.md)) |
| Claims of `lexis audit`, without the ones it marks as hunches | 11 of 322 false, about half worth acting on ([field](../eval/field/README.md)) |
| `lexis review` on planted mistakes | finds 251 of 299 ([review](../eval/review/README.md)) |
| `lexis review` on ordinary commits | says nothing about 92 of 100. Nobody checked what those 92 may hide |
| `lexis review` on imports forgotten in a move | names 43 of 47, with no alarm on 166 ordinary commits ([loose ends](../eval/loose/README.md)) |
| `lexis conflicts` on 65 merges that git made without a word | 16 were broken. It flags 14, and all 14 are among those. The 16 come from six different breaks, and it finds four of the six. An earlier round in Rust **missed**: 11 of 15 ([conflicts](../eval/conflicts/README.md)) |
| `lexis fitness` on 600 ordinary commits | stops 5, all for a true reason ([fitness](../eval/fitness/README.md)) |
| `lexis fitness` on 120 planted faults | catches 65, but only 12 of the 40 that bring in a database or service |
| Folders linked to fewer others keep later changes inside | true in all ten repositories that could be scored, but weak (rank correlation 0.23). Seven measures were tried and two held up ([parallel](../eval/parallel/README.md)) |

## Does it help an agent?

| Task | With lexis | Without | |
|---|---|---|---|
| Sonnet lists design faults for one minute, 100 planted ([benchmark](../eval/benchmark/README.md)) | 62.5 | 24 | better |
| the same, after 15 seconds | 48.5 | 7 | better |
| the same, faults both runs found, of those either found | 87% | 41% | steadier |
| the same, output tokens a run | 3,382 | 4,249 | 20% fewer |
| the same, its other findings that are true, and real faults | 44 and 23 of 48 | 44 and 18 of 47 | no clear difference |
| Sonnet, one minute, ten other repositories ([duel](../eval/duel/README.md)) | 43.5 | 20 | better |
| Opus, one minute, the same ten | 46 | 40 | not clear. Ahead after 30 seconds: 37.5 and 12 |
| No clock, 100 planted: Haiku | 58.5 | 37.5 | better |
| No clock: Sonnet | 80 | 63 | better |
| No clock: Opus | 85 | 75 | not clear |
| Review a diff, 50 planted mistakes, 90 seconds | 46.5 | 41.5 | not clear |
| Repair planted faults ([repair](../eval/repair/README.md)) | 47 of 100 | 36 of 100 | **missed**: 5 of 10 repositories left broken with lexis, 0 without |
| the same, once `review` named broken imports | 48 of 100 | not run | 0 of 10 left broken, as far as scripts could tell |
| Improve a design with one change, judged blind, 24 pairs ([clarity](../eval/clarity/README.md)) | 9 won | 13 won | no better. 2 drawn, 15% fewer tokens |
| Do a task taken from a real commit, 6 pairs ([tasks](../eval/tasks/README.md)) | 1 won | 3 won | **missed**. 2 drawn |
| Merge a change with somebody else's, 12 runs a side ([conflicts](../eval/conflicts/README.md)) | 12 of 12 good | 12 of 12 good | **missed**: 16% fewer tokens and 15% less time, where a quarter was wanted |
| Merge six branches without a type checker, 12 runs a side | nothing left broken | nothing left broken | 33% fewer tokens, but 0 of 12 wrote a missing database migration with lexis, and 10 of 12 without |
| the same, once `conflicts` named values left behind in SQL, 8 runs a side | 19 of 24 migrations | 16 of 24 | no longer worse, not shown to be better |
| Find code that no test runs, given the coverage report ([untested](../eval/untested/README.md)) | 40 of 40 | 40 of 40 | **missed**: 4% fewer tokens, where a quarter was wanted |

The better the model, the less lexis adds. And whoever is handed a list looks less beyond it, which is what happened to the migration.

With no agent at all, `lexis audit` puts 82 of the benchmark's 100 faults on its first page. The first build tested managed 1. Finding
faults isn't the same as better code, and the tests of that are the ones that say "no better" above.

## Can the map tell good code from bad?

No. We took 12 projects known for their design and 18 that call themselves vibe-coded, and compared each of the 12 with each of the 18.
A coin gets 50%, and the well-known project had

- the smaller share of circular links between folders in 49.5% of the pairs,
- the smaller share of files in a circle in 44.9%,
- more code free of I/O in 63.4%.

That was counted on 29 December 2026 at commit `d126e16`, from the data in the page that `lexis model DIR --html FILE` writes, with a tie
as half a win. The version just before it grouped files and counted circles differently, and its first number was 67.1%. That's a lot of
movement for code that didn't change. Since then lexis also counts the browser's page, canvas, sound and video as I/O, so the last
number belongs to the older rule and hasn't been counted again.

We also drew the same kind of data in four other ways and showed unlabelled pairs to AI judges. Three drawings did no better than chance.
The fourth was right 14 times in 20, which is close to what luck gives you in four tries ([elegance](../eval/elegance/README.md)).

"Vibe-coded" doesn't say much by itself, either. In [another test](../eval/clarity/README.md), readers gave six of those projects 5.6 out of 10
for their design, and six well-known ones 6.8.

As for the red lines, agents read 143 circular links between files, in nine projects. 100 did no harm, 43 had a small cost, and none did
worse than that as far as they could show ([circles](../eval/elegance/CIRCLES.md)).

## Tried and dropped

- A suggestion about files that open their own connection to a database or service. The facts were mostly right, but only 7 of 38 were
  worth a thought ([notes](../eval/notes/README.md)).
- A `fitness` rule for a database client in an odd place. On repositories it wasn't made on, it found nothing new
  ([fitness](../eval/fitness/README.md)).
- A question about a fix that one copy got and the other didn't. It came up on 5 of 1,599 commits, and was worth asking on 2 of them
  ([missed](../eval/missed/README.md)).
- A suggestion about concepts that have no home of their own. Of the 23 it raised, 2 were clearly worth it and 2 may have been
  ([notes](../eval/notes/README.md)).
- A guess at which folders will change together. Links added next to nothing to what size, activity and nearby paths already say
  ([parallel](../eval/parallel/README.md)).

## Links against the TypeScript compiler

Measured on 29 December 2026 with version 0.6.1. None of these repositories was new to lexis. Their dependencies weren't installed, so for
about a third of the links lexis drew, the compiler had no answer. Those aren't counted as right or wrong.

| | right | found | no answer |
|---|---|---|---|
| trpc `cc24408` | 99.6% | 85.9% | 1,941 |
| query `2102389` | 99.0% | 92.8% | 6,101 |
| excalidraw `c2afe49` | 98.9% | 84.9% | 7,752 |
| redux-toolkit `69820b1` | 99.3% | 72.6% | 1,347 |
| vite `744c1c3` | 99.6% | 86.0% | 467 |
| nest `ae947f4` | 99.3% | 95.9% | 10,924 |
| together | 55,420 of 55,827 | 55,413 of 63,332 | 28,532 |

To repeat it, with `TS_DIR` set to a folder that has `typescript` installed:

```sh
node eval/model/tsc.mjs REPO files.txt > truth.tsv
cargo run --release -p lexis-model --example uses -- REPO > ours.tsv
python3 eval/model/agree.py ours.tsv truth.tsv files.txt
```
