"""How far lexis's links agree with a compiler's.
   python3 -I agree.py ours.tsv truth.tsv files.txt"""
import sys, collections
ours, truth, files = sys.argv[1:4]
seen = set(open(files).read().split("\n"))
# Copied-in code is no part of the repository, and no truth covers it.
away = ("vendor/", "third_party/")
T = {tuple(l.split("\t")) for l in open(truth).read().splitlines() if l}
O = {(a, n, c, m) for a, _, n, c, _, m in (l.split("\t") for l in open(ours).read().splitlines()) if a in seen and not c.startswith(away)}
places = collections.defaultdict(set)
for a, n, c, m in T: places[a, n].add((c, m))
judged = {o for o in O if o[:2] in places}
right = {o for o in judged if (o[2], o[3]) in places[o[:2]] or (o[2], "default") in places[o[:2]]}
found = {t for t in T if t in O or (t[3] == "default" and any(o[:3] == t[:3] for o in ()))}
across = [t for t in T if t[0] != t[2]]
print(f"right {len(right)} of {len(judged)} judged = {len(right)/len(judged):.1%} | found {len(found)} of {len(T)} = {len(found)/len(T):.1%} | across files {sum(t in O for t in across)} of {len(across)} = {sum(t in O for t in across)/len(across):.1%} | compiler silent on {len(O)-len(judged)}")
if len(sys.argv) > 4:
    import random; random.seed(1)
    wrong, missed = sorted(judged - right), sorted(T - O)
    for title, rows in (("WRONG", wrong), ("MISSED", missed)):
        print(title)
        for r in random.sample(rows, min(int(sys.argv[4]), len(rows))): print("  ", *r, "" if title == "MISSED" else f"!= {sorted(places[r[:2]])[:2]}")
