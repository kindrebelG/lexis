import sys,os,json,re,math,collections,random,subprocess,tempfile
sys.path.insert(0,'code')
from plant import Repo; from contexts import truth,score
import numpy as np, networkx as nx
LK='/tmp/code/lexis/target/release/examples/links'
KW=set('public private return class import static void new this final null true false string int if else for var let const function def self from func type struct package err nil use pub fn impl async await export interface require end do name value data id get set list map result error options config params args props key index item items string number boolean test'.split())
def parts(w): return [p.lower() for p in re.findall(r'[A-Z]+(?=[A-Z][a-z])|[A-Z]?[a-z]+|[A-Z]+',w) if len(p)>2]
def strip(l,t):
    t=re.sub(r'/\*.*?\*/','',t,flags=re.S);t=re.sub(r'(//|#).*','',t)
    return '\n'.join(x for x in t.split('\n') if not re.match(r'\s*(import|use|using|from|package|namespace|require|\}\s*from|pub use)\b',x))
def load(name,hide):
    r=Repo('dev/'+name);fs=sorted(r.files)
    with tempfile.TemporaryDirectory() as tmp:
        if hide:
            o=fs[:];random.Random(name).shuffle(o);m={}
            for i,f in enumerate(o):
                n=f'f{i:05}{os.path.splitext(f)[1]}';m[n]=f;open(tmp+'/'+n,'w',newline='').write(r.files[f][1])
            L=json.loads(subprocess.run([LK,tmp],capture_output=True,text=True).stdout);L=[(m[a],m[b],n) for a,b,n in L if a in m and b in m]
        else:
            L=json.loads(subprocess.run([LK,r.root],capture_output=True,text=True).stdout);L=[x for x in L if x[0] in r.files and x[1] in r.files]
    W={f:collections.Counter(p for w in re.findall(r'[A-Za-z_]\w+',strip(*r.files[f])) for p in parts(w) if p not in KW) for f in fs}
    return r,fs,L,W
def graph(fs,L,W,wl,ww,k=8,damp=True):
    idx={f:i for i,f in enumerate(fs)};n=len(fs)
    E=collections.Counter()
    indeg=collections.Counter(b for a,b,_ in L)
    for a,b,names in L:
        w=1/ (1+math.log(1+indeg[b])) if damp else 1       # what everybody uses ties nobody
        if damp: w=1/math.sqrt(indeg[b])
        E[tuple(sorted((idx[a],idx[b])))]+=w
    tot=sum(E.values()) or 1
    G=collections.Counter({e:wl*w/tot for e,w in E.items()})
    if ww:
        df=collections.Counter(w for f in fs for w in W[f]);V={w:i for i,w in enumerate(w for w,c in df.items() if 2<=c<=.25*n)}
        M=np.zeros((n,len(V)),np.float32)
        for f in fs:
            for w,c in W[f].items():
                if w in V:M[idx[f],V[w]]=(1+math.log(c))*math.log(n/df[w])
        M/=np.maximum(np.linalg.norm(M,axis=1,keepdims=True),1e-9);S=M@M.T;np.fill_diagonal(S,0)
        K=collections.Counter()
        for i in range(n):
            for j in np.argsort(-S[i],kind='stable')[:k]:
                if S[i,j]>.08:K[tuple(sorted((i,int(j))))]+=float(S[i,j])
        t=sum(K.values()) or 1
        for e,w in K.items():G[e]+=ww*w/t
    return idx,G
def louvain(fs,G,res=1):
    g=nx.Graph();g.add_nodes_from(range(len(fs)));g.add_weighted_edges_from((a,b,w) for (a,b),w in sorted(G.items()))
    return [[fs[i] for i in c] for c in nx.community.louvain_communities(g,resolution=res,seed=1) if len(c)>=3]
def cut(fs,G,res=1,merge=True):
    m=sum(G.values());deg=collections.Counter()
    for (a,b),w in G.items():deg[a]+=w;deg[b]+=w
    adj=collections.defaultdict(list)
    for (a,b),w in G.items():adj[a].append((b,w));adj[b].append((a,w))
    def q(s):
        S=set(s);return sum(w for a in s for b,w in adj[a] if b in S)/2/m-res*(sum(deg[a] for a in s)/2/m)**2
    tree=lambda:collections.defaultdict(tree);root={'f':[],'d':{}}
    for i,f in enumerate(fs):
        t=root
        for p in f.split('/')[:-1]:t=t['d'].setdefault(p,{'f':[],'d':{}})
        t['f'].append(i)
    def best(t):
        allf=list(t['f']);cuts=[];tot=0
        for d in sorted(t['d']):
            f,c,v=best(t['d'][d]);allf+=f;cuts+=c;tot+=v
        if t['f']:cuts.append(t['f']);tot+=q(t['f'])
        one=q(allf)
        return (allf,[allf],one) if one>=tot-1e-12 else (allf,cuts,tot)
    _,cs,_=best(root)
    if merge:
        cs=[set(c) for c in cs]
        d=[sum(deg[a] for a in c) for c in cs]
        of={a:i for i,c in enumerate(cs) for a in c};B=collections.Counter()
        for (a,b),w in G.items():
            if of[a]!=of[b]:B[tuple(sorted((of[a],of[b])))]+=w
        alive=set(range(len(cs)))
        while B:
            (x,y),g=max(((e,w/m-2*res*d[e[0]]*d[e[1]]/(2*m)**2) for e,w in B.items()),key=lambda t:(t[1],-t[0][0],-t[0][1]))
            if g<=0:break
            cs[x]|=cs[y];d[x]+=d[y];alive.discard(y);N=collections.Counter()
            for (a,b),w in B.items():
                a=x if a==y else a;b=x if b==y else b
                if a!=b:N[tuple(sorted((a,b)))]+=w
            B=N
        cs=[cs[i] for i in alive]
    return [[fs[i] for i in c] for c in cs if len(c)>=3]
if __name__=='__main__':
    names=sorted(os.listdir('dev'));T={}
    R=collections.defaultdict(list)
    for name in names:
        rd=json.load(open(f'readings/{name}.json'))
        for hide in (True,False):
            r,fs,L,W=load(name,hide);t=truth(rd,fs)
            for wl,ww in ((0,1),(1,0),(1,1),(2,1)):
                _,G=graph(fs,L,W,wl,ww)
                if not G:continue
                ways={'louv':lambda:louvain(fs,G)} if hide else {'louv':lambda:louvain(fs,G),'cut':lambda:cut(fs,G,merge=False),'cut+m':lambda:cut(fs,G),'cut1.5':lambda:cut(fs,G,1.5,False)}
                for w,fn in ways.items():
                    s=score(fn(),t);R[('hid' if hide else 'vis',w,wl,ww)].append((name[:7],s))
    for k,v in R.items():
        ok=[s for _,s in v if s['P'] is not None];print(k,f"P {np.mean([s['P'] for s in ok]):.2f} >=.8:{sum(s['P']>=.8 for s in ok)} R {np.mean([s['R'] for s in ok]):.2f} ARI {np.mean([s['ari'] for s in ok]):.2f} pur {np.mean([s['pure'] for s in ok]):.2f} n {np.mean([s['groups'] for s in ok]):.0f} |",' '.join(f"{n}:{s['ari']:.2f}/{s['P'] or 0:.2f}" for n,s in v))
