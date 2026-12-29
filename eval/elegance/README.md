# Can a picture show that a system is well made?

Written before any drawing was made.

Four drawings are designed independently, on six repositories only: ripgrep, trpc and lexis; moody-alpha, violet and litescope.
Then each is drawn, unchanged, for repositories its designer did not see: ten pairs out of the other 10 well-known and 15 vibe-coded
ones in `spectrum`, each well-known one with the vibe-coded one nearest to it in number of nodes, each used at most once. No names or
labels are in the pictures, the order in a pair is random, and the judges are not told which kinds of repository there are.
Two Sonnet judges per drawing say for each pair which system looks better organised.

- **Tells them apart**: right in at least 70% of 20 answers. 50% is chance. The four drawings are four tries, so one that just reaches
  70% is weak evidence (14 of 20 or better happens by chance in 6% of cases for one try), and the two judges are not independent.
- **Chosen for the page**: what I find clearest and best looking among them, said to be a matter of taste. A drawing that does not
  tell the kinds apart may still go into the page, but the page then says that it is a picture and not a grade.

"Vibe-coded" is a poor stand-in for badly designed: earlier judges rated one of these repositories above a well-known one.

## Result (29 December 2026)

| drawing | right, of 20 | judges' beauty | judges' clarity |
|---|---|---|---|
| bundled strands (`bundle`) | 14 | 8, 8 | 6, 5 |
| growth (`growth`) | 11 | 7, 7 | 5, 5 |
| circuit board (`board`) | 10 | 6, 6 | 4, 5 |
| woven matrix (`weave`) | 7 | 7, 7 | 6, 6 |

Only the bundled strands reach the mark, and just: one try in four doing so is close to what luck gives. The other three do no
better than chance. No drawing got rust-analyzer against vibeOS right even once in eight answers. The judges went mostly by how much
colour said "runs back", in all four. So none of these pictures is a grade. The circuit board and the strands go into the page all the same: the
strands because they did best and were found the most beautiful, the board as a matter of taste, because one can follow a direction in it.

## Second round: understood without a legend

The strands were found unclear. Rule written before the drawings: a fresh Sonnet reader sees each of three labelled pictures
(ripgrep, Bevy ECS, moody-alpha) with no legend and no hint beyond "a drawing of a software project", and answers five questions: what the shapes
are, what the connections mean and which way they go, which part the rest is built on, where a problem is if there is one, and what
they would tell a colleague. Each is marked right, half or wrong against the data. **Clear** means at least 11 of 15. One reader is
little evidence; the author's own eye decides.

## One count for every view (decided 29 December 2026)

The circuit drawing counted 7.0% of moody-alpha's uses as running back, the map 217 of 37,252. Both were right for their own grouping
(files and folders mixed, against folders), which nobody could know. Decided: one engine says it, and every view shows that.
So circles are to be found once, in `crates/insight`, and written into the page's data; no drawing finds its own.
