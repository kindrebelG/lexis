"""Reader against reader, and lexis against each: ceiling.py REPOS READINGS_A READINGS_B RESULTS"""
import sys,json,os,collections
sys.path.insert(0,'code')
from contexts import truth,score
from plant import Repo
base,a,b,res=sys.argv[1:5];S=collections.defaultdict(list)
for fn in sorted(os.listdir(b)):
    r=fn[:-5];F=Repo(f'{base}/{r}').files;A,B=(truth(json.load(open(f'{d}/{fn}')),F) for d in(a,b))
    g=collections.defaultdict(list);[g[v].append(f) for f,v in A.items()]
    rr=score(list(g.values()),B)
    j=json.load(open(f'{res}/{r}.json'));L={k:[score([x['files'] for x in j[k]],T)['ari'] for T in(A,B)] for k in('contexts','areas')}
    row=dict(readers=rr['ari'],P=rr['P'],ctxA=L['contexts'][0],ctxB=L['contexts'][1],areaA=L['areas'][0],areaB=L['areas'][1])
    row['best']=max(sum(L['contexts'])/2,sum(L['areas'])/2)
    print(f'{r:20}',len(set(A.values())),len(set(B.values())),{k:round(v,2) for k,v in row.items()})
    for k,v in row.items():S[k].append(v)
print({k:round(sum(v)/len(v),3) for k,v in S.items()})
