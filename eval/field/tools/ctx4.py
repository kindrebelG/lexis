import sys;sys.path.insert(0,'code')
from ctx2 import *
def pick4(F,U,G,p):
    n=len(F);W=words_of(F);has=[{y for s in d for y in s}|set(b) for d,b in W]
    df=collections.Counter(w for h in has for w in h)
    big=lambda w:len(w)>2 and p['minf']<=df[w]<=p['common']*n
    strong={w for w in df if big(w) and G.get(w,-1)>=2}
    comp=collections.defaultdict(collections.Counter);withs=collections.Counter()
    for h in has:
        s=h&strong
        for w in h:
            if s-{w}:withs[w]+=1
            for x in s:
                if x!=w:comp[w][x]+=1
    def spread(w):
        c=comp[w];t=sum(c.values())
        return 0 if not t else withs[w]/df[w]*math.exp(-sum(v/t*math.log(v/t) for v in c.values()))
    subj=strong|{w for w in df if big(w) and w not in strong and G.get(w,-1)>=0 and spread(w)<=p['spread']}
    under=collections.defaultdict(list)
    for i,f in enumerate(F):
        s=f.split('/')[:-1]
        for k in range(1,len(s)+1):under['/'.join(s[:k])].append(i)
    # is what a directory speaks of spoken of elsewhere too?
    cache={}
    def shared(d):
        if d in cache:return cache[d]
        depth=d.count('/')+1;inside=under[d];cnt=collections.Counter();mine=set(parts(d.rpartition('/')[2]))
        below=[]
        for i in inside:
            dd,b=W[i];h=({y for s in dd[depth:] for y in s}|set(b))&subj-mine;below.append(h)
            for w in h:cnt[w]+=1
        if p['how']=='files':
            t=[h for h in below if h];v=sum(any(df[w]-cnt[w]>=max(2,p['much']*cnt[w]) for w in h) for h in t)/len(t) if t else 0
        else:
            t=sum(cnt.values());v=sum(c*min(1,(df[w]-c)/c) for w,c in cnt.items())/t if t else 0
        cache[d]=v;return v
    lab={};own={}
    for i,(d,b) in enumerate(W):
        s=F[i].split('/')[:-1];got=None
        for k in range(1,len(s)+1):
            q='/'.join(s[:k])
            if len(under[q])<3 or len(under[q])>p['most']*n:continue
            if shared(q)<=p['theta'] :
                got=q;break
        if got:
            w=[x for x in parts(got.rpartition('/')[2]) if x in subj]
            lab[i]=max(w,key=lambda w:(df[w],w)) if w and p['byword'] else '/'+got;continue
        ds=[[w for w in x if w in subj] for x in d];ds=[x for x in ds if x];bs=[w for w in b if w in subj]
        c=ds[0] if ds else bs
        if c:lab[i]=max(c,key=lambda w:(df[w],w))
    size=collections.Counter(lab.values())
    return {F[i]:w for i,w in lab.items() if size[w]>=3}
B4=dict(minf=3,common=.35,spread=4,theta=.5,most=.35,how='files',much=.3,byword=1)
def run4(a):
    name,p=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    lab=pick4(F,U,G,p)
    return b,r,ari(lab,T,False),ari(lab,T,True),sum(f in lab for f in T)/len(T),len(set(lab.values())),len(set(T.values()))
def trial4(ps,names,v=False,fn=run4,base=B4):
    with ProcessPoolExecutor(6) as ex:
        for label,p in ps:
            o=[x for x in ex.map(fn,[(n,{**base,**p}) for n in names]) if x];m=lambda i,S=None:sum(x[i] for x in o if S is None or x[0]==S)/max(1,sum(1 for x in o if S is None or x[0]==S))
            print(f"{label:44} ARI {m(2):.3f} strict {m(3):.3f} cover {m(4):.2f} groups {m(5):.0f}/{m(6):.0f}",' '.join(f"{s}:{m(3,s):.2f}" for s in R if any(x[0]==s for x in o)),flush=True)
            if v:
                for x in o:print('   ',x[0],x[1],f'{x[3]:.2f}',x[5],x[6])
if __name__=='__main__':
    names=[n for n in sorted(os.listdir('mat')) if not n.startswith('sealed6@')]
    P=[(f'{h} theta{t} spread{s}',dict(how=h,theta=t,spread=s)) for h in('files','mass') for t in(0,.2,.35,.5,.65,.8) for s in(4,8)]
    P+=[(f'files theta.5 most{m} much{u}',dict(most=m,much=u)) for m in(.25,.35,.5) for u in(.1,.3,1)]
    P+=[('files theta.5 bydir',dict(byword=0)),('mass theta.35 bydir',dict(how='mass',theta=.35,byword=0))]
    trial4(P,names)
