"""What build B says that build A did not, over all repositories. newclaims.py A B [-v]"""
import json,subprocess,sys,os,collections
from concurrent.futures import ThreadPoolExecutor
A,B=sys.argv[1:3];R=[f'{b}/{r}' for b in('dev','sealed','sealed2','sealed3','sealed4','sealed5','sealed6','sealed7') if os.path.isdir(b) for r in sorted(os.listdir(b)) if r!='meilisearch']
def go(x):
    r,l=x;o=subprocess.run([l,'audit',r,'--json'],capture_output=True,text=True).stdout
    return json.loads(o)['claims'] if o else []
with ThreadPoolExecutor(4) as p:a=list(p.map(go,[(r,A) for r in R]));b=list(p.map(go,[(r,B) for r in R]))
N=collections.Counter();G=collections.Counter()
k=lambda c:(c['kind'],c['subject'])
for r,x,y in zip(R,a,b):
    X={k(c) for c in x};Y={k(c) for c in y}
    for c in y:
        if k(c) not in X:
            N[c['kind']]+=1
            if '-v' in sys.argv:print('NEW',r,c['kind'],c['subject'],'|',c['says'][:170],'|',[e['path'] for e in c['exhibits']][:4])
    for c in x:
        if k(c) not in Y:
            G[c['kind']]+=1
            if '-v' in sys.argv:print('GONE',r,c['kind'],c['subject'],'|',c['says'][:120])
print('repos',len(R),'before',sum(map(len,a)),'after',sum(map(len,b)),'new',dict(N),'gone',dict(G))
