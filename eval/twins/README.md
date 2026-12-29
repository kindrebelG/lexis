# Can lexis tell that two parts of a repository do the same job?

Lexis itself was the first case: an old engine in `src/core` and a new one in
`crates`, both used by `src/cli`, neither using the other. Lexis did not say so.

## The first idea (made while looking at lexis and 18 other repositories)

Two large parts, neither inside the other, that hardly use each other, that
something else uses both of, and that define types by the same names. It named
lexis, moody-alpha and rust-analyzer. That proves nothing: it was made there.

## The test, written before any case was looked at

**Cases.** Full histories of 16 TypeScript and Rust repositories, none of them
among the 19 above except trigger.dev, which was not one of them either. From
each: commits that delete most of a directory of source code. By reading the
commit, and without running the rule, a deletion is a *migration* when
the message or the code says something else had taken over the job, and that
something was in the repository before the deletion. The two directories are
written to `cases.tsv` before the rule is run on any of them.

**Question.** On the last commit before the deletion began, does the rule name the
pair (or a directory that holds, or is held by, each side, but not both)?

**False alarms.** Every other pair it names in those snapshots is read. Two
parts that do the same job by design (a server and its client, two drivers of
one port) count as wrong unless lexis says that is what they are.

**Split.** Half of the repositories, by name, are for tuning. The other half is
scored once.

**Pass, held out.** At least half of the migrations named, and at least half of
all named pairs true. With so few cases this says "useful hint", no more.

## The cases

`mine.py` lists commits that empty a directory; `cases.tsv` holds the 15 that
were judged migrations, before the rule was run on them. Tuning: bevy, biome,
cal.com, deno, directus, immich, n8n, nushell. Held out: the rest by name.
Left out: moves to another repository, renames, rewrites within one commit,
features dropped with nothing in their place, and tests.

Known beforehand: that zed once had `gpui2` beside `gpui` was known when the
rule that strips a trailing `2` from names was written. For zed that part is no
surprise to the rule, so results are also given without zed.

## The rule as it was frozen

`crates/insight/src/twins.rs`. Changed on the tuning half and the 34 design
repositories only: usual names count for little (`dict/type_names.tsv`), names a
whole family has do not count, directories named as versions of one thing need
less, large overlaps need no common user, two languages are never compared.
Tuning: 4 of 5 named (cal.com's pages have no types of their own), 27 other pairs.

## Result: missed

Held out: **4 of 10** migrations named, wanted 5 (`held.txt`). The first run said
3: the example printed only 12 pairs and zed has 42, `gpui` the 25th. The rule was
not touched. Without zed, which was known beforehand: 2 of 6.

Other pairs, read in the source: all 41 of zed's `2` crates are old and new. Of the
11 elsewhere, 7 are one thing written twice (`ruff_server` and `ty_server`,
`lexicalToHtml` and `lexicalToHtml_deprecated`, the upload handlers of two payload
packages, the fair queue of trigger.dev, the assets of two turbopack crates, the
evaluation harness in zed's `agent`, the stream types of `open_ai` and
`open_router`), 2 are test material, 1 is alike by design (hooks of collections and
globals) and 1 was not decided. More than half true: that part passes.

So: what it names is worth a look, and silence means nothing. It misses a
replacement that chose other names (slate and lexical, text threads and agent),
one in another language (turborepo's Go, zed's styles), and code without types.
It is asked as a question for that reason. These cases are now used up.
