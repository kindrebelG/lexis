import json,random,re,sys,collections
S='/tmp/work/duel5/';sys.path.insert(0,S+'code')
import grade;grade.K=K=json.load(open(S+'key.json'));o=json.load(open(S+'full.output'))['result']
pool={True:[],False:[]}
for t in o:
    for f in (t['r'] or {'findings':[]})['findings']:
        if not any(grade.hit(k,[f]) for k in K[t['repo']] if not k.get('none')):pool[t['lexis']].append((t['repo'],f))
r=random.Random('fifth duel guard');out=[]
def clean(s):
    s=re.sub(r'\([^()]*lexis[^()]*\)','',s,flags=re.I)
    s=' '.join(x for x in re.split(r'(?<=[.;])\s+',s) if not re.search('lexis',x,re.I))
    return re.sub(r'\b(the )?audit( tool)?\b','',s,flags=re.I).replace('/tmp/work/ws/','')
for a in pool:
    for repo,f in r.sample(pool[a],100):out.append(dict(arm=a,repo=repo,kind=f['kind'],paths=[grade.norm(p) for p in f['paths']][:8],says=clean(f['explanation'])[:900]))
r.shuffle(out)
for i,x in enumerate(out):x['id']=i
json.dump(out,open(S+'judge/secret-arms.json','w'))
by=collections.defaultdict(list)
for x in out:by[x['repo'][:-2]].append({k:x[k] for k in('id','repo','kind','paths','says')})
for n,v in by.items():json.dump(v,open(S+f'judge/{n}.json','w'),indent=1)
print({n:len(v) for n,v in by.items()},'empty text',{a:sum(len(x['says'])<20 for x in out if x['arm']==a) for a in pool},'pool',{a:len(v) for a,v in pool.items()},'mention',sum('lexis' in json.dumps([x['says'],x['kind']]).lower() for x in out))
print(collections.Counter((x['arm'],x['kind']) for x in out))
