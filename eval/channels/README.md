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
