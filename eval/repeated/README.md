# Is a step that is taken by hand everywhere worth a name?

Most notes of `lexis model` were judged before (`../notes`: 56 of 58 true as stated). Two kinds were not: *one step taken by hand
everywhere*, added later, and *one decision in many places*, of which there were only three. Since 0.5.0 both are in `lexis audit` too.

**Written before the run (28 December 2026).** A first version of this page, committed minutes earlier, said that nothing had been measured. That
was wrong, and it was changed before any judge ran. Build 0.5.0 (`3ba2d1b`), frozen. From the 25 strongest notes on each of five repositories that no
rule about notes has seen (bevy, nushell, payload, turborepo, ruff, at the commits of `../twins`), the first ten of these two kinds. One Sonnet per
repository opens the places and answers for each note:

- **true**: do the named places take the same step or make the same decision?
- **worth**: owning this code, would you do something about it (`act`), perhaps (`consider`), or is it noise (`no`)?

Pass, as in `../notes`: at least 90% true, at least half `act` or `consider`, at least one in five `act`. I check ten answers, drawn by
seed 1, before reporting. If it fails, steps go below all other kinds, in `model` and in `audit`.

## Result: failed on truth

| | wanted | got |
|---|---|---|
| true as stated | 90% | **79%** (27 of 34; the other 7 partly, none false) |
| `act` or `consider` | 50% | 53% (18) |
| `act` | 20% | 21% (7) |

By repository, worth a thought: bevy 2 of 3, nushell 7 of 10, payload 0 of 1, ruff 3 of 10, turborepo 6 of 10. I agree with the ten answers I
checked. The single verdicts are not published.

- **Worth it** were mostly several actions in a row that belong together: read a file and wrap its error, write `package.json` unless it is a dry
  run and then empty `node_modules`, call a fix unsafe when it would delete comments.
- **Noise** was mostly a guard that asks something with a name already (`if is_stub()`), and one constructor filled in with other values.

As written beforehand, steps now stand below all other kinds, in `model` and in `audit`. Leaving out those two shapes of noise is the obvious next
try; it needs other repositories than these five to be tested on.

## Second round: without the two shapes of noise

Two rules were added (`only_asks`, `only_fills` in `crates/insight/src/steps.rs`): an early exit that only asks something with a name already is no
step, and neither is a constructor filled with nothing but its own fields. Of the 34 notes above they keep 18, 15 of them worth a thought; three worth
one go too. That is what they were made on and proves nothing.

**Written before the repositories were downloaded.** uv (Rust), tldraw and documenso (TypeScript), caddy (Go): in no earlier test of this directory as a
repository to read. The first ten steps of each (fewer if there are fewer), the same question, the same marks: 90% true, half `act` or `consider`,
one in five `act`; a Sonnet per repository; I check ten. **If it passes**, steps go back among the other kinds by weight. If not, they stay last.

*Corrected after the draw and before the judges answered:* documenso had been in the field test (`../field`: contexts and planted faults), though not for
anything about steps, so "in no earlier test" is wrong for it. It stays, since taking it out after seeing its notes would be choosing. Commits: uv 26bb5c7,
tldraw 4ef85f2, documenso 1af8027, caddy 5d7ae8c. Drawn: 7, 8, 10 and 10 notes.

### Result: failed on truth again

| | wanted | round one | round two |
|---|---|---|---|
| true as stated | 90% | 79% (27 of 34) | **77%** (27 of 35; the other 8 partly) |
| `act` or `consider` | 50% | 53% | 57% (20) |
| `act` | 20% | 21% | 26% (9) |

Worth a thought: uv 6 of 7, tldraw 7 of 8, caddy 4 of 10, documenso 3 of 10. I agree with the ten answers I checked (`verdicts-2.json`). Steps stay last.

What was left of the noise had one shape: ask one thing, and fail when it is not so (`if (!order) throw new AppError(NOT_FOUND)`, `if !d.NextArg() { return
d.ArgErr() }`). It is left out now as well. Of all 69 judged notes 39 remain: 87% of them true and **79% worth a thought**, against 78% and 55% of the 69. Seven of
the 38 that were worth one are gone too. The rule was made on these notes, so the numbers will be lower elsewhere, and there was no third round.
