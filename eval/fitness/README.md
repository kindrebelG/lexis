# Does the architecture stay as good as it was?

A fitness function here compares a repository with itself, at every depth of
directories, never with other repositories: nothing measured so far can say
that one repository is better designed than another (`eval/parallel`,
`eval/notes`).

## Rules, written before any commit was replayed

`lexis fitness BEFORE..AFTER` breaks when, and only when:

1. **Loop.** A directory starts to use one beside it that, directly or through
   others beside it, already uses it.
2. **Outside.** A directory that dealt with no files, networks, databases or
   other programs now does.
3. **Core.** Something in a directory that `.lexis.fitness` declares as core now
   depends on the outside, itself or through what it runs.

Everything else is shown and does not break anything.

**Quiet.** Ordinary commits of public repositories with full contents
(`~/.cache/lexis/bench/full`): 100 each, newest first, no merges, 1 to 60 code
files. Tuning: excalidraw, helix, nest, pretalx, query, redash. Held out, once:
immich, ripgrep, traefik, trigger.dev, trpc, vite.
Pass, held out: at least 90% of the commits break nothing, and of the breaks,
read one by one, at least half are true and worth a word in a review.

**Finds.** The 20 reversed dependencies, 20 tangles and 20 leaks planted in the ten
repositories of `eval/benchmark`. They are used up, so this is no proof, only a
check that being quiet was not bought with blindness. Wanted: half.

## Result: passed

| | commits | break something | true |
|---|---|---|---|
| tuning | 600 | 4 | 3 (the fourth was an example app; those no longer count) |
| **held out** | 600 | **5** (99% quiet) | **5**, read in the source; 3 or 4 worth a word in a review |

Planted: 14 of 20 reversed dependencies, 16 of 20 tangles, 7 of 20 leaks: 37 of 60.
Most missed loops lie in directories that were in a loop already; most missed
leaks in directories that dealt with the outside already. Five breaks are few:
that they are all true says less than that there are so few.

## Both engines in `lexis review`

`review` guessed its links from names. Now the syntax trees give it the certain ones and the loops; the words still
find leaks and copies. On the 100 planted faults of the benchmark: 87 found among 123 findings before, **90 among 100**
after. On 300 ordinary commits of the tuning repositories nothing changes: 9 commits with findings, 16 findings, before
and after. It takes 1.5 s instead of 1.2 s. The planted faults had been used before, so this compares two builds and
proves nothing about new code.

## A client in an odd place (28 December)

`fitness` missed 13 of the 20 planted leaks: the directory had dealings with the outside already. A new break: a file brings in a driver or client library, it is
no adapter, there are four files or more beside it, and none of those brings in any. On the planted leaks of `eval/benchmark` 13 of 20 instead of 7; on the
600 tuning commits no new break. Both were looked at while making it.

**Written before the held-out run.** The build is frozen at the commit that adds this text.

- Quiet: the 600 held-out commits (immich, ripgrep, traefik, trigger.dev, trpc, vite). This break on at most 1% of them, and every one true in the source.
- Finds: the 20 leaks planted in the ten repositories of `eval/duel/twelfth`, on which `fitness` has never been scored. Of those in languages with a syntax
  tree, at least half, by any break. The word engine was developed on these ten, `fitness` was not.

Both have to hold, or the break is taken out.

### Result: failed, and taken out

| | wanted | got |
|---|---|---|
| held-out commits it breaks on | at most 1%, all true | none of 600, so nothing to judge |
| planted leaks found, by any break | half | **5 of 12** (n8n, sentry, airflow, nomad, vector, trigger.dev) |

The five were found without it too: on repositories it was not made on, the new break found nothing at all, and the step from 7 to 13 was fitting. What was missed
takes in the project's own cache or replica (`from sentry.utils.cache import cache`, `$replica`), a mail, cloud or Consul client in a directory with
few files or with others that have one, or a query through a model. For those `lexis review` asks; a gate that forbids needs something
surer. On the same ten repositories, all languages, the older breaks find 11 of 20 reversed dependencies and 12 of 20 tangles, less than the 14 and 16
of the first set. The code is in commit 7887974.

## What a file only hands on (28 December)

`export { x } from '../b'` and `pub use` mention nothing in the code, so such a file closed a loop unseen. They count now. This was found
while making a demo, not by a test. On the same 1,200 ordinary commits as above, all of them used before, the build before and the one with this
stop the same 8: no more noise, and nothing found there either.
