# Does it help to get work done?

The clarity tests asked for the best change to make, and lexis led to no better ones.
This asks something else: given a change to make, does `lexis about` help to make it
completely, sooner and with less reading?

**Tasks.** Real commits. From each of six repositories, three vibe-coded and three well
crafted, three TypeScript and three Rust, the newest commit that touches 5 to 15 source
files without tests, at least 70% of them existing ones, in 40 to 400 lines, and is not
upkeep by its own title (`eval/tasks/pick.py`). moody-alpha publishes no history; vibeOS
takes its place. An agent that sees the commit writes the request as an issue, naming no
file or function. The working agents get the tree as it was before, without history.

**Runs.** One with and one without lexis per task, told to be done in five minutes.
Nothing is run or built.

**Scores.** Two readers per pair, in both orders, see the real commit and both attempts,
not who had what: a mark from 0 to 10 for doing what was asked correctly and completely,
and what was missed. Counted besides: the share of the real commit's source files that
the attempt also touches, output tokens, input read, and time.

## First test: Sonnet 5.6, medium effort

Written down before it ran. It helps if one of these holds:

- the mean mark is at least 0.5 higher, more pairs are won than lost, and the share of files is not lower;
- the mean mark is no more than 0.3 lower, and output tokens and time are each at least 15% lower.

Six pairs can only show a large effect. If it is met, a round on other tasks confirms it,
with Opus too. If not, no Opus round.

**Missed, on both.**

| Mean of six | with | without |
|---|---|---|
| pairs won (2 drawn) | 1 | 3 |
| mark | 8.25 | 8.62 |
| share of the real commit's files | 75% | 68% |
| output tokens | 14,300 | 13,800 |
| seconds | 97 | 89 |

Six pairs prove little either way, but nothing here points to a gain: a request that says
what to do gives an agent the words to search for, and searching text is already quick.
No agent opened the real commit or the history; none without lexis used it. No Opus round,
as the rules say.
