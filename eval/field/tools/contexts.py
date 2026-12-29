"""Do groups of files match the contexts independent readers drew, when every path is hidden?
contexts.py LEXIS REPOS READINGS MODE[check|scan|map] [repo...]   (prefix MODE with + to leave paths visible)"""
import collections,json,os,random,subprocess,sys,tempfile
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from plant import Repo,read
def truth(reading,files):
    ctx=[(p.rstrip('/'),c['name']) for c in reading['contexts'] for p in c['paths']]+[(p.rstrip('/'),None) for s in reading.get('shared',[]) for p in (s['paths'] if isinstance(s,dict) and 'paths' in s else [s['path']] if isinstance(s,dict) and 'path' in s else [s] if isinstance(s,str) else [])]
    out={}
    for f in files:
        hit=[(len(p),n) for p,n in ctx if f==p or f.startswith(p+'/')]
        if hit and max(hit,key=lambda h:h[0])[1]: out[f]=max(hit,key=lambda h:h[0])[1]
    return out
def groups(exe,root,mode):
    if mode=='check':
        d=json.loads(subprocess.run([exe,'check',root,'--json'],capture_output=True,text=True).stdout)
        return [[f['path'] for f in c['files']] for c in d['contexts']],d['verdict']['answer']
    if mode=='scan':
        d=json.loads(subprocess.run([exe,'scan',root,'--json','-','-q'],capture_output=True,text=True).stdout)
        return [[d['files'][i]['path'] for i in c['files']] for c in d['contexts']],''
    d=json.loads(subprocess.run([exe,'audit',root,'--json'],capture_output=True,text=True).stdout)
    return [c['files'] for c in d['contexts']],''
def score(gs,T):
    lab={f:i for i,g in enumerate(gs) for f in g if f in T}
    c2=lambda n:n*(n-1)//2
    both=sum(c2(n) for n in collections.Counter((lab[f],T[f]) for f in lab).values())
    said=sum(c2(n) for n in collections.Counter(lab.values()).values())
    true=sum(c2(n) for n in collections.Counter(T[f] for f in lab).values());alltrue=sum(c2(n) for n in collections.Counter(T.values()).values())
    n=c2(len(lab));e=said*true/n if n else 0;ari=(both-e)/((said+true)/2-e) if n and (said+true)/2!=e else 0
    pure=sum(max(collections.Counter(T[f] for f in g if f in T).values(),default=0) for g in gs)
    base=true/n if n else 0
    return dict(P=both/said if said else None,base=base,R=both/alltrue if alltrue else 0,ari=ari,pure=pure/max(1,len(lab)),cover=len(lab)/max(1,len(T)),groups=len(gs))
if __name__=='__main__':
    exe,repos,readings,mode=sys.argv[1:5]
    names=sys.argv[5:] or sorted(f[:-5] for f in os.listdir(readings));rows=[]
    for name in names:
        repo=Repo(os.path.join(repos,name));T=truth(json.load(open(f'{readings}/{name}.json')),repo.files)
        if len(set(T.values()))<2:print(name,'fewer than two contexts');continue
        if mode[0]=='+': gs,v=groups(exe,repo.root,mode[1:])
        else:
            order=sorted(repo.files);random.Random(name).shuffle(order)
            with tempfile.TemporaryDirectory() as tmp:
                was={}
                for i,f in enumerate(order):
                    new=f'f{i:05}{os.path.splitext(f)[1]}';was[new]=f;open(os.path.join(tmp,new),'w',encoding='utf-8',newline='').write(repo.files[f][1])
                gs,v=groups(exe,tmp,mode);gs=[[was[f] for f in g if f in was] for g in gs]
        r=score(gs,T);rows.append(r)
        print(f"{name[:26]:26} contexts {len(set(T.values())):3} files {len(T):5} | {v[:12]:12} groups {r['groups']:3} cover {r['cover']:.2f}  P {r['P'] if r['P'] is None else round(r['P'],2)} (chance {r['base']:.2f}) R {r['R']:.2f} ARI {r['ari']:.2f} purity {r['pure']:.2f}")
    ok=[r for r in rows if r['P'] is not None]
    if ok:print(f"{mode}: proposes {len(ok)}/{len(rows)}  P {sum(r['P'] for r in ok)/len(ok):.2f}  P>=.8 in {sum(r['P']>=.8 for r in ok)}  ARI {sum(r['ari'] for r in ok)/len(ok):.2f} purity {sum(r['pure'] for r in ok)/len(ok):.2f} cover {sum(r['cover'] for r in ok)/len(ok):.2f}")
