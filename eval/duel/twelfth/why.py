import json,glob,os,re,sys,collections,subprocess,statistics as St
sys.path.insert(0,'/tmp/code/lexis/eval/duel/tools');from grade import hit,norm
N=os.path.expanduser('~/.cache/lexis/bench/duel12/');S='/tmp/work/';K=json.load(open(N+'key.json'))
L=S+'bin/'+sys.argv[1];shown={}
for r in K:
    b=subprocess.run([L,'audit',S+'ws12/'+r,'--brief'],capture_output=True,text=True).stdout;al=subprocess.run([L,'audit',S+'ws12/'+r,'--brief','--all'],capture_output=True,text=True).stdout
    def see(t,k):
        items=[x for x in re.split(r'\n(?=  \d+\. |  - )',t)]
        if k['kind']=='tangle':
            a,b_=k['where'];return any(f in t for f in k['files']) or any(a+'/' in x and b_+'/' in x for x in items)
        if k['kind']=='copied-directory':return any(k['where'][0] in x for x in items)
        return k['files'][0] in t
    for i,k in enumerate(K[r]):shown[r,i]='brief' if see(b,k) else 'all' if see(al,k) else 'none'
print('planted faults by where lexis shows them:',dict(collections.Counter(shown.values())))
print({kd:dict(collections.Counter(v for (r,i),v in shown.items() if K[r][i]['kind']==kd)) for kd in('reversed','tangle','leak','copied-type','copied-directory')})
for rnd in(sys.argv[2],):
    full=collections.Counter();t=collections.defaultdict(lambda:[0,0]);un=collections.defaultdict(set)
    for f in glob.glob(N+f'log/{rnd}-*.jsonl'):
        r,a,rep=re.match(rnd+r'-(.+)-([ab])(\d)\.jsonl',os.path.basename(f)).groups();X=[json.loads(l) for l in open(f)];F=[x for x in X if x['what']=='say' and x['at']-X[0]['at']<=120][:60]
        full[a]+=len(F)>=60
        for i,k in enumerate(K[r]):
            h=any(x['kind']==k['kind'] and hit(k,[x]) for x in F);t[a,shown[r,i]][0]+=h;t[a,shown[r,i]][1]+=1
            if h:un[a].add((r,i))
    print(rnd,'runs that filled all 60 places: with',full['a'],'without',full['b'],'of 20');print('   found, by where lexis shows it:',{f"{'with' if k[0]=='a' else 'without'} {k[1]}":f'{v[0]}/{v[1]}' for k,v in sorted(t.items())});print('   found by any run: with',len(un['a']),'without',len(un['b']),'either',len(un['a']|un['b']))
