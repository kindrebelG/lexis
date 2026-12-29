import sys,json,collections
sys.path.insert(0,'code')
from contexts import truth
from plant import Repo
for r in ('monica','Kavita','spree','kanboard','zitadel','zoekt','bagisto'):
    T=truth(json.load(open(f'readings-sealed8/{r}.json')),Repo('sealed8/'+r).files);t=collections.Counter(T.values())
    print('##',r,'readers',t.most_common(5))
    for tag in('run8old','run8'):
        A=json.load(open(f'{tag}/{r}.json'))['areas'];o=[]
        for a in A[:7]:
            c=collections.Counter(T[f] for f in a['files'] if f in T);o.append((a['name'],len(a['files']),'in',len(c),'contexts',[x[0] for x in a['across'][:1]]))
        print('  ',tag,len(A),o)
