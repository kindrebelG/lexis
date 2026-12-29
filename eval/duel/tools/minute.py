"""One minute in all: only what is on the pad that long after the agent was started counts. minute.py KEY PADS ROUND ANSWERS TRANSCRIPTS|starts.json"""
import json,glob,os,re,sys,random,datetime,collections,statistics as St
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from grade import hit,norm
KEY,LOG,RND,ANS,TR=sys.argv[1:6];K=json.load(open(KEY));ts=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
if TR.endswith('.json'):start=json.load(open(TR))
else:
    start={}
    for f in glob.glob(TR+'/agent-*.jsonl'):
        L=[json.loads(l) for l in open(f)];i=re.search(r'pads/('+RND+r'-[\w.-]+-[ab]\d)',json.dumps(L[:8]))[1];n=next(j for j,x in enumerate(L) if x.get('type')=='assistant');start[i]=max(ts(x['timestamp']) for x in L[:n] if x.get('type')=='user')
    json.dump(start,open(LOG.rstrip('/')+'-starts.json','w'),indent=1)
R=collections.defaultdict(dict);lag=[]
for i,t in start.items():
    m=re.match(RND+r'-(.+)-([ab])(\d)$',i);L=[json.loads(l) for l in open(f'{LOG}/{i}.jsonl')];lag.append(L[0]['at']-t)
    R[m[1],m[2]][int(m[3])]=[(x['at']-t,x['at']-L[0]['at'],dict(kind=x['kind'],paths=[norm(p) for p in x['paths']])) for x in L if x['what']=='say'][:60]
def f(c,r,t,w=0):
    q=[x[2] for x in c if x[w]<=t];return [hit(k,[y for y in q if y['kind']==k['kind']]) for k in K[r]]
def ci(d,scale=1):
    g=random.Random(1);o=sorted(sum(g.choice(d) for _ in d)*scale for _ in range(20000));return f'{sum(d)*scale:+.1f} (95% {o[500]:.1f} to {o[19500]:.1f})'
print(len(start),'runs; first command',round(St.mean(lag),1),'s after the start, at most',round(max(lag),1))
for w,name in((0,'since the start'),(1,'since the first command')):
    for t in(15,30,45,60):
        s={a:{r:St.mean(sum(f(c,r,t,w)) for c in R[r,a].values()) for r in K} for a in'ab'};print(f'{name:24}{t:3} s  with {sum(s["a"].values()):5.1f}  without {sum(s["b"].values()):5.1f}  lead {ci([s["a"][r]-s["b"][r] for r in K])}')
for k in('reversed','tangle','leak','copied-type','copied-directory'):print('  ',k,*(f'{n} {sum(sum(h for h,q in zip(f(c,r,60),K[r]) if q["kind"]==k) for r in K for c in R[r,a].values())/2:.1f}' for a,n in(('a','with'),('b','without'))))
sh={}
for a in'ab':
    B=E=0;per=[];J=[]
    for r in K:
        p,q=(f(R[r,a][i],r,60) for i in(1,2));b=sum(x and y for x,y in zip(p,q));e=sum(x or y for x,y in zip(p,q));B+=b;E+=e;per.append(b/e if e else None)
        A,C=({(x[2]['kind'],x[2]['paths'][0]) for x in R[r,a][i] if x[0]<=60} for i in(1,2));J.append(len(A&C)/max(1,len(A|C)))
    sh[a]=J;C=[c for r in K for c in R[r,a].values()];print('with   ' if a=='a' else 'without','findings',round(St.mean(sum(x[0]<=60 for x in c) for c in C),1),'too late',round(St.mean(sum(x[0]>60 for x in c) for c in C),1),'none in time',sum(all(x[0]>60 for x in c) for c in C),f'| planted, found by both of either {B}/{E} = {B/max(1,E):.0%} | all findings in both {St.mean(J):.0%}')
print('lead in all findings named by both, points',ci([(x-y)*100/len(K) for x,y in zip(sh['a'],sh['b'])]))
o=json.load(open(ANS));o=o['result'] if isinstance(o,dict) else o;o=json.loads(o) if isinstance(o,str) else o;g=collections.defaultdict(list)
for x in o:g[x['repo'],x['lexis']].append(x['r']['grades']['overall'])
for l in(True,False):print('overall grade','with   ' if l else 'without','mean',St.mean(sum((g[r,l] for r in K),[])),'same twice in',sum(g[r,l][0]==g[r,l][1] for r in K),'of',len(K))
