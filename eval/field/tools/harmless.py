import sys,os,random,tempfile,json
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from plant import Repo,plant,audit,key
exe,root=sys.argv[1:3];repo=Repo(root)
e,_,_=plant(repo,'harmless',random.Random('x'))
for how in('comment','crlf','both'):
  with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
    for f,(l,t) in repo.files.items():
      n=e[f]
      if how=='crlf': n=t.replace('\r\n','\n').replace('\n','\r\n')
      if how=='comment': n=n.replace('\r\n','\n')
      for d,x in((a,t),(b,n)):
        os.makedirs(os.path.dirname(os.path.join(d,f)),exist_ok=True);open(os.path.join(d,f),'w',newline='').write(x)
    p={key(c) for c in audit(exe,a)};q={key(c) for c in audit(exe,b)}
    print(root,how,len(p),len(q));[print('  -',str(k)[:600]) for k in p-q];[print('  +',str(k)[:600]) for k in q-p]
