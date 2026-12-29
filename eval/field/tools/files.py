"""Draw files for readers to rate, by chance alone: files.py REPOS OUTDIR N repo..."""
import sys,os,random,json
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from plant2 import Repo
repos,out,n=sys.argv[1],sys.argv[2],int(sys.argv[3]);os.makedirs(out,exist_ok=True)
for r in sys.argv[4:]:
    repo=Repo(f'{repos}/{r}')
    ok=sorted(f for f,(l,t) in repo.files.items() if 40<=t.count('\n')<=500 and not any(w in f.lower() for w in('test','spec','migration','fixture','seed','/gen','generated','locale','vendor')))
    random.Random('level/'+r).shuffle(ok);json.dump([{'id':i,'path':f} for i,f in enumerate(ok[:n])],open(f'{out}/{r}.files.json','w'),indent=1);print(r,len(ok),min(n,len(ok)))
