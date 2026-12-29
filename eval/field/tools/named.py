"""Given only the names of contexts, where does each file belong? Deterministic: words of paths, then links, then what the code speaks of."""
import sys;sys.path.insert(0,'code')
from ctx5 import *
STOP=set('and or of the a to in for with other own app general'.split())
def seeds(reading,about):
    out={}
    for c in reading['contexts']:
        w=[x for x in parts(c['name']) if x not in STOP]
        extra=[x for x in parts(c.get('about','')) if x not in STOP and len(x)>3] if about else []
        out[c['name']]=(set(w),set(extra)-set(w))
    return out
def place(F,U,B,S,p):
    n=len(F);W=words_of(F);df=collections.Counter(w for d,b in W for w in {y for s in d for y in s}|set(b))
    inn=collections.Counter(w for a,e in S.values() for w in a|(e if p['about'] else set()))
    val={}
    for c,(a,e) in S.items():
        for w in a:val[c,w]=1/inn[w]
        if p['about']:
            for w in e:val[c,w]=p['about']/inn[w]
    by=collections.defaultdict(list)
    for (c,w),v in val.items():
        if df[w]<=p['common']*n:by[w].append((c,v*math.log(n/max(1,df[w]))))
    P=[]
    for d,b in W:
        v=collections.Counter()
        for k,s in enumerate(d):
            for w in set(s):
                for c,x in by.get(w,()):v[c]+=x*p['dir']
        for w in set(b):
            for c,x in by.get(w,()):v[c]+=x*p['name']
        P.append(v)
    if p['body']:
        cnt=collections.Counter(w for c in B for w in c)
        for i in range(n):
            t=sum(B[i].values()) or 1;v=collections.Counter()
            for (c,w),x in val.items():
                if B[i][w]:v[c]+=x*B[i][w]/t*math.log((n+1)/(1+cnt[w]))
            m=sum(v.values())
            for c,x in v.items():P[i][c]+=p['body']*x/m
    und=[collections.Counter() for _ in F];used=collections.Counter(d for u in U for d in set(u))
    for i,u in enumerate(U):
        for d in set(u):x=1/math.sqrt(len(set(u))*used[d]);und[i][d]+=x;und[d][i]+=x
    dirs=collections.defaultdict(list)
    for i,f in enumerate(F):dirs[f.rpartition('/')[0]].append(i)
    cur=[{c:x/sum(v.values()) for c,x in v.items()} if v else {} for v in P];own=[dict(v) for v in cur]
    for _ in range(p['rounds']):
        dm={d:collections.Counter() for d in dirs}
        for d,fs in dirs.items():
            for i in fs:
                for c,x in cur[i].items():dm[d][c]+=x/len(fs)
        nx=[]
        for i,f in enumerate(F):
            v=collections.Counter()
            for c,x in own[i].items():v[c]+=x*p['self']
            t=sum(und[i].values())
            if t:
                for j,x in und[i].items():
                    for c,y in cur[j].items():v[c]+=p['link']*x/t*y
            for c,y in dm[f.rpartition('/')[0]].items():v[c]+=p['near']*y
            t=sum(v.values());nx.append({c:x/t for c,x in v.items()} if t else {})
        cur=nx
    return {F[i]:max(v.items(),key=lambda t:(t[1],t[0]))[0] for i,v in enumerate(cur) if v and max(v.values())>=p['sure']}
BN=dict(about=0,common=.5,dir=1,name=1,body=0,rounds=0,self=3,link=1,near=1,sure=0)
def reading(b,r,second=False):return json.load(open(f"{'readings-second' if second else R[b]}/{r}.json"))
def runn(a):
    name,p=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    B=bodies(name) if p['body'] else None
    lab=place(F,U,B,seeds(reading(b,r),p['about']),p)
    # files both leave out of every context agree too, but only the reader's are scored, as before
    acc=sum(lab.get(f)==t for f,t in T.items())/len(T)
    x=ari(lab,T,True);y=None
    if b=='sealed6':y=ari(lab,truth(reading(b,r,True),F),True)
    return b,r,x,acc,y
def go(ps,names):
    with ProcessPoolExecutor(6) as ex:
        for l,p in ps:
            o=[x for x in ex.map(runn,[(n,{**BN,**p}) for n in names]) if x];m=lambda v:sum(v)/max(1,len(v))
            print(f"{l:44} strict {m([x[2] for x in o]):.3f} right context {m([x[3] for x in o]):.2f}",' '.join(f"{s}:{m([x[2] for x in o if x[0]==s]):.2f}" for s in R if any(x[0]==s for x in o)),f"| names of one reader, drawing of the other {m([x[4] for x in o if x[4] is not None]):.2f}" if any(x[4] is not None for x in o) else '',flush=True)
if __name__=='__main__':
    names=[n for n in sorted(os.listdir('mat')) if n.split('@')[0] in R and not n.startswith('sealed8@') and os.path.exists(f"{R[n.split('@')[0]]}/{n[:-5].split('@')[1]}.json")]
    P=[('names only',{}),('names, file name x2',dict(name=2)),('names, dirs x2',dict(dir=2)),('names + about .3',dict(about=.3)),('names + spread 3',dict(rounds=3)),('names + spread 10',dict(rounds=10)),('names + about + spread',dict(about=.3,rounds=5)),('names + body',dict(body=.5)),('all',dict(about=.3,body=.5,rounds=5)),('all but about',dict(body=.5,rounds=5)),('all, self 1',dict(about=.3,body=.5,rounds=5,self=1)),('all, near 2',dict(about=.3,body=.5,rounds=5,near=2)),('all, near 0',dict(about=.3,body=.5,rounds=5,near=0))]
    go(P,names)
