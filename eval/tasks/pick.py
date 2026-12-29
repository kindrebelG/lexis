import subprocess,sys,re,os
S=sys.argv[1]
def g(d,*a): return subprocess.run(["git","-C",d,*a],capture_output=True,text=True,errors="replace").stdout
test=re.compile(r"(^|/)(tests?|__tests__|spec|specs|playground|benches|examples|fixtures|locales)/|\.(test|spec)\.|_test\.|tests\.rs$|\.d\.ts$")
for n in ("kerncms","suflyor","vibeOS","excalidraw","vite","helix"):
    d=f"{S}/hist/{n}"; k=0; seen=0
    print("##",n,g(d,"rev-list","--count","HEAD").strip())
    for c in g(d,"rev-list","--no-merges","HEAD").split():
        if not g(d,"rev-parse","-q","--verify",c+"^").strip(): continue
        rows=[l.split("\t") for l in g(d,"show","--format=","--numstat","--no-renames",c).splitlines()]
        src=[(int(a),int(b),p) for a,b,p in rows if a!="-" and p.rsplit(".",1)[-1] in("ts","tsx","rs","js","jsx") and not test.search(p)]
        lines=sum(a+b for a,b,_ in src)
        st=dict((l.split("\t")[1],l[0]) for l in g(d,"show","--format=","--name-status","--no-renames",c).splitlines() if "\t" in l)
        mod=sum(st.get(p)=="M" for *_,p in src)
        if not(5<=len(src)<=15 and 40<=lines<=400 and mod>=.7*len(src)): continue
        subj=g(d,"log","-1","--format=%s",c).strip()
        if re.match(r"(?i)(chore|build|ci|bump|release|docs|style|revert|merge)\b",subj): continue
        print("  ",c[:9],len(src),"files",mod,"modified",lines,"lines |",subj[:120]); k+=1
        if k==4: break
