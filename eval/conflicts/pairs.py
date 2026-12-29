"""Merge every pair of changes, ask the compiler, ask lexis.
python3 -I pairs.py DIR_WITH_BASE LEXIS OUT.json"""
import subprocess as sp,sys,json,itertools,re
base,lexis,out=sys.argv[1:4]
ids=[m+str(i) for m in 'mu' for i in range(1,7)]
def run(*a): return sp.run(a,cwd=base,capture_output=True,text=True)
def check():
    r=run('cargo','check','--workspace','--all-targets','--message-format','short')
    return sorted({l for l in r.stderr.splitlines() if ': error' in l}), r.returncode==0
rows=[]
for a,b in itertools.combinations(ids,2):
    run('git','checkout','-q','--detach',a)
    m=run('git','merge','-q','--no-edit',b)
    row={'pair':[a,b],'clean':m.returncode==0}
    if m.returncode: run('git','merge','--abort')
    else: row['errors'],row['builds']=check()
    c=run(lexis,'conflicts',a,b,'--most','50')
    row['said']=c.stdout; row['failed']=c.stderr
    row['firm']=sum(int(n) for n in re.findall(r'newly used in \w+ \((\d+)\)',c.stdout))
    rows.append(row); json.dump(rows,open(out,'w'),indent=1)
    print(a,b,'clean' if row['clean'] else 'text conflict',row.get('builds'),'firm',row['firm'],flush=True)
