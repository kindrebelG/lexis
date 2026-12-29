import json,os,subprocess,statistics as st
D=os.path.expanduser("~/.cache/lexis/bench/spectrum"); L="/tmp/code/lexis/target/release/lexis"; g={}
for k,n,lines,_ in json.load(open(D+"/size.json")):
    if n in("axum","hyper"): continue
    o=subprocess.run([L,"model",f"{D}/{k}/{n}","--most","100000"],capture_output=True,text=True).stdout
    c=o.count(": one type written twice]"); g.setdefault(k,[]).append((round(c/lines*1e4,2),c,lines,n))
for k,x in g.items(): print(k,len(x),"repos; pairs",sum(a[1] for a in x),"in",sum(a[2] for a in x),"lines; per 10k all %.2f median %.2f"%(sum(a[1] for a in x)/sum(a[2] for a in x)*1e4,st.median(a[0] for a in x)),"\n  ",[(a[3],a[1],a[0]) for a in sorted(x,reverse=True)])
a,b=[[y[0] for y in g[k]] for k in("vibe","crafted")]
print("a vibe-coded one has more than a crafted one in %.0f%% of pairings"%(100*st.mean((x>y)+.5*(x==y) for x in a for y in b)))
