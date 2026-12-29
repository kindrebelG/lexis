"""Score a round. score.py RESULT KEY TRANSCRIPTS COPIES (which holds truth/ and NAME/{p,q})"""
import json,sys,glob,re,collections,statistics as st,datetime,subprocess
R,K,W,C=sys.argv[1:]
d=json.load(open(R)); d=d.get("result",d) if isinstance(d,dict) else d; d=json.loads(d) if isinstance(d,str) else d
key=json.load(open(K)); SIDES=("with","without")
code=lambda p:p.rsplit(".",1)[-1] in("ts","tsx","rs","js","jsx") and not re.search(r"(^|/)(tests?|__tests__|spec|playground|fixtures|locales)/|\.(test|spec)\.|tests\.rs$|\.d\.ts$",p)
when=lambda s:datetime.datetime.fromisoformat(s.replace("Z","+00:00"))
runs={}
for f in glob.glob(W+"/agent-*.jsonl"):
    rows=[json.loads(l) for l in open(f) if l.strip()]; a=[r for r in rows if r.get("type")=="assistant"]
    first=json.dumps([r["message"]["content"] for r in rows[:rows.index(a[0])] if r.get("type")=="user"])
    m=re.search(re.escape(C)+r"/([^/ ]+)/([pq]) is a copy",first)
    if not m: continue
    begin=when([r for r in rows[:rows.index(a[0])] if r.get("type")=="user"][-1]["timestamp"])
    use={r["message"]["id"]:r["message"]["usage"] for r in a}; calls={c["id"]:c for r in a for c in r["message"]["content"] if c["type"]=="tool_use"}
    t=[json.dumps(c["input"]) for c in calls.values()]
    runs[m[1],m[2]]=dict(secs=(when(a[-1]["timestamp"])-begin).total_seconds(),out=sum(u["output_tokens"] for u in use.values()),
        read=sum(u.get("cache_creation_input_tokens",0)+u["input_tokens"] for u in use.values()),calls=len(calls),lexis=sum("lexis-c" in x for x in t),peek=sum("/truth" in x or "/hist/" in x for x in t))
tot=collections.defaultdict(list); win=collections.Counter(); agree=0
for r in d:
    n=r["n"]; who={v:k for k,v in key[n].items()}; mk=collections.defaultdict(list); v=[]
    for x in r["verdicts"]:
        for q,s in zip(x["order"],("first","second")): mk[who[q]].append(x["v"][s])
        v.append("equal" if x["v"]["better"]=="equal" else who[x["order"][x["v"]["better"]=="second"]])
    s={x for x in v if x!="equal"}; w=s.pop() if len(s)==1 else "draw"; win[w]+=1; agree+=len(set(v))==1
    truth={p for p in re.findall(r"^diff --git a/(\S+) b/",open(f"{C}/truth/{n}.diff",errors="replace").read(),re.M) if code(p)}
    print(f"{n}: {w} {v}")
    for k in SIDES:
        c=f"{C}/{n}/{key[n][k]}"; got={l[3:].strip() for l in subprocess.run(["git","-C",c,"status","--short","-uall"],capture_output=True,text=True).stdout.splitlines()}
        u=runs[n,key[n][k]]; share=len(truth&got)/len(truth); m=st.mean(o["mark"] for o in mk[k])
        tot[k].append(dict(u,mark=m,share=share,missed=st.mean(len(o["missed"]) for o in mk[k])))
        print(f"   {k:8} marks {[o['mark'] for o in mk[k]]} compiles {[o['compiles'] for o in mk[k]]} files {len(truth&got)}/{len(truth)} (+{len([g for g in got-truth if code(g)])} other) {u}")
print("won",dict(win),"readers agree",agree,"of",len(d))
for k in SIDES: print(k,{x:round(st.mean(t[x] for t in tot[k]),2) for x in tot[k][0]})
