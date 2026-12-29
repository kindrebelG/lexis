"""void.py ROUND: move the runs the Mac slept through out of the way and name them. Looks at times only."""
import json,glob,os,subprocess,re,sys,shutil,datetime as D
S='/tmp/work/';V=os.path.expanduser('~/.cache/lexis/bench/duel10/void/')
log=subprocess.run(['pmset','-g','log'],capture_output=True,text=True).stdout;sl=[]
for l in log.split('\n'):
    if re.match(r'\d{4}-',l) and ('Entering Sleep' in l or 'Wake from' in l):
        t=D.datetime.strptime(l[:19],'%Y-%m-%d %H:%M:%S').timestamp()
        if 'Entering Sleep' in l:sl.append([t,9e12])
        elif sl and sl[-1][1]==9e12:sl[-1][1]=t
out=[]
for f in sorted(glob.glob(S+'box8/log/'+sys.argv[1]+'-*.jsonl')):
    t=json.loads(open(f).readline())['at']
    if any(a<t+120 and b>t for a,b in sl):
        i=os.path.basename(f)[:-6];n=len(glob.glob(V+i+'*'));shutil.move(f,V+f'{i}.{n+1}.jsonl');m=re.match(r'\w+-(.+)-([ab])(\d)$',i)
        nd=S+'notes8/'+i
        if os.listdir(nd):shutil.move(nd,V+f'notes-{i}.{n+1}');os.makedirs(nd)
        out.append([m[1],m[2]=='a',int(m[3])])
print(len(out));print(json.dumps(out))
