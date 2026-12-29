"""Contexts by directory and areas by name against readings: areas.py LEXIS"""
import sys,json,os,subprocess
sys.path.insert(0,'code')
from contexts import truth,score
from plant import Repo
for b,d in (('dev','readings'),('sealed','readings-sealed'),('sealed2','readings-sealed2'),('sealed5','readings-sealed5')):
    R=[]
    for fn in sorted(os.listdir(d)):
        r=fn[:-5]
        if not os.path.isdir(f'{b}/{r}'):continue
        repo=Repo(f'{b}/{r}');T=truth(json.load(open(f'{d}/{fn}')),repo.files)
        if len(set(T.values()))<2:continue
        j=json.loads(subprocess.run([sys.argv[1],'audit',f'{b}/{r}','--json'],capture_output=True,text=True).stdout)
        R.append([score([c['files'] for c in j[k]],T) for k in('contexts','areas')])
    m=lambda i,k:sum((x[i][k] or 0) for x in R)/len(R)
    print(b,len(R),*(f"{n}: P {m(i,'P'):.2f} ARI {m(i,'ari'):.2f} cover {m(i,'cover'):.2f}" for i,n in enumerate(('contexts','areas'))),f"better of the two {sum(max(x[0]['ari'],x[1]['ari']) for x in R)/len(R):.2f}",sep=' | ')
