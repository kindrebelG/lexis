# Can lexis point at a design question it cannot answer?

Whether two parts *should* know each other is a decision about the product. Code
does not state it. But some facts in the code are good reasons to ask. Two are
tried here. Written before either was built.

1. **State changed from another folder.** A value kept at the top of a file is
   written to by code in another folder and read by code in a third, or at home.
   No import shows that the writer steers the reader.
2. **A thin link between two neighbours.** Two parts rest on the same third part,
   and only a few imports join them to each other.

## What counts as working

- Both faults in a video editor where a person noticed them from the picture are
  reported: a selection handed over through a shared object, and the thin link
  between the screen and the agents' commands. The tool must not be told of them.
- **State:** on 12 repositories known for good design, at least 8 in 10 reports,
  read by hand, are what they say: written from elsewhere, read by someone else.
  At most 3 reports per repository in the middle of the 12. Whether a report is
  harmful is not judged by lexis, and is reported here separately.
- **Thin link:** at most 2 questions per repository in the middle of the 12, and
  at least half of them worth asking when read by hand. Otherwise it is left out.
- **Agents:** given the report and the code, and not told what is expected, they
  answer "meant" or "not meant" with a reason that fits the code: for the two
  faults, and for harmless cases as well. An agent that calls everything a fault
  has not answered anything.

## Before the agents: what the reports looked like

State changed from another folder, only by writing to it directly:

| Repositories | Reports | Silent |
|---|---|---|
| 12 known for good design | 0 | 12 |
| 47 others, seen only after the rule was made; three kinds of mistake were then taken out | 16 | 39 |

All 16 are what they say. Most are settings handed over once at the start. A
change through a method (`list.push`, `db.insert`) is not reported: tried, and
nearly all of it was stores with a proper way to change them. So a value filled
only that way is missed.

**Thin link: left out.** On the 12 it asked 2 questions in the middle, within the
mark, but read by hand hardly any was worth asking: tests using an adapter, an
example using a library. It missed its mark.

## The agents, as planned

Sonnet, each alone, reading only.

1. **Noticing.** 8 agents get the video editor and one task: the five design
   questions about how its top-level parts depend on each other that matter most.
   4 may run `lexis model`, 4 are not told of it. Counted: how many bring up that
   the screen steers the agents' commands through a shared object.
2. **Answering.** 3 agents get the same four reports each, and say "meant" or
   "not meant" with a reason. Expected, written before they ran: the selection in
   the video editor is not meant. A default configuration manager, a function for
   the system's languages, and the base class of background tasks, each set once
   as the program starts, are meant.

It works if at least 3 of 4 with lexis bring it up, and at least 10 of the 12
answers are as expected with the video editor's right at least twice.

## What the agents did

**Noticing: 4 of 4 with lexis, 3 of 4 without.** The mark was 3 of 4 with it, so
it passes. But most agents found the shared object unaided, and four runs a side
cannot show a difference this small. This does not show that lexis helps an agent
notice. The repository is small enough to read much of in five minutes; a large
one was not tried.

**Answering: 12 of 12 as expected**, the video editor's right 3 times of 3, and
no harmless case called a fault. Limits: the cases were picked by the author from
clear ones, only one of the four was a fault, and there was no group answering
without the report.

Asked openly instead of case by case, 5 of the 7 that raised the shared object
opened by saying it was deliberate, because a comment in the code says so, and
then described why it would mislead. "Meant" and "a good idea" are separate
questions, and the wording of the note asks only the first.

After the selection was moved into what the editor offers, the report was gone.

# Again, larger

The first round was too small and too easy to show a difference. Written before
any agent of this round ran.

**Planted.** Eight open-source repositories of 1,300 to 7,300 source files, on
which lexis reported no such state. In each, one argument was turned into shared
state that the caller sets just before the call. Behaviour stays the same. Tests
that call it were adjusted and the git history left out. Six are written to directly,
which lexis can see. Two are changed through a method (`Map.set`, `atomic.Store`),
which it cannot.

**Changed first.** Looking at the output before the agents, four of the six stood
below the twenty findings shown, because one common kind filled the list. Findings
now take turns by kind. That was done knowing these plants, so where they stand
in the list is not evidence of anything.

**Noticing: 32 Sonnet agents**, two with and two without lexis on each repository,
otherwise with the same words. Asked for up to five places where one part of the
code steers another in a way that imports and signatures do not show. This asks
for the kind of fault planted, so it says nothing about noticing unasked. Found
means an answer names the planted state, checked by script.

- It helps if, of the 12 runs on each side with a fault lexis can see, at least 9
  with lexis find it and at least 4 more than without.
- On the two it cannot see, 4 runs a side: does having lexis keep an agent from
  looking further? It does harm if it finds 2 or more fewer.
- Tokens and time are reported either way.

**Judging: 12 Sonnet agents**, twelve cases each: the six planted ones (not meant)
and six found in real repositories, set once as the program starts (meant). Half
the agents get lexis's sentence with who writes and who reads; half only the name
and place of the state. It holds if those with the sentence are right in at least
8 of 10 verdicts, and in at least 7 of 10 of either sort.

## What the larger round showed

**Noticing.** All 16 agents given lexis ran it.

| Planted state named in the answer | With lexis | Without |
|---|---|---|
| Six repositories where lexis can see it | **9 of 12** | **0 of 12** |
| Two where it cannot | 0 of 4 | 0 of 4 |

The mark was 9, and 4 more than without: met, the first of them exactly. The
chance of a gap this wide by luck, treating runs as independent, is about 1 in
6,000; two runs share each repository, so the real figure is weaker.

- In the 3 runs that missed, the agent had been shown the line and left it out for
  places it ranked as more troubling. In two of them that may well be right: the
  repository has worse ones.
- Agents without lexis were not idle. They named environment variables, caches and
  annotations, many of which may be real faults. Those were not checked. What they
  did not find is the small one that leaves no trace in names.
- On the two faults lexis cannot see, nobody found anything, so whether it keeps
  agents from looking cannot be told. It does mean that lexis finding nothing is
  no reason for comfort.
- New tokens per agent were about the same: 56,000 with, 58,000 without (median).
  With cached reads counted, those with lexis used more: 425,000 against 336,000.
- They worked for about a minute, not the five suggested: 57 seconds with, 48
  without (median). More time might have found more, on either side.

**Judging.** By the answers written down beforehand, 71 of 72 with lexis's
sentence and 71 of 72 with only the name and place. The mark is met, and the
sentence made no difference: once pointed at the state, agents read the code and
see for themselves. What lexis adds is the pointing.

**One of the twelve labels was wrong.** A storage driver in Harbor was labelled as
set once at the start. It is set again on every request, and its only reader is the
next line. The two agents marked wrong had noticed exactly that. The other ten called
it meant. With that label turned round, each half scores 67 of 72.

**What this does not show.** The agents were asked for this kind of fault, the
faults were planted by the author of the check, and the order of findings was
changed after seeing where they stood. It shows that lexis leads an agent to a
hidden channel it would not find by reading a large repository for about a minute.
It does not show that agents write better code with it.
