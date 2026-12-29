"""Word weights learnt from readers' levels, no model. Every repository is scored by weights that never saw it, and the settings are chosen without it too."""
import json,glob,os,re,sys,subprocess,collections,numpy as np
sys.path.insert(0,'/tmp/code/lexis/eval/field/tools')
F='../repos/';L='/tmp/code/lexis/eval/field/levels/'
def rk(v):
    v=np.asarray(v,float);u=np.sort(v);return (np.searchsorted(u,v,'left')+np.searchsorted(u,v,'right')-1)/2
def sp(a,b):
    a,b=rk(a),rk(b);return float(np.corrcoef(a,b)[0,1]) if a.std() and b.std() else 0.
def sing(w):
    if len(w)>3 and w.endswith('ies'):return w[:-3]+'y'
    return w[:-1] if len(w)>3 and w.endswith('s') and not w.endswith(('ss','us','is')) else w
D=[]
for s in('dev','sealed-5','round-8'):
    for f in sorted(glob.glob(L+s+'/*.files.json')):
        r=os.path.basename(f)[:-11];lv={x['id']:x['level'] for x in json.load(open(f.replace('.files','.levels')))}
        S={x['path']:x['altitude'] for x in json.loads(subprocess.run(['/tmp/code/lexis/target/release/lexis','scan',F+r,'--json','-','-q'],capture_output=True,text=True).stdout)['files']}
        for x in json.load(open(f)):
            p=F+r+'/'+x['path']
            if os.path.isfile(p):
                names=set(re.findall(r'[A-Za-z_]\w+',open(p,errors='replace').read()))
                D.append((s,r,collections.Counter(sing(w.lower()) for n in names for w in re.findall(r'[A-Z]+(?![a-z])|[A-Z]?[a-z]+',n) if len(w)>1),S.get(x['path']),lv[x['id']]))
g=np.array([d[1] for d in D]);y=np.array([d[4] for d in D],float);al=np.array([np.nan if d[3] is None else d[3] for d in D],float)
rs=list(dict.fromkeys(g));se={d[1]:d[0] for d in D}
rep=collections.defaultdict(set)
for d in D:
    for w in d[2]:rep[w].add(d[1])
def cen(X):
    X=X.copy()
    for r in rs:X[g==r]-=X[g==r].mean(0)
    return X
def feats(k):
    V={w:i for i,w in enumerate(sorted(w for w,s in rep.items() if len(s)>=k))};X=np.zeros((len(D),len(V)))
    for i,d in enumerate(D):
        for w,n in d[2].items():
            if w in V:X[i,V[w]]=np.log1p(n)
        X[i]/=np.linalg.norm(X[i]) or 1
    return cen(X)
A=cen(np.where(np.isnan(al),np.nanmean(al),al)[:,None]);A/=A.std();Y=cen(y[:,None])[:,0]
G={k:feats(k)@feats(k).T*100 for k in(4,8)};a=A@A.T;cfg=[(k,w,l) for k in G for w in(0,1,3) for l in(1,3,10,30)]
def pred(c,tr,te):
    K=G[c[0]]+c[1]*a;return K[np.ix_(te,tr)]@np.linalg.solve(K[np.ix_(tr,tr)]+c[2]*np.eye(tr.sum()),Y[tr])
fold={r:i%6 for i,r in enumerate(rs)};res={}
for r in rs:
    te=g==r;o=[q for q in rs if q!=r];tot=collections.Counter()
    for f in range(6):
        hold=[q for q in o if fold[q]==f];tr=np.isin(g,[q for q in o if fold[q]!=f])
        for c in cfg:
            for q in hold:tot[c]+=sp(pred(c,tr,g==q),y[g==q])
    c=max(cfg,key=lambda c:tot[c]);res[r]=(sp(pred(c,~te,te),y[te]),sp(np.nan_to_num(al[te],nan=np.nanmean(al)),y[te]),c)
for s in('dev','sealed-5','round-8',None):
    v=[res[r][:2] for r in rs if s in(None,se[r])];print(s or 'all 30','learnt %.3f lexis %.3f'%tuple(np.mean(v,0)))
d=np.array([res[r][0]-res[r][1] for r in rs]);b=np.random.default_rng(1).choice(d,(10000,len(d))).mean(1);print('gain %.3f, 95%% %.3f to %.3f, better on %d of %d'%(d.mean(),*np.percentile(b,[2.5,97.5]),(d>0).sum(),len(d)),collections.Counter(res[r][2] for r in rs).most_common(2))
