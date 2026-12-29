import sys;sys.path.insert(0,'code')
from ctx2 import *
def pick3(F,U,G,p):
    n=len(F);W=words_of(F);has=[{y for s in d for y in s}|set(b) for d,b in W]
    df=collections.Counter(w for h in has for w in h)
    big=lambda w:len(w)>2 and p['minf']<=df[w]<=p['common']*n
    strong={w for w in df if big(w) and G.get(w,-1)>=2}
    # what else its files are named for: many different subjects -> it is a role
    comp=collections.defaultdict(collections.Counter)
    for h in has:
        s=h&strong
        for w in h:
            if big(w):
                for x in s:
                    if x!=w:comp[w][x]+=1
    withs=collections.Counter()
    for h in has:
        for w in h:
            if h&(strong-{w}):withs[w]+=1
    def spread(w):
        c=comp[w];t=sum(c.values())
        if not t:return 0
        H=-sum(v/t*math.log(v/t) for v in c.values());return withs[w]/df[w]*math.exp(H)
    # how many different directories next to each other hold it in the same position
    dirs_=collections.defaultdict(set)
    for f,(d,b) in zip(F,W):
        segs=f.split('/')[:-1]
        for s,x in zip(segs,d):
            for w in x:dirs_[w].add(s)
    weak={w for w in df if big(w) and w not in strong and G.get(w,-1)>=p['low'] and spread(w)<=p['spread']}
    st=strong if not p['cut'] else {w for w in strong if spread(w)<=p['cut'] or G[w]>=4}
    lab={}
    def best(c,ds):
        return max(c,key=lambda w:(df[w],w))
    for i,(d,b) in enumerate(W):
        done=False
        for S in ((st,weak) if p['tier'] else (st|weak,)):
            ds=[[w for w in s if w in S] for s in d];ds=[s for s in ds if s];bs=[w for w in b if w in S]
            c=ds[0] if ds else bs
            if c:lab[i]=best(c,ds);break
    und=[collections.Counter() for _ in F];used=collections.Counter(d for u in U for d in set(u))
    for i,u in enumerate(U):
        for d in set(u):
            x=1/math.sqrt(len(set(u))*used[d]);und[i][d]+=x;und[d][i]+=x
    if p['fill']:
        for _ in range(3):
            by=collections.defaultdict(collections.Counter)
            for i,w in lab.items():by[F[i].rpartition('/')[0]][w]+=1
            new={}
            for i in range(n):
                if i in lab:continue
                v=collections.Counter();t=sum(und[i].values()) or 1
                for j,x in und[i].items():
                    if j in lab:v[lab[j]]+=x/t
                q=by[F[i].rpartition('/')[0]]
                for w,k in q.items():v[w]+=p['fill']*k/sum(q.values())
                if v:
                    w,x=max(v.items(),key=lambda t:(t[1],t[0]))
                    if x>=p['sure']*sum(v.values()):new[i]=w
            lab.update(new)
            if not new:break
    size=collections.Counter(lab.values())
    return {F[i]:w for i,w in lab.items() if size[w]>=3}
B3=dict(minf=3,common=.25,low=0,spread=5,cut=0,tier=1,fill=0,sure=.5)
def run3(a):
    name,p=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    lab=pick3(F,U,G,p)
    return b,r,ari(lab,T,False),ari(lab,T,True),sum(f in lab for f in T)/len(T),len(set(lab.values())),len(set(T.values()))
def trial3(ps,names):
    with ProcessPoolExecutor(6) as ex:
        for label,p in ps:
            o=[x for x in ex.map(run3,[(n,{**B3,**p}) for n in names]) if x];m=lambda i,S=None:sum(x[i] for x in o if S is None or x[0]==S)/max(1,sum(1 for x in o if S is None or x[0]==S))
            print(f"{label:44} ARI {m(2):.3f} strict {m(3):.3f} cover {m(4):.2f} groups {m(5):.0f}/{m(6):.0f}",' '.join(f"{s}:{m(3,s):.2f}" for s in R if any(x[0]==s for x in o)),flush=True)
if __name__=='__main__':
    names=[n for n in sorted(os.listdir('mat')) if not n.startswith('sealed6@')]
    P=[(f'low{l} spread{s} tier{t}',dict(low=l,spread=s,tier=t)) for t in(1,0) for l in(0,1) for s in(2,4,8,999)]
    P+=[(f'cut{c} low0 spread4 tier{t}',dict(cut=c,spread=4,tier=t)) for c in(4,8,15) for t in(0,1)]
    P+=[(f'low0 spread4 tier{t} fill{f} sure{u}',dict(spread=4,tier=t,fill=f,sure=u)) for t in(0,1) for f in(.5,1) for u in(.4,.6)]
    P+=[(f'common{c} spread4 tier0 fill1',dict(spread=4,tier=0,fill=1,common=c)) for c in(.15,.35,.5)]
    trial3(P,names)
