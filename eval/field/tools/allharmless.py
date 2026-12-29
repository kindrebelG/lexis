import sys,os,random,tempfile,shutil
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from plant import Repo,plant,audit,key
exe=sys.argv[1]
for base in sys.argv[2:]:
  same=[];ch=[]
  for r in sorted(os.listdir(base)):
    repo=Repo(f'{base}/{r}');e,_,_=plant(repo,'harmless',random.Random(f'{r}/harmless/0'))
    with tempfile.TemporaryDirectory() as t:
      w=os.path.join(t,r);shutil.copytree(os.path.realpath(repo.root),w,symlinks=True,ignore=shutil.ignore_patterns('.git'))
      for f,x in e.items():open(os.path.join(w,f),'w',encoding='utf-8',newline='').write(x)
      (same if {key(c) for c in audit(exe,repo.root)}=={key(c) for c in audit(exe,w)} else ch).append(r)
  print(base,len(same),'same; changed',ch,flush=True)
