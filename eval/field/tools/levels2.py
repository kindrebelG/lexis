"""Altitude and mixing of a lexis build against readers: levels2.py LEXIS LEVELSDIR BASES..."""
import sys;sys.path.insert(0,'code')
from levels import load,spear,auc
rows=load(sys.argv[1],sys.argv[2],sys.argv[3:]);have=[r for r in rows if r['s'] and r['s']['altitude'] is not None];repos=sorted({r['repo'] for r in rows})
print(len(rows),'files,',len(rows)-len(have),'without a level')
print('altitude: pooled',round(spear([r['s']['altitude'] for r in have],[r['level'] for r in have]),2),end=' ');per=[]
for q in repos:
    h=[r for r in have if r['repo']==q];per.append(spear([r['s']['altitude'] for r in h],[r['level'] for r in h]))
print('within',round(sum(per)/len(per),2),' '.join(f'{q}:{c:.2f}' for q,c in zip(repos,per)))
P=[(a,b) for a in have for b in have if a['repo']==b['repo'] and a['level']-b['level']>=2]
print('two levels apart, right order',round(sum((a['s']['altitude']>b['s']['altitude'])+.5*(a['s']['altitude']==b['s']['altitude']) for a,b in P)/len(P),2))
print('mean altitude per level',[round(sum(r['s']['altitude'] for r in have if r['level']==l)/max(1,sum(r['level']==l for r in have)),2) for l in range(5)])
s=[bool(r['s'] and r['s']['mixes']) for r in rows];m=[r['mixes'] for r in rows];n=len(m);tp=sum(a and b for a,b in zip(s,m));po=sum(a==b for a,b in zip(s,m))/n;pe=(sum(s)*sum(m)+(n-sum(s))*(n-sum(m)))/n/n
print('mixes: flags',sum(s),'readers',sum(m),'precision',round(tp/max(1,sum(s)),2),'recall',round(tp/sum(m),2),'agree',round(po,2),'kappa',round((po-pe)/(1-pe),2))
