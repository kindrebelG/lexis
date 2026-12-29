"""20 files by chance from each repository: 40 to 500 lines, no tests, migrations or generated code. The seed is the repository's name."""
import sys,os,json,random
sys.path.insert(0,'code');from plant8 import Repo
for x in sys.argv[2:]:
    b,r=x.split('/');F=sorted(f for f,(l,t) in Repo(x).files.items() if 40<=t.count('\n')<=500)
    s=random.Random('levels8/'+r).sample(F,20);json.dump([dict(id=i,path=p) for i,p in enumerate(s)],open(f'{sys.argv[1]}/{r}.files.json','w'),indent=1);print(r,len(F))
