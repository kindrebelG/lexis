"""python3 -I planted.py KEY DIR_OF_OUTPUTS: which planted faults does `lexis fitness` break on?"""
import json,re,sys
from collections import Counter
key=json.load(open(sys.argv[1]));got=Counter();all_=Counter()
near=lambda a,b:a==b or a.startswith(b+'/') or b.startswith(a+'/')
for repo,faults in key.items():
    t=open(f'{sys.argv[2]}/fit-{repo[:-2]}.txt').read()
    loops=[(m[1],m[2],m[3]) for m in re.finditer(r'New loop: (\S+) now uses (\S+) .*\n    (\S+?):\d+ uses',t)]
    out=re.findall(r'^    (\S+) deals with',t,re.M)
    for f in faults:
        k=f['kind']
        if k not in('reversed','tangle','leak'):continue
        all_[k]+=1
        if k=='leak':hit=any(p in f['files'] for p in out)
        elif k=='reversed':hit=any(p in f['files'] or near(u,f['where'][0]) for u,_,p in loops)
        else:hit=any(p in f['files'] or (near(u,f['where'][0]) and near(v,f['where'][1])) or (near(v,f['where'][0]) and near(u,f['where'][1])) for u,v,p in loops)
        got[k]+=hit
        if not hit:print('missed',repo,k,f['where'],f['files'][:2])
print({k:f'{got[k]}/{all_[k]}' for k in all_})
