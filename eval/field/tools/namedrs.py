"""The same through lexis itself: contexts as a reader wrote them, files as lexis places them."""
import sys,subprocess;sys.path.insert(0,'code')
from named import *
S=[]
for n in sorted(os.listdir('mat')):
    if not n.startswith('sealed8@'):continue
    b,r,F,U,G,T,D=load(n);f=f'named8/{r}.contexts'
    open(f,'w').write('\n'.join(c['name'].replace(':',' ').replace('\n',' ')+': '+c.get('about','').replace('\n',' ') for c in reading(b,r)['contexts'])+'\n')
    q=subprocess.run(['/tmp/code/lexis/target/release/lexis','audit',f'sealed8/{r}','--json','--contexts',f],capture_output=True,text=True)
    if q.returncode:print(r,q.stderr);continue
    j=json.loads(q.stdout);lab={p:c['name'] for c in j['named']['contexts'] for p in c['files']}
    x=(ari(lab,T,True),sum(lab.get(f)==t.replace(':',' ') if isinstance(t,str) else 0 for f,t in T.items())/len(T));S.append(x);print(f'{r:12}',*(round(v,2) for v in x),j['named']['unplaced'])
print('mean',[round(sum(v)/len(v),3) for v in zip(*S)])
