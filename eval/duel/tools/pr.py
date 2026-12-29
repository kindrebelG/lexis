"""Pull requests: real commits of the repository, with one planted fault of each kind among them. pr.py OUT ORIG DAMAGED PLANTS.output KEY"""
import json,os,re,subprocess,sys,shutil
OUT,ORIG,DAM,PL,KEY=sys.argv[1:6]
o=json.load(open(PL));o=o['result'] if isinstance(o,dict) else o;o=json.loads(o) if isinstance(o,str) else o
key=json.load(open(KEY));sh=lambda *a,**k:subprocess.run(a,capture_output=True,text=True,errors='replace',**k)
skip=re.compile(r'(^|/)(tests?|specs?|__tests__|fixtures|docs?|locales?|translations?|i18n)/|[._-](test|spec)\.|\.(md|lock|json|ya?ml|snap|svg|po|txt)$|changelog|generated',re.I)
out={}
for P in o:
    r=P['repo'];n=r[:-2];g=ORIG+'/'+n
    hs=sh('git','-C',g,'log','--first-parent','-n','40','--format=%H').stdout.split();best=None
    for h in hs[1:]:
        L=[l.split('\t') for l in sh('git','-C',g,'diff','--numstat',h,'HEAD').stdout.strip().split('\n') if l.count('\t')>=2]
        code=[l for l in L if not skip.search(l[2])];lines=sum(int(l[0]) for l in L if l[0].isdigit())
        if lines>1500:break
        best=(h,len(code),lines)
        if len(code)>=8:break
    if not best:print('NONE',r);continue
    d=f'{OUT}/{r}';os.makedirs(d+'/before');h=best[0]
    a=subprocess.Popen(['git','-C',g,'archive',h],stdout=subprocess.PIPE);subprocess.run(['tar','-x','-C',d+'/before'],stdin=a.stdout,check=True)
    os.makedirs(d+'/after');a=subprocess.Popen(['git','-C',g,'archive','HEAD'],stdout=subprocess.PIPE);subprocess.run(['tar','-x','-C',d+'/after'],stdin=a.stdout,check=True)
    seen={};pick=[];F=P['faults']
    for i,f in enumerate(F):
        for p in f['edited']+f['created']:seen.setdefault(p,[]).append(i)
    for kind in('reversed','tangle','leak','copied-type','copied-directory'):
        c=[i for i,f in enumerate(F) if f['kind']==kind and all(len(seen[p])==1 for p in f['edited']+f['created'])]
        if c:pick.append(c[0])
        else:print('  no clean',kind,r)
    for i in pick:
        for p in F[i]['edited']+F[i]['created']:
            os.makedirs(os.path.dirname(f'{d}/after/{p}'),exist_ok=True);shutil.copyfile(f'{DAM}/{r}/{p}',f'{d}/after/{p}')
    t=sh('git','diff','--no-index','--no-color','before','after',cwd=d).stdout
    t=re.sub(r'(?m)^(diff --git |--- |\+\+\+ |rename (?:from|to) )(.*)$',lambda m:m[1]+m[2].replace('a/before/','a/').replace('b/after/','b/'),t);open(d+'/change.diff','w').write(t)
    out[r]=[key[r][i] for i in pick];print(r,'real files',best[1],'real lines',best[2],'faults',len(pick),'diff lines',t.count('\n'),'files',t.count('\ndiff --git ')+1)
json.dump(out,open(os.path.dirname(KEY)+'/pr-key.json','w'),indent=1)
