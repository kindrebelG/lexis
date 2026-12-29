"""Quality, time and tokens of a clarity round.
   python3 -I score.py RESULT.json KEY.json TRANSCRIPTS COPIES"""
import collections, datetime, glob, json, re, subprocess, sys
result, key, logs, copies = sys.argv[1:5]
d = json.load(open(result)); d = d.get("result", d) if isinstance(d, dict) else d
d = json.loads(d) if isinstance(d, str) else d
key = json.load(open(key))
when = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00"))
runs = {}
for f in glob.glob(logs + "/agent-*.jsonl"):
    rows = [json.loads(l) for l in open(f) if l.strip()]
    first = next((r for r in rows if r["type"] == "user"), None)
    said = json.dumps(first["message"]["content"]) if first else ""
    m = re.search(r"The code in \S*/([^/ ]+)/([pq]) is a copy", said)
    if not m: continue
    a = [r for r in rows if r["type"] == "assistant"]
    start = max((when(r["timestamp"]) for r in rows[:rows.index(a[0])] if r["type"] == "user"), default=when(a[0]["timestamp"]))
    # A message is logged once per block, each with the usage of the whole.
    use = {r["message"]["id"]: r["message"]["usage"] for r in a}
    calls = [c for r in a for c in r["message"]["content"] if c["type"] == "tool_use"]
    runs[m[1], m[2]] = dict(secs=(when(a[-1]["timestamp"]) - start).total_seconds(), out=sum(u["output_tokens"] for u in use.values()),
        read=sum(u["input_tokens"] + u.get("cache_creation_input_tokens", 0) for u in use.values()), calls=len(calls),
        lexis=sum("lexis" in json.dumps(c["input"]).replace("/lexis/", "") and "lexis-c" in json.dumps(c["input"]) for c in calls))
tot = collections.defaultdict(lambda: collections.defaultdict(list)); agree = wins = 0
for r in d:
    n = r["n"]; side = {v: k for k, v in key[n].items()}; votes = []
    marks = collections.defaultdict(list)
    for x in r["verdicts"]:
        v = x["v"]; order = x["order"]
        votes.append("equal" if v["better"] == "equal" else side[order[0 if v["better"] == "first" else 1]] + ":" + v["margin"])
        for i, w in enumerate(("first", "second")):
            marks[side[order[i]]].append((v[w]["mark"], v[w]["behaviour"], v[w]["complete"]))
    print(f"\n{n}: better = {votes}")
    agree += len({v.split(':')[0] for v in votes}) == 1
    for k in ("with", "without"):
        s = key[n][k]; q = runs.get((n, s), {})
        stat = subprocess.run(["git", "--no-optional-locks", "-C", f"{copies}/{n}/{s}", "diff", "--shortstat"], capture_output=True, text=True).stdout.strip()
        print(f"  {k:8} marks {[m[0] for m in marks[k]]} {[m[1] for m in marks[k]]} complete {[m[2] for m in marks[k]]} | {q} | {stat}")
        for f in ("secs", "out", "read", "calls"): tot[k][f].append(q.get(f, 0))
        tot[k]["mark"].append(sum(m[0] for m in marks[k]) / len(marks[k]))
print("\nreaders agree on", agree, "of", len(d))
for k in tot: print(k, {f: round(sum(v) / len(v), 1) for f, v in tot[k].items()}, "lexis calls", sum(q["lexis"] for (n, s), q in runs.items() if key[n][k] == s))
