# Does lexis lead to clearer code?

Finding planted faults says nothing about whether code gets better. Here agents
change real code, and others judge the change.

**Task.** One agent per copy of a repository: make the single change to the
structure of the code that most helps whoever has to change it next, keep its
behaviour, and carry it through. Same words for both sides; one side is also
told that `lexis model` exists and how to run it.

**Measured.** Output tokens and time from the transcript, and quality: two
readers per pair see both changes as diffs, not which side had lexis, in
opposite orders. They say which leaves the code easier to change, whether
behaviour is kept, and give each a mark from 0 to 10.

## Pilot

Written down before it ran. Four repositories (authentik, nocodb, plane,
hatchet), Sonnet 5.6 at medium effort, one run a side. It is there to find out
whether the task and the readers work, not who wins: no conclusion will be
drawn from its score. It is sound when every agent delivers a change that can be
read as a diff, no agent without lexis uses it, and the two readers of a pair
agree on the better one in at least three of four pairs.

**Sound:** eight changes delivered, none without lexis used it, readers agreed on
four of four, and found behaviour kept in all.

**And a warning, though four pairs decide nothing: all four went to the side
without lexis.** Mean mark 5.2 with, 6.6 without; 41 s and 5,400 output tokens
with, 55 s and 7,700 without. With the list, agents chose from it and stopped
sooner. What they chose was right but small. What the others found was not on
the list: a directory of permissions that exists twice (plane), a security
default set by hand in twelve files (authentik), one rule about relations spread
over nineteen (nocodb), a record put together the same way three times (hatchet).
These four repositories are used for tuning from here on.

## First test

Written down before it ran, with the build frozen. Since the pilot, `lexis model`
also looks for steps taken by hand in many places and directories kept twice,
shows the line of code behind each, and ends by saying that what matters most
may not be on its list.

Eight repositories no rule was tuned on: twenty, mattermost, superset,
openproject, joplin, appwrite, kestra, AdGuardHome. One run a side, two readers
a pair, all else as in the pilot. A pair goes to a side when both readers prefer
it, or one does and the other finds them equal; else it is a draw.

lexis helps clarity when it wins at least three more pairs than it loses, and
its mean mark is not lower. It saves work when output tokens are at least 15%
lower. If quality is level (within one pair and half a mark) and work is saved,
that will be called cheaper, not better. Anything else is a miss.

**Met, at the mark and no further.** Won 5 (twenty, mattermost, superset, appwrite,
kestra), lost 2 (openproject, AdGuardHome), drew 1 (joplin).

| Mean of eight | with | without |
|---|---|---|
| mark, 0 to 10 | 5.0 | 4.1 |
| output tokens | 6,900 (18% less) | 8,400 |
| seconds | 55 | 64 |

Readers agreed on seven of eight. What tempers it: five to two happens by chance
nearly half the time; the appwrite win is owed to PHP that no longer parses on
the other side (checked), and without that pair the marks are 4.9 and 4.6; lexis
reads no PHP or Ruby, and openproject, mostly Ruby, is one of the two it lost. The
readers, too, are models. One run a side says nothing about how steady this is.

## Second test: Opus

Written down before it ran. The same eight repositories in fresh copies (no rule
has been tuned on them), the same frozen build, words, readers and mark. Only
the agents differ: Opus 5.6 at low effort, as in the earlier rounds with Opus.

This test with Opus is put off for the one below, which says more.

## Third test: a spectrum

Written down before it ran. Two ends: repositories whose own authors tag them as
vibe-coded or written by AI, and long-lived ones known for their design. From 18
and 12 downloaded (axum and hyper left out: their guides restrict AI), the three
largest in TypeScript and the three largest in Rust at each end, by a rule and not
by what lexis finds in them, though those counts had been seen. The build is the
frozen one of the first test. Pins in `spectrum-pins.tsv`.

Sonnet 5.6 at medium effort, one run a side, two readers a pair. Readers also mark
the design of the repository as it was, from 0 to 10, to see whether the two ends
are two ends. They can recognise a famous name, which may flatter it.

- The ends are real when the mean design marks lie at least 1.5 apart.
- lexis helps where code is weak when, of the six vibe-coded pairs, it wins at
  least three more than it loses and its mean mark is higher.
- lexis helps over the whole when it wins at least four more of twelve than it loses.
- It does no harm to good code when it loses no more of the six others than it wins.

**Missed, on every count.**

| | pairs won, lost, drawn | mark with / without | output tokens | seconds |
|---|---|---|---|---|
| vibe-coded, 6 | 2, 4, 0 | 4.2 / 5.3 | 7,400 / 8,100 | 53 / 57 |
| well crafted, 6 | 2, 3, 1 | 5.2 / 4.5 | 7,800 / 8,400 | 55 / 59 |
| all 12 | 4, 7, 1 | 4.7 / 4.9 | 7,600 / 8,300 | 54 / 58 |

- Where code is weak lexis lost, four to two. Over the whole it lost, seven to four.
- The rule on harm is missed by one pair, though the mean mark there is higher:
  one change without lexis was judged broken (rust-analyzer).
- The ends are less apart than their labels: 5.6 and 6.8 for design, 1.2 and not
  1.5. vibeOS was marked 8, excalidraw 5. "Vibe-coded" is no measure of design.

**All 24 pairs so far** (the pilot's four included, though rules were tuned on them
after): won 9, lost 13, drawn 2; marks 4.90 and 4.92; 15% fewer output tokens and
12% less time with lexis. So: **no better, somewhat cheaper.** The first test's win
did not repeat.

Why, from reading the pairs lost: a list of things repeated leads to a name for a
small check (`ensure_handle_room`, `isRelativeBaseUrl`, `authorOf`). Agents without
it found concepts with a life of their own that are spread out and written a little
differently each time: a trash with move, restore, expire and purge (kerncms), a file
written aside and renamed (vibeOS), which entries a walk skips (ripgrep), telling
language servers about a moved file (helix). Exact repetition is the easy part, and
Sonnet finds it alone.
