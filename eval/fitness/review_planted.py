"""python3 -I review_planted.py KEY DIR: planted faults that `lexis review --json` speaks of, by file."""
import json,sys
from collections import Counter
key=json.load(open(sys.argv[1]));got=Counter();al=Counter();n=0
for repo,faults in key.items():
    d=json.load(open(f'{sys.argv[2]}/{repo[:-2]}.json'));fs=d['findings']+d.get('loops',[]);n+=len(fs)
    for f in faults:
        al[f['kind']]+=1;ok={'reversed':('direction','loop'),'tangle':('direction','loop'),'leak':('machine',)}.get(f['kind'],('type','copy'))
        hit=any(x['matter'] in ok and any(p==x['path'] or p.startswith(x['path'].rstrip('/')+'/') or x['path'].startswith(p) for p in f['files']) for x in fs)
        got[f['kind']]+=hit
print({k:f'{got[k]}/{al[k]}' for k in al},'found',sum(got.values()),'of',sum(al.values()),'findings',n)
