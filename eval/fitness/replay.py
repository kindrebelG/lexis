"""python3 -I replay.py LEXIS OUT REPO...: hold each ordinary commit against its parent."""
import subprocess,sys,re,os,json,time
from concurrent.futures import ThreadPoolExecutor
lexis,out,*repos=sys.argv[1:]
code=re.compile(r'\.(ts|tsx|js|jsx|mts|cts|mjs|rs|py|go)$')
g=lambda r,*a:subprocess.run(['git','--no-optional-locks','-C',r,*a],capture_output=True,text=True,errors='replace').stdout
rows=[]
for r in repos:
    picked=[]
    for c in g(r,'log','--no-merges','--format=%h %P','-n','399').split('\n'):
        if ' ' not in c or len(picked)==100:continue
        h=c.split()[0];n=sum(bool(code.search(f)) for f in g(r,'show','--format=','--name-only',h).split('\n'))
        if 1<=n<=60 and g(r,'rev-parse','--verify','--quiet',h+'^'):picked.append(h)
    def one(h):
        t=time.time();p=subprocess.run([lexis,'fitness','--repo',r,h+'^',h],capture_output=True,text=True)
        return {'repo':os.path.basename(r),'commit':h,'title':g(r,'log','-1','--format=%s',h).strip(),'code':p.returncode,'text':p.stdout,'err':p.stderr[:200],'s':time.time()-t}
    with ThreadPoolExecutor(4) as ex:got=list(ex.map(one,picked))
    rows+=got;bad=[x for x in got if x['code']]
    print(os.path.basename(r),len(got),'commits, broken',len(bad),'errors',sum(bool(x['err']) for x in got),'median s %.2f'%sorted(x['s'] for x in got)[len(got)//2],flush=True)
json.dump(rows,open(out,'w'))
for x in rows:
    if x['code']:print('\n##',x['repo'],x['commit'],x['title'][:100]);print(x['text'].split('\n\n                 ')[0],x['err'])
