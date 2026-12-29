"""Group files by the subject in their names, and compare with today's contexts."""
import sys,json,os,collections,math,subprocess
sys.path.insert(0,'code')
from contexts import truth,score,groups
from plant import Repo
from feat import split
G={}
for i in range(4):
    for l in open(f'words/{i}.rated.tsv'):
        w,x=l.rstrip('\n').split('\t');G[w]=None if x=='-' else int(x)
SETS=[('dev','readings'),('sealed','readings-sealed'),('sealed2','readings-sealed2')]
def subject(r,files,opt):
    N=json.load(open(f'names/{r}.json'));W=N['words'];by={f['path']:f for f in N['files']};F=[f for f in files if f in by]
    words={}
    for f in F:
        p=f.split('/');stem=p[-1].split('.')[0]
        words[f]=[(w,0) for w in split(stem)]+[(w,i+1) for i,d in enumerate(reversed(p[:-1])) for w in split(d)]
    n=len(F);df=collections.Counter(w for f in F for w in {w for w,_ in words[f]})
    # in how many different directories, and as how many different companions, does a word occur
    dirs=collections.defaultdict(set);roles=collections.defaultdict(set)
    for f in F:
        d=os.path.dirname(f)
        for w,_ in words[f]:dirs[w].add(d)
    def good(w):
        g=G.get(w,3 if W.get(w,[1])[0]==0 else 0 if W.get(w,[1])[0]==2 else None)
        return g is not None and g>=opt['grade'] and 3<=df[w]<=opt['max']*n and len(w)>2
    out=collections.defaultdict(list)
    for f in F:
        c=[(w,d) for w,d in words[f] if good(w)]
        if not c:continue
        # nearest to the file first; among those, the one with most files
        best=max(c,key=lambda x:(-x[1]*opt['near']+math.log(df[x[0]]),x[0]))[0];out[best].append(f)
    return [v for v in out.values() if len(v)>1]
def modularity(gs,r):
    N=json.load(open(f'names/{r}.json'))['files'];P=[f['path'] for f in N];lab={f:i for i,g in enumerate(gs) for f in g};E=collections.Counter()
    m=0;deg=collections.Counter();ins=0
    for f in N:
        for u in f['uses']:
            a,b=lab.get(f['path'],f['path']),lab.get(P[u],P[u]);m+=1;deg[a]+=1;deg[b]+=1;ins+=a==b
    return ins/m-sum((d/(2*m))**2 for d in deg.values()) if m else 0
if __name__=='__main__':
    L=os.path.abspath('lexis-frozen5');tot=collections.defaultdict(list);opts=[dict(grade=2,max=.25,near=0),dict(grade=2,max=.25,near=1),dict(grade=3,max=.25,near=0),dict(grade=2,max=.1,near=0),dict(grade=2,max=.25,near=.3)]
    for b,d in SETS:
        for fn in sorted(os.listdir(d)):
            r=fn[:-5]
            if not fn.endswith('.json') or not os.path.isdir(f'{b}/{r}') or not os.path.exists(f'names/{r}.json'):continue
            repo=Repo(f'{b}/{r}');T=truth(json.load(open(f'{d}/{fn}')),repo.files)
            if len(set(T.values()))<2:continue
            now,_=groups(L,repo.root,'map');s=score(now,T);row=[f"now P{s['P'] or 0:.2f} A{s['ari']:.2f} Q{modularity(now,r):.2f}"];tot['now'].append((s['P'] or 0,s['ari']))
            for i,o in enumerate(opts):
                g=subject(r,sorted(repo.files),o);s=score(g,T);row.append(f"P{s['P'] or 0:.2f} A{s['ari']:.2f} c{s['cover']:.1f} Q{modularity(g,r):.2f}");tot[i].append((s['P'] or 0,s['ari']))
            print(f'{r[:22]:22}',' | '.join(row))
    for k,v in tot.items():print(k,'P',round(sum(a for a,_ in v)/len(v),2),'ARI',round(sum(b for _,b in v)/len(v),2))
