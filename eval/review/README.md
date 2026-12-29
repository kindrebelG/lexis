# What `lexis review` says about ordinary changes

Real commits of ten repositories lexis had not seen (`pins.txt`), drawn at random among those that touch 1 to 60 files of code (`run.py`). Each commit is held against the one before it.

| | first hundred | second hundred |
|---|---|---|
| build | `d72db4b` | the one after it |
| commits with no finding | 72 | 92 |
| findings | 65 | 12 |
| worth a look, by one reading | about 17 | 7 or 8 |

The first hundred were read and four kinds of noise removed: migrations, lists of settings, types in the same directory or alike in everybody's words only, and names that merely contain `persist` or `database`. The second hundred are other commits of the same repositories, not looked at before. The cleaning costs 6 of the 257 planted changes found before (251 of 299).

One reader, who also wrote the tool. What the 92 silent commits may hide was not looked at.
