"""Taking findings by number, held against a round without it. taken.py KEY PADS ROUND TRANSCRIPTS|starts.json NUMBERS OLDPADS OLDROUND OLDSTARTS.json"""
import json,glob,os,re,sys,random,datetime,collections,statistics as St
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from grade import hit,norm
KEY,LOG,RND,TR,NUM,OLOG,ORND,OST=sys.argv[1:9];K=json.load(open(KEY));ts=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
KINDS=['reversed','tangle','leak','copied-type','copied-directory']
if TR.endswith('.json'):start=json.load(open(TR))
else:
    start={}
    for f in glob.glob(TR+'/agent-*.jsonl'):
        L=[json.loads(l) for l in open(f)];i=re.search(r'pads/('+RND+r'-[\w.-]+-[ab]\d)',json.dumps(L[:8]))[1]
        n=next(j for j,x in enumerate(L) if x.get('type')=='assistant');start[i]=max(ts(x['timestamp']) for x in L[:n] if x.get('type')=='user')
    json.dump(start,open(LOG.rstrip('/')+'-starts.json','w'),indent=1)
def load(log,rnd,st):
    R=collections.defaultdict(dict)
    for i,t in st.items():
        m=re.match(rnd+r'-(.+)-a(\d)$',i)
        if m:R[m[1]][int(m[2])]=[(x['at']-t,x.get('number'),dict(kind=x['kind'],paths=[norm(p) for p in x['paths']])) for x in map(json.loads,open(f'{log}/{i}.jsonl')) if x['what']=='say'][:60]
    return R
def found(c,r,t):return [any(hit(k,[y]) for s,_,y in c if s<=t and y['kind']==k['kind']) for k in K[r]]
def ci(d):
    g=random.Random(1);o=sorted(sum(g.choice(d) for _ in d) for _ in range(20000));return f'{sum(d):+.1f} (95% {o[500]:.1f} to {o[19500]:.1f})'
new=load(LOG,RND,start);old=load(OLOG,ORND,json.load(open(OST)))
for t in(15,30,45,60):
    a,b=({r:St.mean(sum(found(c,r,t)) for c in R[r].values()) for r in K} for R in(new,old));print(f'{t} s: by number {sum(a.values()):.1f}, before {sum(b.values()):.1f}, difference {ci([a[r]-b[r] for r in K])}')
items={r:{i:[l.rstrip('\n').split('\t') for l in open(f'{NUM}/{RND}-{r}-a{i}.tsv')] for i in new[r]} for r in K}
offered=lambda x:[y for y in x if y[1] in KINDS]
print('items on the page of the five kinds',St.mean(len(offered(items[r][i])) for r in K for i in new[r]),'| taken by number',St.mean(sum(x[1] is not None for x in new[r][i]) for r in K for i in new[r]),'| written out',St.mean(sum(x[1] is None for x in new[r][i]) for r in K for i in new[r]))
sh=[sum(x[1] is not None for x in new[r][i])/len(offered(items[r][i])) for r in K for i in new[r]];print('share of the page taken: mean',round(St.mean(sh),2),'least',round(min(sh),2),'most',round(max(sh),2))
on=collections.Counter();al=0
for r in K:
    for i in new[r]:
        page=[dict(kind=y[1],paths=y[2:]) for y in offered(items[r][i])];f=found(new[r][i],r,60)
        al+=sum(any(hit(k,[y]) for y in page[:60] if y['kind']==k['kind']) for k in K[r])/2
        for k,h in zip(K[r],f):
            s=any(hit(k,[y]) for y in page if y['kind']==k['kind']);on['shown' if s else 'not shown',h]+=1
print('planted faults, two runs:',{f'{a}: found':f"{on[a,True]}/{on[a,True]+on[a,False]}" for a in('shown','not shown')},'| the first 60 items unread would give',al)
q=[x[0] for r in K for c in new[r].values() for x in c];late=[x[0] for r in K for c in new[r].values() for x in c if x[1] is None];print('median second: by number',round(St.median(x[0] for r in K for c in new[r].values() for x in c if x[1] is not None)),'written out',round(St.median(late)) if late else '-','| last finding',round(St.mean(max(x[0] for x in c) for r in K for c in new[r].values())))
