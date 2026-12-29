import sys,collections,math,os
sys.path.insert(0,'code')
from ctx import *
import ctx
def words_of(F):
    out=[]
    for f in F:
        d,_,b=f.rpartition('/');out.append(([parts(s) for s in d.split('/')] if d else [],parts(b.split('.')[0])))
    return out
def pick(F,U,G,p):
    """a subject word for each file, then the unplaced follow their company, then groups that belong together join"""
    n=len(F);W=words_of(F)
    df=collections.Counter(w for d,b in W for w in {x for s in d for x in s}|set(b))
    alone=collections.Counter()
    def ok(w):return len(w)>2 and df[w]>=p['minf'] and df[w]<=p['common']*n and G.get(w,-1)>=p['grade']
    for d,b in W:
        c={x for s in d for x in s if ok(x)}|{x for x in b if ok(x)}
        if len(c)==1:alone[next(iter(c))]+=1
    self_=lambda w:(alone[w]+1)/(df[w]+1)
    lab={}
    for i,(d,b) in enumerate(W):
        ds=[[w for w in s if ok(w)] for s in d];ds=[s for s in ds if s];bs=[w for w in b if ok(w)]
        rank=lambda w:(G[w]>=3 if p['strong'] else 0,df[w]*(self_(w) if p['self'] else 1),w)
        c=None
        if p['order']=='most':
            c=[w for s in ds for w in s]+bs
        elif p['order']=='first':c=ds[0] if ds else bs
        elif p['order']=='last':c=ds[-1] if ds else bs
        elif p['order']=='dirs':c=[w for s in ds for w in s] or bs
        elif p['order']=='name':c=bs or (ds[-1] if ds else [])
        if c:lab[i]=max(c,key=rank)
    # groups whose files mostly carry another group's word too belong to it
    if p['join']:
        has=[{x for s in d for x in s}|set(b) for d,b in W]
        while True:
            g=collections.defaultdict(list)
            for i,w in lab.items():g[w].append(i)
            best=None
            for a in sorted(g):
                c=collections.Counter(w for i in g[a] for w in has[i] if w!=a and w in g and len(g[w])>=len(g[a]))
                for w,k in c.items():
                    x=k/len(g[a])
                    if x>=p['join'] and (best is None or (x,len(g[w]),w)>best[0]):best=((x,len(g[w]),w),a,w)
            if not best:break
            for i in g[best[1]]:lab[i]=best[2]
    if p['links']:
        und=[collections.Counter() for _ in F];used=collections.Counter(d for u in U for d in set(u))
        for i,u in enumerate(U):
            for d in set(u):
                x=1/math.sqrt(len(set(u))*used[d]);und[i][d]+=x;und[d][i]+=x
        # groups held together by links
        for _ in range(p['merge']):
            g=collections.defaultdict(list)
            for i,w in lab.items():g[w].append(i)
            X=collections.defaultdict(float);vol=collections.Counter()
            for i,w in lab.items():
                for j,x in und[i].items():
                    vol[w]+=x
                    if j in lab and lab[j]!=w:X[w,lab[j]]+=x
            m2=sum(vol.values()) or 1
            c=[(x/vol[a],a,b) for (a,b),x in X.items() if vol[a] and len(g[a])<=len(g[b]) and x/vol[a]>=p['tie'] and x/vol[a]>3*vol[b]/m2]
            if not c:break
            x,a,b=max(c)
            for i in g[a]:lab[i]=b
    if p['fill']:
        for _ in range(3):
            by=collections.defaultdict(collections.Counter)
            for i,w in lab.items():by[F[i].rpartition('/')[0]][w]+=1
            new={}
            for i in range(n):
                if i in lab:continue
                v=collections.Counter()
                if p['links']:
                    for j,x in und[i].items():
                        if j in lab:v[lab[j]]+=x
                for w,k in by[F[i].rpartition('/')[0]].items():v[w]+=p['fill']*k/sum(by[F[i].rpartition('/')[0]].values())
                if v:
                    w,x=max(v.items(),key=lambda t:(t[1],t[0]))
                    if x>=.4*sum(v.values()):new[i]=w
            lab.update(new)
            if not new:break
    size=collections.Counter(lab.values())
    return {F[i]:w for i,w in lab.items() if size[w]>=3}
BASE=dict(minf=3,common=.25,grade=2,order='most',self=0,strong=0,join=0,links=0,merge=0,tie=.3,fill=0)
def run(a):
    name,p=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    lab=pick(F,U,G,p)
    return b,r,ari(lab,T,False),ari(lab,T,True),sum(f in lab for f in T)/len(T),len(set(lab.values())),len(set(T.values()))
def trial2(ps,names,quiet=False):
    out=[]
    with ProcessPoolExecutor(6) as ex:
        for label,p in ps:
            o=[x for x in ex.map(run,[(n,{**BASE,**p}) for n in names]) if x];m=lambda i,S=None:sum(x[i] for x in o if S is None or x[0]==S)/max(1,sum(1 for x in o if S is None or x[0]==S))
            print(f"{label:50} ARI {m(2):.3f} strict {m(3):.3f} cover {m(4):.2f} groups {m(5):.0f}/{m(6):.0f}",' '.join(f"{s}:{m(3,s):.2f}" for s in R if any(x[0]==s for x in o)),flush=True);out.append(o)
    return out
if __name__=='__main__':
    names=[n for n in sorted(os.listdir('mat')) if not n.startswith('sealed6@')]
    P=[]
    for o in('most','first','last','dirs','name'):
        for s in(0,1):P.append((f'{o} self{s}',dict(order=o,self=s)))
    P+=[(f'{o} g3',dict(order=o,grade=3)) for o in('most','first','dirs')]
    P+=[(f'{o} strong',dict(order=o,strong=1)) for o in('most','first','dirs')]
    P+=[(f'{o} join{j}',dict(order=o,strong=1,join=j)) for o in('first','dirs') for j in(.5,.7)]
    P+=[(f'{o} join.6 fill{f} links',dict(order=o,strong=1,join=.6,fill=f,links=1)) for o in('first','dirs','most') for f in(.3,1)]
    P+=[(f'{o} join.6 fill.3 merge tie{t}',dict(order=o,strong=1,join=.6,fill=.3,links=1,merge=60,tie=t)) for o in('first','dirs') for t in(.25,.4)]
    P+=[(f'{o} join.6 fill.3 common.5',dict(order=o,strong=1,join=.6,fill=.3,links=1,common=.5)) for o in('first','dirs')]
    trial2(P,names)
