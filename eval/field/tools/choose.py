import sys,json,os,collections,math
sys.path.insert(0,'code')
from subj import *
from levels import spear
O=dict(grade=2,max=.25,near=0);L=os.path.abspath('lexis-frozen5');rows=[]
def grade(w,W):return G.get(w,3 if W.get(w,[1])[0]==0 else 0 if W.get(w,[1])[0]==2 else None)
def nmi_like(now,sub):
    # of pairs in one subject, how many are split by the directories' contexts
    a={f:i for i,g in enumerate(now) for f in g};sp=al=0
    for g in sub:
        c=collections.Counter(a[f] for f in g if f in a);n=sum(c.values())
        if n>1:al+=n;sp+=n-max(c.values())
    return sp/al if al else 0
for b,d in SETS+[('sealed5','readings-sealed5')]:
    for fn in sorted(os.listdir(d)):
        r=fn[:-5]
        if not os.path.isdir(f'{b}/{r}') or not os.path.exists(f'names/{r}.json'):continue
        repo=Repo(f'{b}/{r}');T=truth(json.load(open(f'{d}/{fn}')),repo.files)
        if len(set(T.values()))<2:continue
        now,_=groups(L,repo.root,'map');files=sorted(repo.files);sub=subject(r,files,O);W=json.load(open(f'names/{r}.json'))['words']
        # does the innermost directory of a context name a subject?
        named=tot=0
        for g in now:
            ds=[os.path.dirname(f).split('/') for f in g];p=os.path.commonpath([os.path.dirname(f) or '.' for f in g]) if g else ''
            leaf=[w for w in split(p.split('/')[-1])];gr=[grade(w,W) for w in leaf];gr=[z for z in gr if z is not None]
            tot+=len(g);named+=len(g)*(bool(gr) and max(gr)>=2)
        S,U=score(now,T),score(sub,T);n=len(files)
        rows.append(dict(r=r,set=b,now=S['ari'],sub=U['ari'],nP=S['P'] or 0,sP=U['P'] or 0,named=named/max(1,tot),split=nmi_like(now,sub),cover=sum(map(len,sub))/n,Qn=modularity(now,r),Qs=modularity(sub,r),groups=len(sub),big=max(map(len,sub),default=0)/n))
json.dump(rows,open('choose.json','w'))
rows.sort(key=lambda x:x['sub']-x['now'])
for x in rows:print(f"{x['r'][:20]:20} {x['set'][:7]:7} now {x['now']:.2f} sub {x['sub']:.2f} d {x['sub']-x['now']:+.2f} | named {x['named']:.2f} split {x['split']:.2f} cover {x['cover']:.2f} Q {x['Qn']:.2f} {x['Qs']:.2f} ratio {x['Qs']/max(.01,x['Qn']):.2f} big {x['big']:.2f}")
old=[x for x in rows if x['set']!='sealed5']
for k,f in dict(named=lambda x:-x['named'],split=lambda x:x['split'],cover=lambda x:x['cover'],ratio=lambda x:x['Qs']/max(.01,x['Qn']),both=lambda x:x['split']*x['cover'],Qn=lambda x:-x['Qn']).items():
    v=[f(x) for x in old];y=[x['sub']-x['now'] for x in old];best=max((sum((x['sub'] if f(x)>=t else x['now']) for x in old)/len(old),t) for t in v+[9])
    print(k,'rank corr with gain',round(spear(v,y),2),'best cut mean ARI',round(best[0],3),'at',round(best[1],2),'on the new eight',round(sum((x['sub'] if f(x)>=best[1] else x['now']) for x in rows if x['set']=='sealed5')/8,2))
print('now',sum(x['now'] for x in old)/len(old),'oracle',sum(max(x['now'],x['sub']) for x in old)/len(old),'| new eight now',sum(x['now'] for x in rows if x['set']=='sealed5')/8,'sub',sum(x['sub'] for x in rows if x['set']=='sealed5')/8)
