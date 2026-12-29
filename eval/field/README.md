# Field test: is `lexis audit` right about code it has never seen?

December 2026. 81 public repositories, pinned in [repos.tsv](repos.tsv). Ten were for finding faults
(`dev`). The others were opened in eight rounds. Before each round the rules were frozen in a commit; lexis then ran **once** on
repositories fetched after that commit. Goals were set beforehand in [PROTOCOL.md](PROTOCOL.md). After a round its repositories
were used for repairs, so only the figures below are from unseen code.

Checkers were Claude Sonnet agents, new for each round, with one brief ([LABEL.md](tools/LABEL.md)), the source and no knowledge of the
rules. They are independent of the rules' author, but they are not the people who own the code.

## Where it stands: rounds 7 and 8

Ten new repositories each, rules frozen before they were fetched, one run, every claim read by checkers who were not told which are hunches.

| | goal | round 7 | round 8 |
|---|---|---|---|
| **stated claims that are false** | ≤ 5% | 2 of 94, **2.1%** (1 to 7) | 9 of 228, **3.9%** (2 to 7) |
| hunches that are false | | 5 of 46, 11% | 4 of 59, 7% |
| all together | | 5.0% | 4.5% |
| stated claims worth acting on | | 53% | 45% |
| planted faults found | ≥ 80% | 182 of 264, 69% | 265 of 288, **92%** |
| harmless edits that change no claim | all | 9 of 10 | 9 of 10 |
| same output twice | all | 10 of 10 | 10 of 10 |
| contexts: better of the two views, strict | ≥ 0.60 | not asked | **0.26** |

In brackets the 95% range. Rounds 7 and 8 together: 11 of 322 stated claims false, 3.4%.

- **Do not read 69% to 92% as progress.** Most of it is easier repositories. On five of round 8 the rules of round 7 find 118 of 138 and those of round 8 126. The planter was also
  repaired between the rounds (`tools/plant8.py`). A hunch counts as found. How much is found depends on the repository: 69% to 92%.
- Seven of the nine false claims of round 8 are `written-twice`: classes with one name and one role in two places (`Create` of categories, `Create` of collections).
- Harmless edits: the cause in wagtail was that a file with nothing but a comment counted and an empty one did not. Repaired after the round; since then all 81 repositories hold still, all of them seen.
- **Contexts fail.** Two readers agree with each other at 0.87 (0.77 strict), lexis with them at 0.26. The areas of round 8 were drawn by a new rule that had gone from 0.27 to 0.46 on 45 seen repositories; on the ten
  unseen it stood at 0.21, as the old one did (0.20). It was taken back. See [LEVELS.md](LEVELS.md). The readers of round 8 worked mostly from names of files, and said so.

Rounds 5 and 6, eight repositories each, every claim read: false 8.9% and 9.1%, worth acting on 46% and 46%, planted 77.3% and 79.1%,
harmless edits 8/8 and 8/8, same output twice. Why they stayed near 9%, and what was changed: [LEVELS.md](LEVELS.md).

Still short of their goals on unseen code: **contexts** (see above; the 0.43 once given for round 6 left out files that were put nowhere, counted it is 0.26) and **altitude**
(0.47 with readers within a repository in round 5, goal 0.60). Altitude was measured once more on 200 unseen files: 0.55 (LEVELS.md).

## Claims in rounds 1 to 4, checked against the source

| | goal | round 1 | round 2 | round 3 | round 4 |
|---|---|---|---|---|---|
| repositories | | 11 | 8 | 8 | 8 |
| claims checked | | 85 | 87 | 88 | 69 |
| false | ≤ 5% | 11% | 15% | 12.5% | **8.7%** |
| worth acting on | ≥ 60% | 28% | 34% | 37.5% | **42%** |
| planted faults found | ≥ 80% | 79.9% | 73% | 81.6% | **80.3%** |
| harmless edits that change no claim | all | 11/11 | 6/8 | 8/8 | 7/8 |
| same output twice | yes | yes | yes | yes | yes |

**In these four rounds the goal for false claims was never met for all kinds together, nor the one for usefulness.** By kind it is clearer:

| kind | checked, all rounds | false | worth acting on | round 4: false of checked |
|---|---|---|---|---|
| entangled | 47 | 2% | 53% | 0 of 14 |
| against-the-grain | 117 | 16% | 39% | 2 of 31 |
| hub | 28 | 0% | 29% | 0 of 4 |
| grab-bag | 9 | 0% | 67% | 0 of 2 |
| written-twice | 78 | 5% | 31% | 1 of 12 |
| copied-directory | 2 | 1 of 2 | 0 | 0 of 1 |
| *many-concerns* | 20 | 35% | 20% | none made |
| *leak* | 15 | 33% | 13% | 2 of 3 |
| *two-in-one* | 5 | 2 of 5 | 1 of 5 | 1 of 1 |
| *same-name-only* | 8 | 0% | 0% | 0 of 1 |

What rests on who uses whom: 3 of 64 false in round 4 (4.7%; with so few, anything from 1% to 13% is possible). What rests on the meaning of words (in italics):
about one in three false, whatever was tried. So those are now shown apart, as hunches. **That split was made after round 4 was read, and because of it.**

True but not worth acting on is mostly: copies kept apart on purpose (services, drivers, API versions), and cycles inside one package that nobody minds.
Nothing in names tells these from the others.

## Links

Against imports read by another program ([links.py](tools/links.py)), Java, C#, Go and PHP, 19 repositories: precision 0.97 to 1.00, share found 0.45 to 1.00.
C# and Go are the low ones: the reference counts files of one namespace, and one plain word is not taken for a link.

## Contexts

Readers drew the contexts of 29 repositories before lexis ran. Agreement with paths visible, as in normal use (1.0 is the same division, 0 is chance):

| | precision of pairs | adjusted Rand index |
|---|---|---|
| round 1, unseen | 0.70 | 0.61 |
| round 2, unseen | 0.65 | 0.55 |
| the rules now, on `dev` / round 1 / round 2 (**seen**) | 0.91 / 0.80 / 0.70 | 0.70 / 0.68 / 0.54 |

- **Good** where directories follow the business: BookStack 0.99, netbox 1.00, killbill 0.97, memos 0.93.
- **Poor** where they follow layers: maybe 0.14, polar and vaultwarden 0.00 when unseen. A context spread over `models/`, `routes/` and `views/` is found only
  when its parts carry one name and enough ties them.
- **With all paths hidden the goal was missed by far**: `check` proposed a division for 5 of 11 and 1 of 8 repositories, at precision 0.46 and 0.25. Names and links
  alone do not give bounded contexts; the directories carry much of it.

## Known to be wrong

- A class of a library with the name of one here, when a directory of the library's name is here too (fineract, thingsboard).
- One topic whose names have two sets of users is called two things (`two-in-one`).
- One direction read the wrong way round, between a Rust library and its Python binding (anki).
- Adding a comment to every file still changes one claim each in polar and vaultwarden.

meilisearch was chosen for round 1 and left out before lexis ran: its `AGENTS.md` asks agents not to work with it.

## Do it again

`tools/plant.py LEXIS REPOS OUT.tsv repo…` plants faults, `tools/sample.py` draws claims to check, `tools/labels.py` says what became of labelled claims,
`tools/contexts.py` compares divisions, `tools/links.py` compares links. They read untrusted code: run them with `python3 -I`, and build nothing in there.
The working log is not published.
