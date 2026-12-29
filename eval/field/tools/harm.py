"""Does an edit that says nothing change a claim? Every repository. harm.py LEXIS"""
import sys,os,random,tempfile,shutil,subprocess
sys.path.insert(0,'code');import plant8 as P
from concurrent.futures import ThreadPoolExecutor
exe=os.path.abspath(sys.argv[1])
def go(x):
    b,r=x;repo=P.Repo(f'{b}/{r}');e,_,_=P.plant(repo,'harmless',random.Random('x'))
    with tempfile.TemporaryDirectory() as t:
        w=os.path.join(t,r);shutil.copytree(repo.root,w,ignore=shutil.ignore_patterns('.git'),symlinks=True)
        for f,s in e.items():
            p=os.path.join(w,f.lstrip('/'));assert os.path.realpath(p).startswith(os.path.realpath(w)+os.sep);open(p,'w',encoding='utf-8',newline='').write(s)
        A={P.key(c) for c in P.audit(exe,repo.root)};B={P.key(c) for c in P.audit(exe,w)}
    return b,r,len(A^B)
X=[(b,r) for b in('dev','sealed','sealed2','sealed3','sealed4','sealed5','sealed6','sealed7','sealed8') for r in sorted(os.listdir(b)) if r!='meilisearch']
with ThreadPoolExecutor(4) as p:R=list(p.map(go,X))
print(len(R),'repositories, unchanged',sum(not n for *_,n in R),[x for x in R if x[2]])
