import sys;sys.path.insert(0,'code')
from ctx4 import *
import subprocess
S=collections.defaultdict(list)
for n in sorted(os.listdir('mat')):
    if not n.startswith('sealed6@'):continue
    b,r,F,U,G,T,D=load(n);T2=truth(json.load(open(f'readings-second/{r}.json')),F)
    j=json.load(open(f'run6/{r}.json'));old={k:{f:i for i,g in enumerate(j[k]) for f in g['files']} for k in('contexts','areas')}
    new=pick4(F,U,G,{**B4,'theta':.5,'spread':8})
    s=lambda l:(ari(l,T,True)+ari(l,T2,True))/2
    row=dict(contexts=s(old['contexts']),areas=s(old['areas']),new=s(new),readers=(ari(T,T2,True)+ari(T2,T,True))/2)
    print(f'{r:20}',{k:round(v,2) for k,v in row.items()},len(set(new.values())),len(set(T.values())))
    for k,v in row.items():S[k].append(v)
print({k:round(sum(v)/len(v),3) for k,v in S.items()})
