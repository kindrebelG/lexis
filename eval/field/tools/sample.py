"""sample.py LEXIS REPOS OUT: up to 12 claims per repository, by seed."""
import json,os,random,subprocess,sys
exe,repos,out=sys.argv[1:4]
for r in sorted(os.listdir(repos)):
    cs=json.loads(subprocess.run([exe,'audit',f'{repos}/{r}','--json'],capture_output=True,text=True).stdout)['claims']
    pick=sorted(random.Random(r).sample(range(len(cs)),min(12,len(cs))))
    json.dump([dict(id=i,kind=cs[i]['kind'],subject=cs[i]['subject'],says=cs[i]['says'],exhibits=cs[i]['exhibits'],action=cs[i]['action']) for i in pick],open(f'{out}/{r}.claims.json','w'),indent=1)
    print(r,len(cs),len(pick))
