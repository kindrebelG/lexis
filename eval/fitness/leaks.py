"""python3 -I leaks.py LEXIS OUT.json REPO...: what `lexis review` says about machine matters on 100 ordinary commits each."""
import subprocess,sys,json,re,os
from concurrent.futures import ThreadPoolExecutor
lexis,out,*repos=sys.argv[1:]
code=re.compile(r'\.(ts|tsx|js|jsx|mts|cts|mjs|rs|py|go)$')
g=lambda r,*a:subprocess.run(['git','--no-optional-locks','-C',r,*a],capture_output=True,text=True,errors='replace').stdout
rows=[];n=0
for r in repos:
    pick=[]
    for c in g(r,'log','--no-merges','--format=%h %P','-n','399').split('\n'):
        if ' ' not in c or len(pick)==100:continue
        h=c.split()[0];k=sum(bool(code.search(f)) for f in g(r,'show','--format=','--name-only',h).split('\n'))
        if 1<=k<=60 and g(r,'rev-parse','--verify','--quiet',h+'^'):pick.append(h)
    def one(h):
        p=subprocess.run([lexis,'review','--json','--repo',r,h+'^',h],capture_output=True,text=True)
        try:return [(os.path.basename(r),h,x['path'],x['line'],x['says']) for x in json.loads(p.stdout)['findings'] if x['matter']=='machine']
        except Exception:return [(os.path.basename(r),h,'ERROR',0,p.stderr[:100])]
    with ThreadPoolExecutor(5) as ex:got=list(ex.map(one,pick))
    n+=len(got);rows+=[x for y in got for x in y]
json.dump(rows,open(out,'w'),indent=0)
print(n,'commits',len(rows),'findings in',len({(x[0],x[1]) for x in rows}),'commits')
for x in rows:
    m=re.search(r'now takes in .*; 0 of the (\d+) files',x[4]);print('STRICT' if m and int(m[1])>=4 else '      ',*x)
