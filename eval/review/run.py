"""The review of real commits: how much does it say about ordinary changes? run.py LEXIS PER_REPO"""
import json,os,re,subprocess,sys,random,collections
R=os.path.expanduser('~/.cache/lexis/bench/real/');L,N=sys.argv[1],int(sys.argv[2]);sh=lambda *a:subprocess.run(a,capture_output=True,text=True,errors='replace').stdout
skip=re.compile(r'(^|/)(tests?|specs?|__tests__|fixtures|docs?|vendor|node_modules)/|[._-](test|spec)\.|_test\.go$|\.(md|lock|json|ya?ml|snap|svg|po|txt|sum|mod|xml|css|scss|html|sh)$|generated|\.pb\.',re.I)
old={r['commit'] for r in json.load(open(R+'out/rows-first.json'))}
rng=random.Random('second look');rows=[]
E=dict(os.environ,GIT_LFS_SKIP_SMUDGE='1')
def put(g,h,d):
    G=['git','-c','core.hooksPath=/dev/null','-C']
    if os.path.isdir(d):subprocess.run(G+[d,'checkout','-q','-f','--detach',h],check=True,env=E)
    else:subprocess.run(G+[g,'worktree','add','-q','--detach','-f',d,h],check=True,env=E)
W=R+'work/'
for n in sorted(os.listdir(R+'orig')):
    g=R+'orig/'+n;hs=sh('git','-C',g,'log','--first-parent','--format=%H').split()[:-1];c=[]
    for h in hs:
        code=[p for p in sh('git','-C',g,'diff','--name-only',h+'~1',h).split('\n') if p and not skip.search(p)]
        if 1<=len(code)<=60 and h not in old:c.append((h,len(code)))
    for h,k in rng.sample(c,min(N,len(c))):
        d=W+n;put(g,h+'~1',d+'/before');put(g,h,d+'/after')
        p=subprocess.run([L,'review',d+'/before',d+'/after','--json'],capture_output=True,text=True)
        if p.returncode:print(n,h[:8],'FAILED',p.stderr[:200]);continue
        F=json.loads(p.stdout)['findings'];rows.append(dict(repo=n,commit=h,code=k,subject=sh('git','-C',g,'log','-1','--format=%s',h).strip()[:90],findings=F))
    print(n,'eligible',len(c),'findings per change',[len(r['findings']) for r in rows if r['repo']==n],flush=True)
json.dump(rows,open(R+'out/rows.json','w'),indent=1)
F=[f for r in rows for f in r['findings']];q=[r for r in rows if not r['findings']]
print(len(rows),'changes,',len(F),'findings,',len(q),'changes with none,',collections.Counter(f['matter'] for f in F))
