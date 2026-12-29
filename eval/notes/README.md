# Are the notes of `lexis model` right, and worth acting on?

Sceptical readers (Sonnet 5.6, medium effort) open the code behind each note and
try to refute it: is it true, and would you, owning this code, do something
about it (`act`), perhaps (`consider`), or is it noise (`no`)?

## First round: tuning

56 notes drawn at random from the 25 strongest of six repositories
(trigger.dev, n8n, sentry, umbraco-cms, nomad, airflow).

| Note | act | consider | no |
|---|---|---|---|
| rules far from their data | 0 | 1 | 17 |
| written more than once | 3 | 2 | 13 |
| values without a type | 0 | 9 | 9 |
| concept without a home | 0 | 0 | 2 |

46 of 56 were true as stated. Causes of noise, each now ruled out by a rule: reading
fields of plain data is no rule about it (note dropped, and decisions looked for
instead); generated files; constructors that only store what they get; parameters
that follow a convention instead of being handed on; names that mean several things.

## Second round: repositories these rules had not seen

Written down before the draw. Up to 60 notes from the 15 strongest of eight
repositories, four mostly TypeScript and four mostly Rust. Met when at least 90%
are true as stated, at least half are `act` or `consider`, and at least one in
five is `act`.

**Met.** 58 notes (cal.com, strapi, directus, insomnia, zed, quickwit, risingwave,
influxdb); verdicts in `second.json`.

| Note | act | consider | no | true as stated |
|---|---|---|---|---|
| written more than once | 18 | 6 | 12 | 36 of 36 |
| values without a type | 0 | 12 | 7 | 19 of 19 |
| one decision in many places | 0 | 2 | 1 | 1 of 3, 2 partly |
| **all** | **18 (31%)** | **20** | **20** | **56 of 58 (97%)** |

Decisions are too few here to say anything about them. What was noise: old versions
kept for migrations, starter templates, test helpers, constructors. All but the last
are now ruled out, so these eight repositories are no longer unseen.

## Tried and dropped: a concept without a place of its own

After the spectrum test, where the better change to kerncms was a module for its
trash. The rule: at least four different things are done to a concept, by functions
that share code, over three files or more, none named after it. Written with the
trash in mind, and it finds it. Of the 23 it was seen to raise over the practice
repositories, by one reading (mine) two are clearly worth raising (`trash` in kerncms,
`debrief` in suflyor) and two may be (`vision` in suflyor, `user` in boring-forum).
The rest are shared words (`choice`, `input`, `status`, `read`) or the subject of the
whole program (`trait` in rust-analyzer, `controller` in nest). Not shipped.

It is the third rule about concepts to fail on noise. Names and links show where a
word is; whether it is a thing with rules of its own takes reading.

## One type written twice

The same fields in two places, compared by name and weighed by how rare each is
(`crates/insight/src/alike.rs`): six shared or more, three quarters of all their
weight, each the other's nearest, not in one directory, one language, neither using
the other. All 50 pairs on the 28 repositories of the spectrum are in `twins.txt`.

- As a way to see more planted faults it failed. The target was 250 of the 299 in the
  thirty used repositories; the brief shows 217. The new languages can read only 33 of
  the 82 it misses, so 250 needed every one. Of 42 planted copies this rule finds 4:
  they share few fields, and looser rules bury them (2,700 pairs).
- What it does raise is mostly bigger than what was planted: whole records of 8 to 22
  fields, twice. Many are one record on both sides of a boundary (a row and what a page
  shows of it), which can be on purpose. No reader has judged them yet.
- 41 pairs in 1.25 million lines that their authors call vibe-coded, 9 in 1.23 million
  well-crafted ones. Weaker than it sounds: 17 of the 41 are in one repository, and
  picking one of each kind, the vibe-coded one has more in 68% of cases (50% is chance).
  The one kind of project is mostly applications, the other mostly libraries. Not a grade.

## Its own connection

A file that connects to a database, cache, queue or cloud itself instead of being handed a connection
(`crates/insight/src/connections.rs`). Read from the syntax tree; a call that leads to a definition in the repository is no
connection of its own. Not told of: adapters, tests, scripts, and the places where a program starts.

- Why: 13 of the 89 leaks planted in TypeScript, JavaScript, Rust, Python and Go in the fault tests were not shown by
  `audit --brief`, and 6 of the 10 missed ones opened made their own connection.
- It sees 54 of the 89, 5 of them among those 13. As a note, which needs a second file that connects to the same
  service, it shows 29. So it adds to the word-based check and does not replace it.
- 27 notes on 75 repositories as they are. All but one are about real connections by the author's own reading of the lines (argo-cd's is an HTTP
  client). Whether each is worth changing has not been judged: nocodb's storage plugins may well each want their own.
- The rule was shaped on these same repositories. There is no unseen test yet. (`connections.py`)

### On repositories never used before

Written before looking. Applications with a server in the four languages, by many stars, in no earlier list of this
directory, taken in the order GitHub gives them. Every note of this kind they raise, at most 40, goes to Sonnet judges who
read the code and do not know how the rule works or what is hoped for. **Goes into a release as it is if** at least 90% are true (the lines named make a connection
to that service) and at least 60% are worth acting on or considering. Otherwise it stays out of `model` until it is.

**Result: failed, and taken out.** 60 repositories, 38 notes in 24 of them, eight Sonnet judges (`connections-judged.json`).

| | wanted | got |
|---|---|---|
| every line named makes a connection | 90% | 87% (33 of 38; 135 of 143 lines) |
| worth acting on or considering | 60% | **18%** (7 of 38, none of them "act") |

The facts are mostly right and the advice is not. Several connections to "redis" or "sqlite" are most often different ones: other
files, other accounts, other lifetimes, a script beside a server, a client that must not share a queue. Whether they are the same shows only in
what they are given, and the note did not look at that. What the judges did find worth a thought had one thing in common: the *same* address
and settings read again in each place (maxun, openship, LibreChat). A next try would start there, and needs other repositories than these 60.
The author's reading of 27 notes before this had asked only whether they were true. The code is in commit 968757e.
