import sys,collections;sys.path.insert(0,'code')
from levels import load
L=sys.argv[1];rows=load(L,'levels-dev',['dev','sealed11']);import json
# how common is each mention in its language, within the repository?
share={}
for r in {x['repo'] for x in rows}:
    F=json.load(open(f'names/{r}.json'))['files'];n=collections.Counter(f['lang'] for f in F);c=collections.Counter((f['lang'],m[0]) for f in F for m in f['mentions'])
    share[r]=(lambda n,c,F:lambda lang,x:c[lang,x]/max(20,n[lang]))(n,c,F);lang={f['path']:f['lang'] for f in F}
    for x in rows:
        if x['repo']==r:x['lang']=lang.get(x['path'])
# all files, mixed or not, need their lists: recompute from names
from graded import grade,split
data={}
for r in share:
    N=json.load(open(f'names/{r}.json'));data[r]=({f['path']:f for f in N['files']},N['words'])
typ={r:collections.Counter(p for f in data[r][0].values() for d in f['declared'] if d[1] in 'tc' for p in set(split(d[0]))) for r in data}
def lists(x,cap):
    F,W=data[x['repo']];f=F.get(x['path'])
    if not f:return 0,0
    b=set(f['bound']);S=M=0
    for name,brought,through,_ in f['mentions']:
        if brought:continue
        g=[]
        for p in split(name):
            z=grade(p,W,3)
            if typ[x['repo']][p]>=8 and W.get(p,[1])[0]==0:z=max(z or 0,3)
            if z is not None:g.append(z)
        if not g:continue
        if max(g)>=3:S+=1
        elif max(g)==0 and through is not None and name not in b and share[x['repo']](f['lang'],name)<cap:M+=1
    return S,M
m=[r['mixes'] for r in rows];n=len(m)
from levels import auc
for cap in(.03,.05,.08,.1,.15,.2,.3,2):
    v=[min(lists(x,cap)) for x in rows];out=[]
    for t in(1,2,3,4,5):
        s=[a>=t for a in v];tp=sum(a and b for a,b in zip(s,m));po=sum(a==b for a,b in zip(s,m))/n;pe=(sum(s)*sum(m)+(n-sum(s))*(n-sum(m)))/n/n;out.append(f'{t}:{sum(s)}/p{tp/max(1,sum(s)):.2f}/r{tp/sum(m):.2f}/k{(po-pe)/(1-pe):.2f}')
    print(cap,'AUC',round(auc(v,m),2),*out)
