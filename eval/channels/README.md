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
