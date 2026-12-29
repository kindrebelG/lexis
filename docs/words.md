# The word-based views

`lexis PATH`, `audit` and `check` read names as plain text, in any language, without a parser. Where there is a syntax tree
(TypeScript, JavaScript, Rust, Python, Go), `lexis PATH` and `audit` take from it who uses whom and what is written out in many
places. `model`, `about`, `parts`, `fitness` and `conflicts` read syntax trees only.

In the details, a file's or directory's *altitude* is how near its names are to the business, 0 to 100. Read it for
directories: on unseen files it agrees with readers at a rank correlation of only 0.51. *Contexts* are the division of the tree that
keeps most links and shared words together, and *areas* are what files are named for, wherever they lie.

Options: `--depth`, `--rows` (terminal tree), `--tests` (include tests and
fixtures, excluded by default), `--resolution` (more/fewer contexts),
`--gpu on|off|auto`, `--dict FILE`.

## Where boundaries do not hold

`lexis audit` prints the order directories really stand in and a short list of claims,
each with the lines it rests on and one thing to do. The HTML report has the same under
**Boundaries**.

```text
ENTANGLED  directories that use each other both ways (1)

  apps/admin/src/core/ and apps/admin/src/infra/
    use each other: 8 links from apps/admin/src/infra/ to apps/admin/src/core/, 6 back
    · apps/admin/src/core/events/EventsModule.ts:4 uses `StorageProvider` of apps/admin/src/infra/storage.ts, as do 5 other files of apps/admin/src/core/
    → Only types are taken from apps/admin/src/infra/storage.ts. Declare them in apps/admin/src/core/, where they are needed, and the direction is settled.
```

| claim | made when |
|---|---|
| `grab-bag` | a long file whose functions and classes fall into groups that do not use each other |
| `many-concerns` ? | a business file also *does* three or more unrelated machine matters (storage, security, network…). One is an adapter's job |
| `leak` ? | one file of a business directory deals with storage, security or the cloud itself, by name or by bringing in a library for it, and almost no business file beside it does |
| `hub` | a directory goes both ways with four or more of those beside it, and with at least half of all it deals with; replaces the pairs it is part of |
| `against-the-grain` | directory A uses B at least five times as often as B uses A, and B does |
| `entangled` | two directories use each other, four times or more each way |
| `two-in-one` ? | a file holds sets of names about different things, each used by one place only |
| `copied-directory` | directories share three or more files of the same name whose names agree to 80%; said once, instead of once for every type in them |
| `written-twice` | one type is declared in several directories with the same names inside; says how they differ |

**? marks hunches.** They go by what words mean. So is any claim that rests on a single name in common. Hunches are listed apart, after the claims.

**How often is it right?** Each time the rules were frozen, then run once on public repositories they had
never seen; readers (language models, not the owners of the code) checked the claims against the source. In the
last two of eight rounds (20 repositories) 11 of 322 stated claims were false (3.4%), and about half were found
worth acting on; the rest were true, but by design or too small to matter. Of 105 hunches 9 were false.
**It does not find everything:** on 20 damaged copies of repositories it had never seen, one screen of `--brief` held 68 of 100 planted faults. Database leaks are the weakest: about half are missed.

**Does it help an agent?** Yes. Asked to list every breach in those copies, a small model (Haiku 5.5) found 58.5 of the 100 with lexis and 37.5 without (95% interval of the difference: 7 to 33), with
half the output tokens. Its other findings were as good: 57 in 100 were real breaches on either side. It helped most with coupling, not at all with copied types.
A larger one (Sonnet) found 80 with and 63 without (9 to 24), but saved no tokens, and its other findings were real breaches a little less often (62% against 70%).
For the strongest tried (Opus at low effort) it was 85 and 75, which is not a clear lead (−2 to 23), and about the same work: the better the model, the less lexis adds.
Against a clock of two minutes, on ten fresh repositories with 99 faults, Sonnet found 43 with and 23 without (11 to 28 more), Opus 50 and 46.5 (not clear). Two runs with lexis agree far more often on what is wrong: 84% against 33% for Sonnet, 81% against 56% for Opus.
A second time, with a better build and ten more repositories, it was 41.5 and 25 of 100 for Sonnet (clear), and 47.5 and 46.5 for Opus: **no gain for Opus**. It takes what lexis shows and stops looking for the rest.
A third time, faster and showing more, it was 48.5 and 24.5 for Sonnet (clear), and 55.5 and 50.5 for Opus (not clear), whose other findings were real breaches less often with lexis (42% against 51%).
Over all three, Opus is ahead with lexis after 30 seconds (11 of 100 faults, 4.5 to 17.5) and no longer clearly after two minutes (3, −4 to 10.5).
With one minute in all, thinking included, it is 43.5 and 20 for Sonnet (clear); Opus has 37.5 and 12 after 30 seconds (clear) and 46 and 40 at the end (not clear).
The rule was written down before the run; earlier, less clear rounds are there too: [eval/duel](../eval/duel/README.md).
**Contexts and areas are a hint, not a map:** on unseen code the better of the two agreed poorly with what readers
drew (0.26, where 1 is the same division and 0 is chance; two readers reach 0.77 with each other).
All rounds, and what failed: [eval/field](../eval/field/README.md).

