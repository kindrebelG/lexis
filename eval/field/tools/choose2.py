import sys;sys.path.insert(0,'code')
from ctx5 import *
def feats(a):
    name=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    j=json.load(open('now23/'+name));con={f:i for i,g in enumerate(j['contexts']) for f in g['files']};are={f:i for i,g in enumerate(j['areas']) for f in g['files']}
    new=pick5(F,U,G,None,{**B5,'link':.5});n=len(F);W=words_of(F)
    df=collections.Counter(w for d,x in W for w in {y for s in d for y in s}|set(x))
    subj=lambda w:w not in ROLES and len(w)>1 and df[w]>=3 and df[w]<=.35*n
    A=B_=C=0
    for f,(d,x) in zip(F,W):
        k=next((i for i,s in enumerate(d) if any(subj(w) for w in s)),None)
        if k is None:A+=1                      # no directory says what it is about
        elif any(any(w in ROLES for w in s) for s in d[:k]):B_+=1
        else:C+=1
    # contexts of today: do their directories cut the subjects apart?
    g=collections.defaultdict(collections.Counter)
    for f,w in new.items():
        if f in con:g[w][con[f]]+=1
    t=sum(sum(c.values()) for c in g.values());cut=1-sum(c.most_common(1)[0][1] for c in g.values())/t if t else 0
    # are the links kept inside by one more than by the other, beyond chance
    def mod(l):
        ix=[l.get(f,('s',f)) for f in F];m=0;inn=0;o=collections.Counter();q=collections.Counter()
        for i,u in enumerate(U):
            for d in set(u):m+=1;inn+=ix[i]==ix[d];o[ix[i]]+=1;q[ix[d]]+=1
        return inn/m-sum(o[k]*q[k] for k in o)/m/m if m else 0
    return b,r,ari(con,T,True),ari(are,T,True),ari(new,T,True),dict(nodir=A/n,under=B_/n,free=C/n,cut=cut,mod=mod(con)-mod(new),ncon=len(j['contexts']))
if __name__=='__main__':
    with ProcessPoolExecutor(6) as ex:X=[x for x in ex.map(feats,sorted(os.listdir('mat'))) if x]
    json.dump(X,open('choose2.json','w'))
    m=lambda v:sum(v)/len(v)
    print('contexts %.3f areas %.3f new %.3f best %.3f'%(m([x[2] for x in X]),m([x[3] for x in X]),m([x[4] for x in X]),m([max(x[2],x[4]) for x in X])))
    for k in X[0][5]:
        for sgn in(1,-1):
            best=max(((m([x[2] if sgn*x[5][k]>=th else x[4] for x in X]),th*sgn) for th in {sgn*x[5][k] for x in X}))
            # leave one group out
            gs=sorted({x[0] for x in X});o=[]
            for g in gs:
                tr=[x for x in X if x[0]!=g];th=max((m([x[2] if sgn*x[5][k]>=t else x[4] for x in tr]),t) for t in {sgn*x[5][k] for x in tr})[1]
                o+=[x[2] if sgn*x[5][k]>=th else x[4] for x in X if x[0]==g]
            print(f'{k:6} {sgn:+d} fitted {best[0]:.3f} at {best[1]:.2f}  held out by round {m(o):.3f}')
    for x in sorted(X,key=lambda x:x[2]-x[4]):print(f"{x[0]+'/'+x[1]:36} con {x[2]:.2f} new {x[4]:.2f}",{k:round(v,2) for k,v in x[5].items()})
