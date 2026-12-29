import sys,json,math,collections
sys.path.insert(0,'code')
from graded import R,G,grade,split,auc,repos,spear
import numpy as np
A=[];B=[]
for r in('v2','saleor','killbill'):
  a={x['id']:x['mixes'] for x in json.load(open(f'levels-dev/{r}.levels.json'))};b={x['id']:x['mixes'] for x in json.load(open(f'levels-again/{r}.levels.json'))}
  A+=[a[i] for i in a];B+=[b[i] for i in a]
print('one rater predicting the other: AUC',round(auc(B,A),2),round(auc(A,B),2))
feats=[]
for r,lev,mx,f,df,n,W,typ in R:
    nm=[m for m in f['mentions'] if not m[1]];bound=set(f['bound'])
    def g(x):
        v=[grade(p,W,3) for p in split(x)];v=[z for z in v if z is not None];return v
    biz=[m[0] for m in nm if any(z>=3 for z in g(m[0]))];mach=[m[0] for m in nm if g(m[0]) and max(g(m[0]))==0]
    thr=[m for m in nm if m[2] is not None];mthr=[m for m in thr if g(m[0]) and max(g(m[0]))==0 and m[0] not in bound];bthr=[m for m in thr if any(z>=3 for z in g(m[0]))]
    fn=sum(1 for d in f['declared'] if d[1] in 'fc')
    subj=[x for x in biz if typ[max(split(x),key=len)]>=2]
    x={'biz':len(biz),'mach':len(mach),'min':min(len(biz),len(mach)),'geo':math.sqrt(len(biz)*len(mach)),'min thr':min(len(bthr),len(mthr)),'bthr':len(bthr),'mthr':len(mthr),'min(biz,mthr)':min(len(biz),len(mthr)),'harm share':2*min(len(biz),len(mach))/max(1,len(nm)),'names':len(nm),'thr share':len(thr)/max(1,len(nm)),'lines':f['lines'],'subj*mthr':math.sqrt(len(subj)*len(mthr)),'uses':len(f['uses']),'fn':fn,'per line':len(nm)/f['lines']}
    feats.append(x)
m=[r[2] for r in R];reps=np.array([r[0] for r in R])
for k in feats[0]:
    v=[x[k] for x in feats];w=[auc([a for a,q in zip(v,reps) if q==z],[a for a,q in zip(m,reps) if q==z]) for z in repos]
    print(f'{k:16} {auc(v,m):.2f} within {np.nanmean(w):.2f}')
from sklearn.linear_model import LogisticRegression;from sklearn.preprocessing import StandardScaler;from sklearn.pipeline import make_pipeline
X=np.array([[math.log1p(x[k]) for k in x] for x in feats]);y=np.array(m);p=np.zeros(len(y))
for q in repos:
    t=reps==q;p[t]=make_pipeline(StandardScaler(),LogisticRegression(C=.05)).fit(X[~t],y[~t]).predict_proba(X[t])[:,1]
print('learnt, repos held out',round(auc(list(p),m),2))
for lang in sorted({r[3]['lang'] for r in R}):print(lang,sum(r[3]['lang']==lang for r in R),round(np.mean([r[2] for r in R if r[3]['lang']==lang]),2),end='; ')
print()
v=[x['min(biz,mthr)'] for x in feats]
for t in(2,3,4,5,6,8,10,12,15):
    s=[a>=t for a in v];tp=sum(a and b for a,b in zip(s,m));po=sum(a==b for a,b in zip(s,m))/len(m);pe=(sum(s)*sum(m)+(len(m)-sum(s))*(len(m)-sum(m)))/len(m)**2
    print('at least',t,'flags',sum(s),'precision',round(tp/max(1,sum(s)),2),'recall',round(tp/sum(m),2),'kappa',round((po-pe)/(1-pe),2))
