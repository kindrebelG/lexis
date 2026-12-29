"""python3 -I noise.py OLD NEW REPO...: `lexis review` of 50 ordinary commits each, by two builds."""
import subprocess,sys,json,re,os,time
from concurrent.futures import ThreadPoolExecutor
old,new,*repos=sys.argv[1:]
code=re.compile(r'\.(ts|tsx|js|jsx|mts|cts|mjs|rs|py|go)$')
g=lambda r,*a:subprocess.run(['git','--no-optional-locks','-C',r,*a],capture_output=True,text=True,errors='replace').stdout
tot={old:[0,0,0.],new:[0,0,0.]};diff=[]
for r in repos:
    pick=[]
    for c in g(r,'log','--no-merges','--format=%h %P','-n','399').split('\n'):
        if ' ' not in c or len(pick)==50:continue
        h=c.split()[0];n=sum(bool(code.search(f)) for f in g(r,'show','--format=','--name-only',h).split('\n'))
        if 1<=n<=60 and g(r,'rev-parse','--verify','--quiet',h+'^'):pick.append(h)
    def one(h):
        o=[]
        for b in(old,new):
            t=time.time();p=subprocess.run([b,'review','--json','--repo',r,h+'^',h],capture_output=True,text=True)
            try:d=json.loads(p.stdout);f=[(x['matter'],x['path'],x.get('says') or x['user']+' <-> '+x['used']) for x in d['findings']+d.get('loops',[])]
            except Exception:f=[('ERROR','',p.stderr[:100])]
            o.append((f,time.time()-t))
        return h,o
    with ThreadPoolExecutor(3) as ex:got=list(ex.map(one,pick))
    for h,(a,b) in got:
        for k,(f,t) in((old,a),(new,b)):tot[k][0]+=bool(f);tot[k][1]+=len(f);tot[k][2]+=t
        A={x[:2] for x in a[0]};B={x[:2] for x in b[0]}
        if A!=B:diff.append((os.path.basename(r),h,[x for x in a[0] if x[:2] not in B],[x for x in b[0] if x[:2] not in A]))
    print(os.path.basename(r),len(got),flush=True)
for k,v in tot.items():print(os.path.basename(k),'commits with findings',v[0],'findings',v[1],'mean s %.2f'%(v[2]/(50*len(repos))))
for d in diff:
    print('\n',d[0],d[1])
    for x in d[2]:print('   gone:',*x)
    for x in d[3]:print('   new: ',*x)
