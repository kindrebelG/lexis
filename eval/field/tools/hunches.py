import json,glob,os,collections,subprocess,sys
B='/tmp/code/lexis/eval/field/labels/'
K=collections.defaultdict(collections.Counter);cache={};rows=[]
for d in sorted(os.listdir(B)):
    for f in sorted(glob.glob(B+d+'/*.claims.json')):
        r=os.path.basename(f)[:-12];g=f.replace('.claims','.labels')
        if not os.path.exists(g):continue
        L={x['id']:x for x in json.load(open(g))}
        for c in json.load(open(f)):
            l=L.get(c['id'])
            if not l:continue
            K[c['kind']][l['label']]+=1
            if c['kind'] in('leak','many-concerns','two-in-one','same-name-only','grab-bag'):
                p=next((f'{x}/{r}' for x in('dev','sealed','sealed2','sealed3','sealed4') if os.path.isdir(f'{x}/{r}')),None)
                if p not in cache:cache[p]={x['path']:x for x in json.loads(subprocess.run(['/tmp/code/lexis/target/release/lexis','scan',p,'--json','-','-q'],capture_output=True,text=True).stdout)['files']}
                rows.append((c['kind'],l['label'],r,c['subject'],cache[p].get(c['subject'],{}),next((str(l[k]) for k in l if k not in('id','label')),'')))
for k,v in K.items():print(f"{k:18}{sum(v.values()):4}",dict(v))
for x in sorted(rows,key=lambda x:x[:2]):print(x[0],x[1],x[2],x[3][-50:],'alt',x[4].get('altitude'),'MIX' if x[4].get('mixes') else '-','|',x[5][:170])
