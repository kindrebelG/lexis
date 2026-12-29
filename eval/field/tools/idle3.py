import sys,json,re,os,subprocess,warnings;warnings.filterwarnings('ignore')
sys.path.insert(0,'code')
import io,contextlib
with contextlib.redirect_stdout(io.StringIO()):
    from idle2 import R,twice,dirn,ent,names
from levels import auc
import numpy as np
from sklearn.linear_model import LogisticRegression;from sklearn.preprocessing import StandardScaler;from sklearn.pipeline import make_pipeline
M={}
def mods(r):
    if r not in M:
        p=next((f'{x}/{r}' for x in('dev','sealed','sealed2','sealed3','sealed4') if os.path.isdir(f'{x}/{r}')),None)
        d=json.loads(subprocess.run(['/tmp/code/lexis/target/release/lexis','scan',p,'--json','-','-q'],capture_output=True,text=True).stdout)
        M[r]=({m['path']:m for m in d['modules']},{f['path']:f for f in d['files']})
    return M[r]
A=lambda m,k:(m or {}).get('altitude') if (m or {}).get('altitude') is not None else k
def more(x):
    c=x[2];k=c['kind'];m,f=mods(x[1]);ex=[e for e in c['exhibits'] if e.get('path')]
    if k=='written-twice':
        d=twice(x);d={q:d[q] for q in('inside','lines','copies','differ','many','users','minusers','near')};d['lines']=np.log1p(d['lines']);d['users']=np.log1p(d['users']);d['minusers']=np.log1p(d['minusers'])
        d['alt']=np.mean([A(f.get(e['path']),.3) for e in ex] or [.3]);d['mix']=np.mean([bool((f.get(e['path']) or {}).get('mixes')) for e in ex] or [0]);return d
    sub=c['subject'].rstrip('/')
    if k=='against-the-grain':
        g=re.search(r'by (\S+?)/? \(',c['says']);o=g.group(1).rstrip('/') if g else '';d=dirn(x)
        d={q:d[q] for q in('back','shared','exhibits','links','size')};d['links']=np.log1p(d['links']);d['size']=np.log1p(d['size'])
    else:
        ps=[p.rstrip('/') for p in re.split(r' and |, ',c['subject'])];sub,o=(ps+[''])[:2];d=ent(x);d['least']=np.log1p(d['least']);d['most']=np.log1p(d['most'])
    a,b=A(m.get(sub),.3),A(m.get(o),.3);d['alt used']=a;d['alt diff']=a-b;d['absdiff']=abs(a-b)
    prefix=os.path.commonpath([sub,o]) if o else os.path.dirname(sub)
    # how far below the fork of the collection
    all_=[p for p in m if m[p]['depth']];d['inner']=sum(1 for i in range(1,len(prefix.split('/'))+1) if len([1 for q in m if m[q]['parent'] is not None and os.path.dirname(q)=='/'.join(prefix.split('/')[:i])])>1) if prefix else 0
    d['wiring']=np.mean([bool(re.search(r'(^|/)(main|index|app|mod|__init__|settings|config|routes?|urls)\.',e['path'].lower())) for e in ex] or [0])
    d['testish']=np.mean([bool(re.search(r'mock|test|seed|fixture|migrat|example|demo',e['path'].lower())) for e in ex] or [0]);return d
if __name__=='__main__':
    for kind in('written-twice','against-the-grain','entangled'):
        S=[(x,more(x)) for x in R if x[2]['kind']==kind];K=list(S[0][1]);X=np.array([[float(d.get(k,0)) for k in K] for _,d in S]);y=np.array([x[3]=='true-useful' for x,_ in S]);g=np.array([x[1] for x,_ in S])
        print(kind,len(y),y.sum(),{k:round(auc(list(X[:,i]),list(y)),2) for i,k in enumerate(K)})
        p=np.zeros(len(y))
        for q in set(g):
            t=g==q
            if y[~t].any():p[t]=make_pipeline(StandardScaler(),LogisticRegression(C=.1)).fit(X[~t],y[~t]).predict_proba(X[t])[:,1]
        o=np.argsort(-p);print('  repos held out AUC',round(auc(list(p),list(y)),2),'top share useful',{f'{int(s*100)}%':round(y[o[:int(len(o)*s)]].mean(),2) for s in(.2,.33,.5,.67)})