**No parser, no import rules.** A name declared in one file and mentioned in another is a
use. Whether a language brings names in by import, and whether its imports point at files,
is learnt from the repository itself. What a repository is *about* is read from its type
names: the word that leads `EntityId`, `EntityStore` and `EntityQuery` is a subject there,
whatever it is elsewhere.

**Optional: exact links.** A tool that knows a language can add what it knows:
`lexis audit PATH --links FILE`, one `user<TAB>used<TAB>line<TAB>names` per line. On seven
TypeScript repositories the compiler's links left all 36 claims standing and added 2
(measured on private repositories, so the details are not here).

**What it cannot see**: default exports used under another name, names a build generates,
calls through strings or injection. No claim means nothing was found, not that all is well.

## Checking an unfamiliar repository

`lexis check` reads, needs no setup and changes nothing. It finds groups of files
that share business words **without looking at paths, names, comments, strings or
imports**, keeps a boundary only when it beats the same words dealt out at random,
and only then compares the groups with the directories. Try it on a made-up school
with two planted problems:

```sh
cargo run --release --example study -- emit messy-s-1 demo
lexis check demo/scan
```

```text
3 candidate contexts (weakest confidence: strong)
  separation 0.72 (chance 0.31) · closure 1.00 (chance 0.43) · 100% of files comparable

  C3  exam · certify · grade   [strong, 5 files]
      does     certify appeal, grade exam, resit exam, get rubric   (by function names, …)
      lives in src/grading/ 4/4, src/timetable/ 1/6
      but      shares usual words with other contexts: `teacher` (C1, C2), `pupil` (C1, C2)

TO REVIEW (2)
  100  misplaced-file [strong]  src/timetable/mark_model.rs
       speaks like exam · certify · grade, but lives in src/timetable/ with timetable · plan · classroom
       + speaks of `appeal`, `moderate`, `rubric`, `certify` (exam · certify · grade), weight 25
       + `certify_appeal` src/timetable/mark_model.rs:5
       - looked for words that set timetable · plan · classroom apart and found none
       ? It is kept next to its only caller on purpose; lexis does not see calls.
       do     Move it to src/grading/, or rename its concepts to the words of src/timetable/.
       unless List its callers and what it calls: if most are in src/timetable/, leave it.
```

(shortened). `+` speaks for a check, `-` against it, `?` is an innocent explanation.
Do the *unless* step first. If the check survives it, change the code and ask again:

```sh
lexis check demo/scan --json > before.json
mv demo/scan/src/timetable/mark_model.rs demo/scan/src/grading/
lexis compare before.json demo/scan
```

```text
  directories agree with contexts: 0.79 → 1.00
  resolved (1)
    review  misplaced-file-f8d2f9c6
  moved: src/timetable/mark_model.rs → src/grading/mark_model.rs
```

Keep snapshots only as long as the version of lexis: when a later one reads the same code
differently, `compare` gives a caution, and both snapshots should be made again.

| | |
|---|---|
| `lexis check PATH` | report for people |
| `… --html FILE` | the same with every file and word, as one page to read offline; `FILE` must be new |
| `… --json` | the whole evidence, schema `lexis.evidence/1`: same source, same bytes |
| `… --view overview\|contexts\|mismatches`, `… --detail C2` | bounded parts (`--limit`, `--offset`) |
| `lexis compare BEFORE AFTER` | directories or snapshots: resolved, introduced, reassessed, moved, regrouped, file by file |
| `lexis packet PATH --key FILE` | anonymous words, to ask a reader what the code is for without showing it; the key goes to a new file outside `PATH` |

