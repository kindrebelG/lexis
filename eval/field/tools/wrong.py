import sys,json,subprocess,random,os,collections,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from plant import Repo
from links2 import truth
exe,root,want=sys.argv[1:4]
repo=Repo(root);links=json.loads(subprocess.run([exe,root],capture_output=True,text=True).stdout)
T,known=truth(repo);L={(a,b):n for a,b,n in links if a in known and b in repo.files}
W=sorted(set(L)-T);random.Random(1).shuffle(W)
print(collections.Counter(len(L[e]) for e in W).most_common(4))
for a,b in W[:int(want)]:
    n=L[(a,b)][0];t=open(root+'/'+a,errors='replace').read().split('\n')
    k=next((i for i,l in enumerate(t) if re.search(r'\b%s\b'%re.escape(n),l)),0)
    d=next((l.strip()[:80] for l in open(root+'/'+b,errors='replace') if re.search(r'\b%s\b'%re.escape(n),l)),'')
    ns=next((l.strip() for l in open(root+'/'+b,errors='replace') if l.lstrip('\ufeff').startswith('namespace')),'')
    print(n,'|',a[-70:],k+1,t[k].strip()[:110],'\n     <-',b[-80:],'|',d,'|',ns)
