"""What became of claims that independent readers labelled? labels.py LEXIS (REPOS LABELS)...
A claim still stands when one of the same kind and subject rests on at least one of the same lines."""
import json,subprocess,os,collections,sys
C=collections.Counter()
def lines(c): return {(e.get('path'),e['text'].split(' of ')[0][:60]) for e in c['exhibits']}
for base,lab in zip(sys.argv[2::2],sys.argv[3::2]):
  for r in sorted(os.listdir(base)):
    p=f'{lab}/{r}.labels.json'
    if not os.path.exists(p):continue
    now=collections.defaultdict(set)
    for c in json.loads(subprocess.run([sys.argv[1],'audit',f'{base}/{r}','--json'],capture_output=True,text=True).stdout)['claims']:now[(c['kind'],c['subject'])]|=lines(c)
    c={x['id']:x for x in json.load(open(p.replace('labels.json','claims.json')))}
    for l in json.load(open(p)):
        x=c[l['id']];k=(x['kind'],x['subject']);on=k in now and bool(lines(x)&now[k] or not lines(x))
        C[(lab,l['label'],'kept' if on else 'gone')]+=1
        if l['label']=='false' and on or l['label']=='true-useful' and not on:print(r,l['label'],*k)
for k,v in sorted(C.items()):print(k,v)
