"""Loose ends in real commits, which mostly compile: what is told there is mostly wrong. Half of the commits take away or move a file of
code. run.py LEXIS PER_REPO SEED OUT REPO ..."""
import json,sys,os,re,random,subprocess as sp,concurrent.futures as cf,time
L,N,seed,out,*R=sys.argv[1:];g=random.Random(seed);jobs=[];CODE=re.compile(r'\.(tsx?|jsx?|mjs|py|go|rs)$')
E=dict(os.environ,GIT_NO_LAZY_FETCH='1')
def git(r,*a):return sp.run(['git','-C',r,*a],capture_output=True,text=True,errors='replace',env=E).stdout
for r in R:
    move,other=[],[]
    for c in git(r,'log','--first-parent','-n','1500','--no-renames','--format=%x00%H','--name-status').split('\0')[1:]:
        h,*f=c.strip().split('\n');f=[x.split('\t') for x in f if '\t' in x and CODE.search(x)]
        if 1<=len(f)<=150: (move if any(x[0]=='D' for x in f) else other).append(h)
    for p in(move,other): jobs+=[(r,h) for h in g.sample(p,min(int(N)//2,len(p)))]
def one(j):
    r,h=j;a=time.time();p=sp.run([L,'review',h+'~1',h,'--repo',r,'--json'],capture_output=True,text=True,env=E)
    return dict(repo=os.path.basename(r),commit=h,secs=time.time()-a,loose=json.loads(p.stdout)['loose'] if p.returncode==0 else None,err=p.stderr[:200])
with cf.ThreadPoolExecutor(4) as e: rows=list(e.map(one,jobs))
json.dump(rows,open(out,'w'),indent=1);ok=[x for x in rows if x['loose'] is not None];hit=[x for x in ok if x['loose']]
print(len(rows),'commits,',len(rows)-len(ok),'failed,',len(hit),'with loose ends,',sum(len(x['loose']) for x in hit),'in all; median seconds',sorted(x['secs'] for x in ok)[len(ok)//2] if ok else '')
for x in hit:
    print(x['repo'],x['commit'][:9],len(x['loose']))
    for l in x['loose'][:3]:print('    ',l['path'],l['line'],l['module'],l['names'],'->',l['now'])
for x in rows:
    if x['loose'] is None:print('FAILED',x['repo'],x['commit'][:9],x['err']);break
