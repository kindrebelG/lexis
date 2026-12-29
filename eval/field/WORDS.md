# Rate words that occur in the names of programs

`words/<n>.txt` has one word per line, a tab, and a few names it occurs in. The words come from the names in many programs of all trades.
For each word say what a name with it is most likely about, in an arbitrary business or consumer application:

- 0 = the machine: storage, network, processes, memory, security mechanics, build, protocols, formats, UI widgets and layout, framework plumbing (`mutex`, `sql`, `div`, `controller`, `serializer`)
- 1 = leans to the machine, though it can be about the subject (`page`, `email`, `session`)
- 2 = can be either, with no lean (`document`, `message`, `event`)
- 3 = leans to the subject, though it can be about the machine (`account`, `address`, `member`)
- 4 = the subject of a product: people, goods, money, places, agreements, health, travel, food and so on (`invoice`, `patient`, `shipment`)
- `-` = says nothing either way: glue such as `get`, `is`, `count`, `name`, `list`, `old`, `first`, `default`, `value`, `create`

Judge the word, helped by the names; do not guess which program it is from. Use `-` generously for glue: verbs and adjectives that go with anything.

Write `words/<n>.rated.tsv`: `word<TAB>rating`, every word exactly once, same order. Work through the list yourself in batches, by judgement; do not
use a script that decides by pattern or list, and do not use any existing word list. Check with a script that all words are there. Report only the count per rating.
