# dev split, post-ecad07a: checks of the proposed arm

| planted | found | false alarms | precision | gone after repair |
|---|---|---|---|---|
| misplaced-file | 22/22 | 0 | 1.00 | 22/22 |
| mixed-concerns | 21/21 | 0 | 1.00 | 21/21 |
| split-context | 0/0 | 4 | 0.00 | 0/0 |
| **all** | 43/43 | 4 | 0.91 | 43/43 |

| | |
|---|---|
| false alarms (review) per 100 documents | 0.06 (4 in 6320) |
| of them about adapters by design | 0 |
| notes (innocent explanation at hand) | 347 |
| review checks introduced by repairs | 0 |
| cases with the same checks after a cosmetic edit | 72/72 |
| place checks when every file is shuffled | 0 |

| family | plants found | false alarms | notes |
|---|---|---|---|
| clean | 0/0 | 0 | 25 |
| layer-first | 0/0 | 0 | 25 |
| shared-kernel | 0/0 | 0 | 21 |
| infra-leak | 21/21 | 0 | 27 |
| misplaced | 22/22 | 0 | 19 |
| single-context | 0/0 | 0 | 0 |
| no-signal | 0/0 | 0 | 0 |
| thin | 0/0 | 0 | 104 |
| blurred | 0/0 | 0 | 26 |
| coreless | 0/0 | 0 | 17 |
| whisper | 0/0 | 0 | 1 |
| grown | 0/0 | 4 | 82 |
