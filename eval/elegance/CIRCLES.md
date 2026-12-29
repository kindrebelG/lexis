# Are circular links a smell? (29 December 2026)

Sixteen circular links drawn at random from the largest unit of each of nine repositories, read at both ends by Sonnet agents; 35 of
the 144 read again by a second one, whose corrections are used here (all 35 upheld as to whether the link is real, 33 of 35 causes,
31 of 35 harms). Raw answers: `circles.json`.

| | files in circles | real links | no harm | minor | shown harm |
|---|---|---|---|---|---|
| moody-alpha | 82% | 16 | 2 | 14 | 0 |
| Bevy ECS | 77% | 15 | 14 | 1 | 0 |
| Go database/sql | 75% | 16 | 15 | 1 | 0 |
| vibeOS | 73% | 16 | 11 | 5 | 0 |
| Go text/template | 66% | 16 | 16 | 0 | 0 |
| Salsa | 64% | 16 | 12 | 4 | 0 |
| rustls | 60% | 16 | 9 | 7 | 0 |
| barrierkit | 50% | 16 | 7 | 9 | 0 |
| Trio | 26% | 16 | 14 | 2 | 0 |

- The share of files in circles says little about harm: Bevy and moody-alpha are alike in the first and opposite in the second.
- No circle in the 16 repositories on the demo site crosses a crate, a Go package or a Verilog module.
- Harmless: one idea in several files, parent and child, tests. Worth fixing: a lower part names a higher one, so it cannot be used or
  tested alone, often for a small constant or type that could move down.
- The first reader was harder on moody-alpha than on admired projects for the same pattern; the second one said so.
- Outside studies tie circles to more defects also when size is accounted for (Sosa, Mihm, Browning 2013: 58% more, 17 Java
  applications), but observe only, and none is about Rust.

Sixteen links each is a small sample, "harm" is a reading of code and not a measurement, and test code inside Rust files is counted.
