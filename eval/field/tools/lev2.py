import sys;sys.path.insert(0,'code')
from lev import *
M={m:json.load(open(m)) for m,_ in D.values()}
def alt(j,T,p):
    F=j['files'];G={w:v[2] for w,v in j['words'].items()};LAY={w:v[0] for w,v in j['words'].items()};tw=collections.Counter();nt=0;fw=collections.Counter()
    for f in F:
        for d in f['declared']:
            if d[1] in('tc' if not p['fn'] else 'tcf'):
                nt+=1
                for w in set(parts(d[0])):tw[w]+=1
        for w in {x for m in f['mentions'] for x in parts(m[0])}:fw[w]+=1
    nt=nt or 1;n=len(F)
    def grade(w):
        g=G.get(w);k=tw[w]
        if k<p['min']:return g
        if p['spread'] and fw[w]>p['spread']*n and (g or 0)<3:pass
        o=min(4,4*(k/nt/p['full'])**p['pow'])
        if g is None:return o if p['plain'] else None
        if p['how']=='max':return max(g,o)
        if p['how']=='lift':return g+(4-g)*o/4*p['lift']
        return max(g,(g+o)/2)
    memo={};out=[]
    for f in F:
        if f['path'] not in T:continue
        s=c=0
        for x in {m[0] for m in f['mentions']}|{d[0] for d in f['declared']}|set(f['bound']):
            g=[]
            for w in parts(x):
                if w not in memo:memo[w]=grade(w)
                if memo[w] is not None:g.append(memo[w])
            if g:s+=(max(g) if p['top'] else sum(g)/len(g));c+=1
        out.append((s/c if c else 1,T[f['path']]))
    return spear(*zip(*out))
B=dict(fn=0,min=3,full=.05,pow=.5,how='max',lift=1,plain=1,top=0,spread=0)
if __name__=='__main__':
    P=[('now-like',dict(min=10**9))]+[(f'{h} full{f} pow{q}',dict(how=h,full=f,pow=q)) for h in('max','half','lift') for f in(.02,.05,.1,.2) for q in(.5,1)]
    P+=[('max .05 noplain',dict(plain=0)),('max .05 with functions',dict(fn=1)),('max .05 best word',dict(top=1)),('now best word',dict(min=10**9,top=1)),('max .05 min6',dict(min=6)),('lift .5',dict(how='lift',lift=.5)),('lift noplain',dict(how='lift',plain=0)),('lift functions',dict(how='lift',fn=1))]
    for l,p in P:
        r={k:alt(M[m],T,{**B,**p}) for k,(m,T) in D.items()};a=[v for (s,_),v in r.items() if s=='dev'];b=[v for (s,_),v in r.items() if s!='dev']
        print(f'{l:26} dev {sum(a)/len(a):.3f} round5 {sum(b)/len(b):.3f} all {sum(a+b)/len(a+b):.3f}  pocketbase {r["sealed-5","pocketbase"]:.2f} openmrs {r["sealed-5","openmrs-core"]:.2f} netbox {r["dev","netbox"]:.2f}')
