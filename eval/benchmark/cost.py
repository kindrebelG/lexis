"""Tokens and tool calls a run, who used lexis, and what each side found of what lexis shows and does not. cost.py TRANSCRIPTS KEY PADS STARTS"""
import json,sys,glob,re,statistics as st,random,collections,os
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../duel/tools'));from grade import hit,norm
T,KEY,PADS,ST=sys.argv[1:5];K=json.load(open(KEY));start=json.load(open(ST));R=collections.defaultdict(lambda:collections.defaultdict(list))
for f in glob.glob(T+'/agent-*.jsonl'):
    L=[json.loads(l) for l in open(f)];i,repo,arm=re.search(r'pads/(b20-([\w.-]+)-([ab])\d)',json.dumps(L[:8])).groups();o={};c=0;u=0;read={}
    for r in L:
        m=r.get('message') or {}
        if r.get('type')=='assistant':
            g=m.get('usage') or {};o[m['id']]=g.get('output_tokens',0);read[m['id']]=g.get('input_tokens',0)+g.get('cache_creation_input_tokens',0)
            for x in m.get('content',[]):
                if x.get('type')=='tool_use': c+=1;u+=bool(re.search(r'bin/lexis',json.dumps(x['input'])))
    P=[json.loads(l) for l in open(f'{PADS}/{i}.jsonl')];say=[dict(kind=x['kind'],paths=[norm(p) for p in x['paths']]) for x in P if x['what']=='say' and x['at']-start[i]<=60][:60]
    h=sum(hit(k,[y for y in say if y['kind']==k['kind']]) for k in K[repo])
    for k,v in dict(out=sum(o.values()),new=sum(read.values()),calls=c,lexis=u,found=h,said=len(say)).items(): R[arm][k].append((repo,v))
for a,n in(('a','with'),('b','without')):print(n,{k:round(st.mean(x for _,x in v),1) for k,v in R[a].items()},'runs',len(R[a]['out']),'output tokens a fault',round(sum(x for _,x in R[a]['out'])/sum(x for _,x in R[a]['found'])))
g=random.Random(1);by=lambda a:{r:st.mean(x for q,x in R[a]['out'] if q==r) for r in K};A,B=by('a'),by('b');s=sorted(1-sum(A[r] for r in p)/sum(B[r] for r in p) for p in([g.choice(list(K)) for _ in K] for _ in range(20000)));print('fewer output tokens',f'{1-sum(A.values())/sum(B.values()):.0%} (95% {s[500]:.0%} to {s[19500]:.0%})')
