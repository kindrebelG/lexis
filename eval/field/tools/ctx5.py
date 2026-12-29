import sys;sys.path.insert(0,'code')
from ctx4 import *
ROLES={sing(w) for l in open('code/roles.txt') if l[0]!='#' for w in l.split()}
def bodies(name):
    j=json.load(open('mat/'+name));out=[]
    for f in j['files']:
        c=collections.Counter()
        for m in f['mentions']:
            for w in set(parts(m[0])):c[w]+=1
        for d in f['declared']:
            for w in set(parts(d[0])):c[w]+=2
        out.append(c)
    return out
def pick5(F,U,G,B,p):
    n=len(F);W=words_of(F);has=[{y for s in d for y in s}|set(b) for d,b in W]
    df=collections.Counter(w for h in has for w in h)
    big=lambda w:len(w)>=p['len'] and p['minf']<=df[w]<=p['common']*n
    roles=ROLES if p['roles'] else set()
    subj={w for w in df if big(w) and w not in roles and (G.get(w,-1)>=0)}
    under=collections.defaultdict(list)
    for i,f in enumerate(F):
        s=f.split('/')[:-1]
        for k in range(1,len(s)+1):under['/'.join(s[:k])].append(i)
    cache={}
    def shared(d):
        if d in cache:return cache[d]
        depth=d.count('/')+1;cnt=collections.Counter();mine=set(parts(d.rpartition('/')[2]));t=[]
        for i in under[d]:
            dd,b=W[i];h=({y for s in dd[depth:] for y in s}|set(b))&subj-mine
            if h:t.append(h)
            for w in h:cnt[w]+=1
        cache[d]=v=sum(any(df[w]-cnt[w]>=max(2,.3*cnt[w]) for w in h) for h in t)/len(t) if t else 0
        return v
    lab={}
    for i,(d,b) in enumerate(W):
        s=F[i].split('/')[:-1];got=None
        if p['theta']>0:
            for k in range(1,len(s)+1):
                q='/'.join(s[:k])
                if len(under[q])<3 or len(under[q])>.35*n:continue
                w=[x for x in d[k-1] if x in subj]
                if w and shared(q)<=p['theta']:got=max(w,key=lambda w:(df[w],w));break
        if got:lab[i]=got;continue
        ds=[[w for w in x if w in subj] for x in d];ds=[x for x in ds if x];bs=[w for w in b if w in subj]
        c=(ds[0] if ds else bs) if p['order']=='first' else (bs or (ds[-1] if ds else [])) if p['order']=='name' else [w for x in ds for w in x]+bs
        if c:lab[i]=max(c,key=lambda w:(df[w],w))
    if p['small']:
        # a small group whose files carry a bigger one's word joins it
        size=collections.Counter(lab.values())
        for i,w in list(lab.items()):
            if size[w]<p['small']:
                c=[x for x in has[i] if x in subj and size[x]>=p['small']]
                if c:lab[i]=max(c,key=lambda x:(size[x],x))
    size=collections.Counter(lab.values());names={w for w,k in size.items() if k>=3}
    if p['body']:
        # what the code of a file speaks of, among the names of contexts, held against how much everybody does
        idf={w:math.log((n+1)/(1+sum(1 for c in B if c[w]))) for w in names}
        for i in range(n):
            if i in lab and lab[i] in names:continue
            lab.pop(i,None);v={w:B[i][w]*idf[w] for w in names if B[i][w]}
            if v:
                w,x=max(v.items(),key=lambda t:(t[1],t[0]));o=sum(v.values())
                if x>=p['body']*o and x>=p['least']:lab[i]=w
    if p['link']:
        und=[collections.Counter() for _ in F];used=collections.Counter(d for u in U for d in set(u))
        for i,u in enumerate(U):
            for d in set(u):x=1/math.sqrt(len(set(u))*used[d]);und[i][d]+=x;und[d][i]+=x
        for _ in range(3):
            new={}
            for i in range(n):
                if i in lab:continue
                v=collections.Counter()
                for j,x in und[i].items():
                    if j in lab:v[lab[j]]+=x
                if v:
                    w,x=max(v.items(),key=lambda t:(t[1],t[0]))
                    if x>=p['link']*sum(v.values()):new[i]=w
            lab.update(new)
    size=collections.Counter(lab.values())
    return {F[i]:w for i,w in lab.items() if size[w]>=3}
B5=dict(minf=3,common=.35,len=2,roles=1,theta=0,order='first',small=0,body=0,least=0,link=0)
def run5(a):
    name,p=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    lab=pick5(F,U,G,bodies(name) if p['body'] else None,p)
    return b,r,ari(lab,T,False),ari(lab,T,True),sum(f in lab for f in T)/len(T),len(set(lab.values())),len(set(T.values()))
if __name__=='__main__':
    names=sorted(os.listdir('mat'))
    P=[('no roles list',dict(roles=0)),('roles',{}),('roles theta.5',dict(theta=.5)),('roles most',dict(order='most')),('roles name',dict(order='name'))]
    P+=[(f'roles small{s}',dict(small=s)) for s in(6,10,20)]
    P+=[(f'roles body{b}',dict(body=b)) for b in(.2,.35,.5)]
    P+=[(f'roles link{l}',dict(link=l)) for l in(.3,.5,.7)]
    P+=[('roles theta.5 small10 body.35',dict(theta=.5,small=10,body=.35)),('roles theta.5 small10 link.5',dict(theta=.5,small=10,link=.5)),('all',dict(theta=.5,small=10,body=.35,link=.5)),('all common.25',dict(theta=.5,small=10,body=.35,link=.5,common=.25)),('all common.5',dict(theta=.5,small=10,body=.35,link=.5,common=.5))]
    trial4(P,names,fn=run5,base=B5)
