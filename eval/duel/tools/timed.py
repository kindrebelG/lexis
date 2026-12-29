"""python3 -I tools/timed.py KEY.json LOG_DIR ROUND SECONDS [ANSWERS.json]: found by the second, and how steady that is.

Findings are read from the stamped pads (box8.py), never from what an agent says afterwards."""
import sys,os,json,glob,re,collections,random,itertools,statistics as S
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from grade import hit,norm
key=json.load(open(sys.argv[1]));rnd,box=sys.argv[3],float(sys.argv[4])
runs={}
for f in glob.glob(os.path.join(sys.argv[2],rnd+'-*.jsonl')):
    m=re.match(rnd+r'-(.+)-([ab])(\d+)\.jsonl$',os.path.basename(f));L=[json.loads(l) for l in open(f)]
    runs[m[1],m[2],int(m[3])]=[(x['at']-L[0]['at'],dict(kind=x['kind'],paths=x['paths'])) for x in L if x['what']=='say'][:40]
planted=lambda r:[k for k in key[r] if not k.get('none')]
def found(run,repo,t):
    F=[f for at,f in run if at<=t];return frozenset(i for i,k in enumerate(planted(repo)) if hit(k,[f for f in F if f['kind']==k['kind']]))
repos=sorted({r for r,_,_ in runs});reps=lambda r,a:[runs[k] for k in sorted(runs) if k[:2]==(r,a)]
mean=lambda v:sum(v)/len(v) if v else float('nan')
total=sum(len(planted(r)) for r in repos)
print(f'{len(runs)} runs, {len(repos)} copies, {total} planted faults')
print('found on average by second   with  without')
for t in [box*i/8 for i in range(1,9)]:print(f'{t:26.0f}{sum(mean([len(found(x,r,t)) for x in reps(r,"a")]) for r in repos):8.1f}{sum(mean([len(found(x,r,t)) for x in reps(r,"b")]) for r in repos):8.1f}')
def boot(d,seed=1):
    rng=random.Random(seed);b=sorted(sum(rng.choice(d) for _ in d) for _ in range(20000));return f'{sum(d):.1f}, 95% {b[500]:.1f} to {b[19500]:.1f}'
own=collections.defaultdict(list)
for r in repos:own[re.sub(r'-\d$','',r)].append(r)
for t in (box/2,box):print(f'lead at {t:.0f}s, by repository:',boot([sum(mean([len(found(x,r,t)) for x in reps(r,'a')])-mean([len(found(x,r,t)) for x in reps(r,'b')]) for r in rs) for rs in own.values()]))
kinds=['reversed','tangle','leak','copied-type','copied-directory']
for k in kinds:
    n=lambda a:sum(mean([sum(planted(r)[i]['kind']==k for i in found(x,r,box)) for x in reps(r,a)]) for r in repos)
    print(f'  {k:18}{n("a"):6.1f}{n("b"):6.1f} of {sum(p["kind"]==k for r in repos for p in planted(r))}')
print('steadiness between runs of one copy          with  without')
def pairs(r,a):return list(itertools.combinations(reps(r,a),2))
def row(name,fn,digits=2):
    v={a:[fn(r,a) for r in repos if len(reps(r,a))>1] for a in 'ab'};print(f'  {name:42}'+''.join(f'{mean([x for x in v[a] if x is not None and x==x]):8.{digits}f}' for a in 'ab'));return v
sd=row('spread of the score (sd, less is steadier)',lambda r,a:S.stdev([len(found(x,r,box)) for x in reps(r,a)]))
same=row('planted faults with the same outcome',lambda r,a:mean([1-len(found(x,r,box)^found(y,r,box))/len(planted(r)) for x,y in pairs(r,a)]))
def both(x,y,r):
    x,y=found(x,r,box),found(y,r,box);return len(x&y)/len(x|y) if x|y else None
bo=row('planted faults either found: found by both',lambda r,a:mean([o for o in (both(x,y,r) for x,y in pairs(r,a)) if o is not None]))
def places(run):return {(f['kind'],norm(f['paths'][0])) for at,f in run if at<=box}
def overlap(x,y):
    x,y=places(x),places(y);return len(x&y)/len(x|y) if x|y else None
ov=row('all findings: share named by both runs',lambda r,a:mean([o for o in (overlap(x,y) for x,y in pairs(r,a)) if o is not None]))
multi=[r for r in repos if len(reps(r,'a'))>1 and len(reps(r,'b'))>1]
for name,v in (('faults found by both',bo),('all findings named by both',ov)):
    d=[]
    for rs in own.values():
        x=[a-b for a,b,q in zip(v['a'],v['b'],multi) if q in rs and a==a and b==b]
        if x:d.append(mean(x)*100)
    rng=random.Random(1);b=sorted(mean([rng.choice(d) for _ in d]) for _ in range(20000));print(f'  lead in {name}: {mean(d):.0f} points, 95% {b[500]:.0f} to {b[19500]:.0f}, over {len(d)} repositories')
for a,n in (('a','with'),('b','without')):
    R=[x for r in repos for x in reps(r,a)];print(f'{n:8} findings a run {mean([len(x) for x in R]):.1f}, first at {mean([x[0][0] for x in R if x]):.0f}s, last at {mean([x[-1][0] for x in R if x]):.0f}s, empty pads {sum(not x for x in R)}')
if len(sys.argv)>5:
    o=json.load(open(sys.argv[5]));o=o.get('result',o) if isinstance(o,dict) else o;o=json.loads(o) if isinstance(o,str) else o;g=collections.defaultdict(lambda:collections.defaultdict(list))
    for t in o:
        if t.get('r'):
            for q,v in t['r']['grades'].items():g[q][t['repo'],t['lexis']].append(v)
    print('grade given to the code: spread between runs (sd), and mean')
    for q,by in g.items():
        s=lambda a:mean([S.stdev(v) for (r,l),v in by.items() if l==a and len(v)>1]);m=lambda a:mean([mean(v) for (r,l),v in by.items() if l==a]);print(f'  {q:24} with {s(True):.2f} without {s(False):.2f}   mean {m(True):.1f} {m(False):.1f}')
