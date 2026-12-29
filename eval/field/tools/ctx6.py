import sys;sys.path.insert(0,'code')
from ctx5 import *
def pick6(F,U,G,p):
    n=len(F);W=words_of(F);has=[{y for s in d for y in s}|set(b) for d,b in W]
    df=collections.Counter(w for h in has for w in h)
    ok={w for w,c in df.items() if len(w)>1 and p['minf']<=c<=p['common']*n and w not in (ROLES if p['roles'] else ()) and G.get(w,-1)>=0}
    # a channel: what its files are named for besides is named elsewhere too
    if p['theta']<1:
        for _ in range(p['rounds']):
            inn=collections.defaultdict(collections.Counter)
            for h in has:
                s=h&ok
                for w in s:
                    for x in s:
                        if x!=w:inn[w][x]+=1
            out=set()
            for w in ok:
                if df[w]<p['big']*n:continue
                t=0
                for h in has:
                    if w in h and any(x!=w and df[x]-inn[w][x]>=max(2,p['much']*inn[w][x]) for x in h&ok):t+=1
                if t>p['theta']*df[w]:out.add((t/df[w],w))
            if not out:break
            # the worst first: once it is gone, others may stand by themselves
            for _,w in sorted(out,reverse=True)[:p['batch']]:ok.discard(w)
    lab={}
    for i,(d,b) in enumerate(W):
        ds=[[w for w in x if w in ok] for x in d];ds=[x for x in ds if x];bs=[w for w in b if w in ok]
        c=ds[0] if ds else bs
        if c:lab[i]=max(c,key=lambda w:(df[w],w))
    size=collections.Counter(lab.values())
    return {F[i]:w for i,w in lab.items() if size[w]>=3}
B6=dict(minf=3,common=.35,roles=1,theta=1,rounds=40,batch=2,big=.02,much=.5)
def run6(a):
    name,p=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    lab=pick6(F,U,G,p)
    return b,r,ari(lab,T,False),ari(lab,T,True),sum(f in lab for f in T)/len(T),len(set(lab.values())),len(set(T.values()))
if __name__=='__main__':
    names=[n for n in sorted(os.listdir('mat')) if ('sealed8@' in n)==('--new' in sys.argv)]
    P=[('list only',{}),('neither',dict(roles=0))]+[(f'roles{r} theta{t} much{m} big{b}',dict(roles=r,theta=t,much=m,big=b)) for r in(1,0) for t in(.5,.65,.8) for m in(.5,1.5) for b in(.02,.05)]
    if '--new' in sys.argv:P=[(x,eval('dict('+x+')')) for x in sys.argv[2:]]
    trial4(P,names,fn=run6,base=B6)
