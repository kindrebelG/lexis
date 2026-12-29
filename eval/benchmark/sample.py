"""Findings that are no planted fault, five a side and repository, drawn by a fixed seed and mixed. sample.py KEY PADS STARTS COPIES OUT.js"""
import json,sys,os,random,re,glob
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../duel/tools'));from grade import hit,norm
K=json.load(open(sys.argv[1]));PADS=sys.argv[2];start=json.load(open(sys.argv[3]));W=sys.argv[4];g=random.Random('benchmark-20-others');items=[];groups=[]
for r in sorted(K):
    both=[]
    for a in 'ab':
        pool={}
        for i in(1,2):
            n=f'b20-{r}-{a}{i}'
            for x in map(json.loads,open(f'{PADS}/{n}.jsonl')):
                if x['what']=='say' and x['at']-start[n]<=60:
                    y=dict(kind=x['kind'],paths=[norm(p) for p in x['paths']])
                    if not any(k['kind']==y['kind'] and hit(k,[y]) for k in K[r]): pool[y['kind'],tuple(y['paths'])]=y
        v=[pool[k] for k in sorted(pool)];g.shuffle(v);both+=[dict(y,side=a) for y in v[:5]]
    g.shuffle(both);G=[]
    for y in both: y.update(id=len(items),repo=r);items.append(y);G.append({k:y[k] for k in('id','kind','paths')})
    groups.append(dict(dir=os.path.join(W,r),items=G))
json.dump(items,open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'others.json'),'w'),indent=1)
js=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'judge.js')).read().replace('/*GROUPS*/[]',json.dumps(groups));open(sys.argv[5],'w').write(js);print(len(items),{a:sum(x['side']==a for x in items) for a in 'ab'})