**What is read.** Only files inside `PATH`: links that lead out are not followed, and of
all ignore files only those inside `PATH` count. `check` skips a file whose first *comment*
says it is generated, and minified code. Its reading is tolerant: it takes every format
`scan` knows, and in Rust raw strings, nested comments and Java text blocks some text can
still pass for code. That is fine for grouping files; it is not for a packet. Imports are recognised by their words, not
parsed: names written out in full (`app.billing.Ledger x`) and a module used under its own
name or renamed (`new Ledger()`, `use a::Ledger as Book`) are still read, and code inside
template strings is not.

**What it cannot do.** It sees words, not calls, dependencies or intent. Two contexts
with the same words look like one; near-copied files look like a context; a context
with most of the files is hard to see. When words do not settle it, it says so and
proposes nothing, which on small repositories is often. Measured on synthetic
services only, and with the version of that time: [eval/study](../eval/study/README.md) has the numbers,
failures included, and [what the vocabulary has changed since](../eval/study/POST-STUDY.md).
Treat it as advice, not as a gate.

### Showing words without showing code

`lexis packet PATH > packet.json` is for a reader who must not see the source. It is
made from the *code* of files in five languages, and leaves out whatever it cannot place:

| | |
|---|---|
| used | Python `.py .pyi`, TypeScript `.ts .mts .cts`, JavaScript `.js .mjs .cjs`, Go, Rust, Java |
| never used | everything else, also when `check` reads it: TSX, JSX, Vue, HTML and other markup, shell, SQL, YAML, TOML, C#, Ruby, PHP, … |
| left out as a whole | files with JSX in `.js`, markup in Rust macros, unclosed strings, merge conflicts, escapes that stand for quotes, a `/` after `}` or `x++`, f-strings with comments or escapes inside a field, minified code |
| blanked | comments, strings, characters, patterns, templates **with the code in their holes**, imports |

With `--key FILE` the key lists every file left out and why; the packet and its errors never
do. If nothing is left, there is no packet. Two things it cannot promise:

- **Identifiers can be sensitive.** A class called after a customer or a secret project is
  an identifier. Read a packet before you hand it on.
- It is a lexer, not a compiler. Words written as bare tokens inside a macro of your own
  (`note! { Dear Customer }`) are tokens to it, and so are module names in the forms listed above.

### From an agent (MCP)

`lexis mcp --evidence --root DIR` serves the same views over stdio, read-only and only inside
`DIR`: `overview`, `contexts`, `detail`, `mismatches`, `compare`. A tool returns what
the command line prints with `--view …`, `--detail …` or `compare --json`. Answers are
bounded: at most 100 items per list, 400 characters per text and 200,000 bytes in all, also
for a single item; `more` and `shortened` say what was left out. The bytes are those of the
answer as compact JSON. The command line prints it indented, and MCP sends it twice, as
`structuredContent` and again as text for older clients, so a message can be up to three
times as large.

```json
{ "mcpServers": { "lexis": { "command": "lexis", "args": ["mcp", "--evidence", "--root", "/path/to/repos"] } } }
```

It speaks the protocol revisions with an `initialize` handshake (2024-11-05 to
2025-11-25); clients of 2026-07-28 connect if they fall back to it. No model is
involved: lexis computes evidence, and what an agent concludes from it is the agent's.

## Teaching it your vocabulary

Put a `.lexis.dict` at the repo root:

```ini
[domain]        # words that are business here, whatever the default says
session ledger

[payments]      # a new technical category
stripe adyen

[abbrev]        # expansions
cust customer
```

## Telling it your contexts

lexis cannot find the bounded contexts of code laid out by layers. Name them, one a line with a few words
on each, in `.lexis.contexts` at the root (or `--contexts FILE`), and it says where their files lie and which takes from which:

```
billing: invoices, payments, refunds
shipping: parcels, carriers, tracking
```

Optional and deterministic, with no language rules. On ten repositories kept out of the tuning it put 73% of the files where the
one who wrote the lines had put them (59% to 85%). Look before you move a file.
