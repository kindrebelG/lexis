"""Try ways of drawing contexts on exported material. No repository is opened but for its file list."""
import json,os,sys,re,collections,math,random
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0,'code')
from contexts import truth
R={'dev':'readings','sealed':'readings-sealed','sealed2':'readings-sealed2','sealed5':'readings-sealed5','sealed6':'readings-sealed6'}
def sing(w):
    if len(w)>3 and w.endswith('ies'):return w[:-3]+'y'
    if len(w)>3 and w.endswith('s') and not w.endswith(('ss','us','is')):return w[:-1]
    return w
def parts(s):return [sing(x.lower()) for x in re.findall(r'[A-Z]+(?![a-z])|[A-Z]?[a-z]+',s)]
def load(name):
    b,r=name[:-5].split('@',1);j=json.load(open('mat/'+name));F=[f['path'] for f in j['files']]
    T=truth(json.load(open(f'{R[b]}/{r}.json')),F)
    G={w:(v[2] if v[2] is not None else -1) for w,v in j['words'].items()}
    ln=[sum(1 for d in f['declared']) for f in j['files']]
    return b,r,F,[f['uses'] for f in j['files']],G,T,[f['declared'] for f in j['files']]
def ari(lab,T,strict):
    """strict: a file that was placed nowhere is a group of its own"""
    fs=[f for f in T if strict or f in lab];c2=lambda n:n*(n-1)/2
    L={f:lab.get(f,('single',f)) for f in fs}
    both=sum(c2(n) for n in collections.Counter((L[f],T[f]) for f in fs).values());said=sum(c2(n) for n in collections.Counter(L.values()).values());true=sum(c2(n) for n in collections.Counter(T[f] for f in fs).values())
    n=c2(len(fs));e=said*true/n if n else 0;m=(said+true)/2
    return (both-e)/(m-e) if n and m!=e else 0
def louvain(E,res=1.0):
    """E: list of dicts (weighted, symmetric). Deterministic order. -> label per node"""
    n=len(E);node=list(range(n));cur=E
    while True:
        N=len(cur);k=[sum(e.values())+e.get(i,0) for i,e in enumerate(cur)];m2=sum(k) or 1;com=list(range(N));tot=k[:];moved_any=False
        for _ in range(20):
            moved=0
            for i in range(N):
                if not cur[i]:continue
                w=collections.defaultdict(float)
                for j,x in cur[i].items():
                    if j!=i:w[com[j]]+=x
                a=com[i];tot[a]-=k[i];best,bv=a,w.get(a,0)-res*tot[a]*k[i]/m2
                for c in sorted(w):
                    v=w[c]-res*tot[c]*k[i]/m2
                    if v>bv+1e-12:best,bv=c,v
                tot[best]+=k[i]
                if best!=a:com[i]=best;moved+=1
            if moved:moved_any=True
            if moved<=N*0.001:break
        ids={c:i for i,c in enumerate(sorted(set(com)))};com=[ids[c] for c in com]
        node=[com[c] for c in node]
        if not moved_any or len(ids)==N:return node
        nx=[collections.defaultdict(float) for _ in ids]
        for i,e in enumerate(cur):
            for j,x in e.items():
                if i==j:nx[com[i]][com[i]]+=x
                elif com[i]==com[j]:nx[com[i]][com[i]]+=x/2
                else:nx[com[i]][com[j]]+=x
        cur=[dict(e) for e in nx]
def draw(F,U,G,p):
    n=len(F);W=[]
    for f in F:
        d,_,b=f.rpartition('/');dw=[x for s in d.split('/') for x in parts(s)];bw=parts(b.split('.')[0]);W.append((set(dw),set(bw)))
    df=collections.Counter(w for a,b in W for w in a|b)
    ok={w for w,c in df.items() if len(w)>2 and c>=p['minf'] and c<=p['common']*n and G.get(w,-1)>=p['grade']}
    ids={w:n+i for i,w in enumerate(sorted(ok))};E=[collections.defaultdict(float) for _ in range(n+len(ids))]
    for i,(a,b) in enumerate(W):
        ws=(a|b)&ok
        if not ws:continue
        s={w:(p['g4'] if G[w]>=4 else p['g3'] if G[w]>=3 else p['g2'])*(p['name'] if w in b else 1)*(p['dir'] if w in a else 1)/df[w]**p['idf'] for w in ws};t=sum(s.values())
        for w,x in s.items():
            E[i][ids[w]]+=x/t;E[ids[w]][i]+=x/t
    if p['link']:
        U2=[set(u) for u in U];used=collections.Counter(d for u in U2 for d in u)
        for i,u in enumerate(U2):
            for d in u:
                x=p['link']/math.sqrt(len(u)*used[d])
                E[i][d]+=x;E[d][i]+=x
    if p['place']:
        by=collections.defaultdict(list)
        for i,f in enumerate(F):by[f.rpartition('/')[0]].append(i)
        for d,fs in by.items():
            if 2<=len(fs):
                E.append(collections.defaultdict(float));k=len(E)-1
                for i in fs:E[i][k]+=p['place'];E[k][i]+=p['place']
    com=louvain([dict(e) for e in E],p['res'])
    size=collections.Counter(com[:n])
    return {F[i]:com[i] for i in range(n) if E[i] and size[com[i]]>=3},ids,com
BASE=dict(minf=3,common=.25,grade=2,g4=1,g3=1,g2=1,name=1,dir=1,idf=0,link=0,place=0,res=1)
def run(a):
    name,p=a;b,r,F,U,G,T,D=load(name)
    if len(set(T.values()))<2:return None
    lab,_,_=draw(F,U,G,p);inT=sum(f in lab for f in T)/len(T)
    return b,r,ari(lab,T,False),ari(lab,T,True),inT,len(set(lab.values())),len(set(T.values()))
def trial(ps,names):
    with ProcessPoolExecutor(6) as ex:
        for label,p in ps:
            o=[x for x in ex.map(run,[(n,{**BASE,**p}) for n in names]) if x];m=lambda i,S=None:sum(x[i] for x in o if S is None or x[0]==S)/max(1,sum(1 for x in o if S is None or x[0]==S))
            print(f"{label:46} ARI {m(2):.3f} strict {m(3):.3f} cover {m(4):.2f} groups {m(5):.0f}/{m(6):.0f}",' '.join(f"{s}:{m(3,s):.2f}" for s in R if any(x[0]==s for x in o)),flush=True)
if __name__=='__main__':
    names=[n for n in sorted(os.listdir('mat')) if not n.startswith('sealed6@')]
    ps=[('words',{}),('words idf.5',dict(idf=.5)),('subject heavier',dict(g4=3,g3=2,idf=.5)),('+link',dict(g4=3,g3=2,idf=.5,link=1)),('+link .3',dict(g4=3,g3=2,idf=.5,link=.3)),('+place .3',dict(g4=3,g3=2,idf=.5,place=.3)),('+link.3+place.3',dict(g4=3,g3=2,idf=.5,link=.3,place=.3)),('all, dir2',dict(g4=3,g3=2,idf=.5,link=.3,place=.3,dir=2)),('all, res.5',dict(g4=3,g3=2,idf=.5,link=.3,place=.3,res=.5)),('all, res2',dict(g4=3,g3=2,idf=.5,link=.3,place=.3,res=2))]
    trial(ps,names)
