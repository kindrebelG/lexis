"""DUEL=fifth python3 -I tools/score.py [TRANSCRIPTS]: planted faults found on each side, the mean over its runs."""
import sys,os,collections,random,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from grade import planted,answers,hit
from watch import runs
kinds=['reversed','tangle','leak','copied-type','copied-directory'];o=answers();share=1/max(collections.Counter((t['repo'],t['lexis']) for t in o).values())
found=collections.defaultdict(float);loose=collections.Counter();copies=collections.defaultdict(collections.Counter);repos=collections.defaultdict(collections.Counter);said=collections.Counter();other=collections.Counter()
for t in o:
    F=(t['r'] or {'findings':[]})['findings'];a=t['lexis'];said[a]+=len(F)
    for k in planted(t['repo']):
        h=hit(k,[f for f in F if f['kind']==k['kind']])*share
        found[k['kind'],a]+=h;copies[t['repo']][a]+=h;repos[t['repo'][:-2]][a]+=h;loose[a]+=hit(k,F)*share
    other[a]+=sum(not any(hit(k,[f]) for k in planted(t['repo'])) for f in F)
print(f"{'found':22}{'with':>8}{'without':>8}")
for k in kinds:print(f'{k:22}{found[k,True]:8g}{found[k,False]:8g}')
print(f"{'all':22}{sum(found[k,True] for k in kinds):8g}{sum(found[k,False] for k in kinds):8g}   of {sum(len(planted(r)) for r in copies)}; under any kind {loose[True]:g} and {loose[False]:g}")
d=[v[True]-v[False] for v in repos.values()];rng=random.Random(1);b=sorted(sum(rng.choice(d) for _ in d) for _ in range(20000))
print(f'difference {sum(d):g}, 95% by repository {b[500]:g} to {b[19500]:g}');c=[v[True]-v[False] for v in copies.values()]
print('copies better, equal, worse',sum(x>0 for x in c),sum(x==0 for x in c),sum(x<0 for x in c))
print('findings',dict(said),'of which name no planted fault',dict(other))
if len(sys.argv)>1:
    cost=collections.defaultdict(list)
    for x in runs(sys.argv[1]):
        own=re.escape(x['repo'] or '')
        stray=[c[:200] for n,c in x['cmds'] if n!='StructuredOutput' and re.search(r'scratchpad/duel|key\.json|scratchpad/ws/(?!'+own+r')\w',c)]
        if stray:print('LOOK AT',x['repo'],x['arm'],stray[:2])
        cost[any('bin/lexis' in c for _,c in x['cmds'])].append((len(x['cmds']),x['tok']['output_tokens']))
    for a,v in cost.items():print('with' if a else 'without',len(v),'runs, mean calls %.0f, output tokens %.0f'%tuple(sum(z)/len(v) for z in zip(*v)))
