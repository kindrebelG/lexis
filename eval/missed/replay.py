"""python3 -I replay.py LEXIS OUT.json COMMITS REPO...: what `lexis review` says of copies, on ordinary commits."""
import subprocess,sys,json,re,os
from concurrent.futures import ThreadPoolExecutor
lexis,out,most,*repos=sys.argv[1:]
code=re.compile(r'\.(ts|tsx|js|jsx|mts|cts|mjs|rs|py|go)$')
g=lambda r,*a:subprocess.run(['git','--no-optional-locks','-C',r,*a],capture_output=True,text=True,errors='replace').stdout
rows=[];n=0
for r in repos:
    pick=[];h=None;k=0
    for l in g(r,'log','--no-merges','--format=@%h %P','--name-only','-n',str(4*int(most))).split('\n')+['@ ']:
        if l.startswith('@'):
            if h and 1<=k<=60 and len(pick)<int(most):pick.append(h)
            h=l[1:].split(' ')[0] if ' ' in l and l.split(' ')[1] else None;k=0
        elif code.search(l):k+=1
    def one(h):
        p=subprocess.run([lexis,'review','--json','--repo',r,h+'^',h],capture_output=True,text=True)
        try:return [dict(x,repo=os.path.basename(r),commit=h) for x in json.loads(p.stdout)['missed']]
        except Exception:return [dict(repo=os.path.basename(r),commit=h,name='ERROR',changed=p.stderr[:120],still=[])]
    with ThreadPoolExecutor(5) as ex:got=list(ex.map(one,pick))
    n+=len(got);new=[x for y in got for x in y];rows+=new
    print(os.path.basename(r),len(got),'commits, speaks on',sum(bool(y) for y in got),'errors',sum(x['name']=='ERROR' for x in new),flush=True)
json.dump(rows,open(out,'w'),indent=0)
print(n,'commits, speaks on',len({(x['repo'],x['commit']) for x in rows if x['name']!='ERROR'}))
for x in rows:print(x['repo'],x['commit'],x['name'],x['changed'],'|',' '.join(x['still']))
