# recheck split, final: checks of the proposed arm

| planted | found | false alarms | precision | gone after repair |
|---|---|---|---|---|
| misplaced-file | 21/21 | 0 | 1.00 | 21/21 |
| mixed-concerns | 21/21 | 1 | 0.95 | 21/21 |
| mixed-directory | 5/6 | 0 | 1.00 | 5/5 |
| split-context | 5/6 | 5 | 0.50 | 5/5 |
| **all** | 52/54 | 6 | 0.90 | 52/52 |

| | |
|---|---|
| false alarms (review) per 100 documents | 0.17 (6 in 3533) |
| of them about adapters by design | 0 |
| notes (innocent explanation at hand) | 131 |
| review checks introduced by repairs | 0 |
| cases with the same checks after a cosmetic edit | 48/48 |
| place checks when every file is shuffled | 0 |

| family | plants found | false alarms | notes |
|---|---|---|---|
| one-giant | 0/0 | 0 | 8 |
| path-echo | 0/0 | 0 | 16 |
| twins-in-crowd | 0/0 | 5 | 26 |
| boilerplate | 0/0 | 1 | 0 |
| quiet-single | 0/0 | 0 | 2 |
| messy | 42/42 | 0 | 48 |
| uneven-merge | 5/6 | 0 | 20 |
| three-way-split | 5/6 | 0 | 11 |
