import json,glob,os,re,random,sys,statistics as St
sys.path.insert(0,'/tmp/code/lexis/eval/duel/tools');from grade import hit,norm
E='/tmp/code/lexis/eval/duel/'
def find(d):
    for p in(E+d+'/log',E+d+'/pads',E+d):
        if glob.glob(p+'/*-[ab][0-9].jsonl'):return p
for name,sets in(('opus',(('eighth','ninth',40),('tenth','eleventh',40),('twelfth','thirteenth',60))),('sonnet',(('eighth','eighth',40),('tenth','tenth',40),('twelfth','twelfth',60)))):
  for T in(30,120):
    leads=[];tot=[0,0]
    for kd,ld,cap in sets:
        key=json.load(open(E+kd+'/key.json'));p=find(ld);want={'opus':'o','sonnet':'s'}[name];n={}
        for f in glob.glob(p+'/*-[ab][0-9].jsonl'):
            m=re.match(r'([a-z]+\d+)-(.+)-([ab])(\d)\.',os.path.basename(f))
            if not m or m[1][0]!=want or m[2] not in key:continue
            L=[json.loads(l) for l in open(f)];t0=L[0]['at'];c=[dict(kind=x['kind'],paths=[norm(q) for q in x['paths']]) for x in L if x['what']=='say' and x['at']-t0<=T][:cap]
            n.setdefault((m[2],m[3]),[]).append(sum(hit(k,[q for q in c if q['kind']==k['kind']]) for k in key[m[2]]))
        for r in key:
            if (r,'a') in n and (r,'b') in n:a,b=St.mean(n[r,'a']),St.mean(n[r,'b']);leads.append(a-b);tot[0]+=a;tot[1]+=b
        print(name,T,ld,'runs',sum(map(len,n.values())),'running total',tot)
    rng=random.Random(1);o=sorted(sum(rng.choice(leads) for _ in leads) for _ in range(20000));k=len(leads)/10
    print('  ==',name,T,'s:',len(leads),'repos, lead per 100 faults',round(sum(leads)/k,1),'95%',round(o[500]/k,1),round(o[19500]/k,1))
