"""Labelled claims of every unseen round, as a build tells them now: claim, hunch or gone. tiers.py LEXIS"""
import json,subprocess,os,collections,sys
def lines(c):return {(e.get('path'),e['text'].split(' of ')[0][:60]) for e in c['exhibits']}
B={'labels-sealed':'sealed','labels-sealed2':'sealed2','labels-sealed3':'sealed3','labels-sealed4':'sealed4','labels-sealed5':'sealed5','labels-sealed6':'sealed6'}
T=collections.Counter()
for lab,base in B.items():
    C=collections.defaultdict(collections.Counter)
    for r in sorted(os.listdir(base)):
        p=f'{lab}/{r}.labels.json'
        if not os.path.exists(p):continue
        now=collections.defaultdict(list)
        for c in json.loads(subprocess.run([sys.argv[1],'audit',f'{base}/{r}','--json'],capture_output=True,text=True).stdout)['claims']:now[(c['kind'],c['subject'])].append(c)
        old={x['id']:x for x in json.load(open(p.replace('labels.json','claims.json')))}
        for l in json.load(open(p)):
            x=old[l['id']];m=[c for c in now.get((x['kind'],x['subject']),[]) if not lines(x) or lines(x)&lines(c)]
            t='gone' if not m else 'hunch' if m[0]['hunch'] else 'claim';C[t][l['label']]+=1;T[t,l['label']]+=1
            if '-v' in sys.argv and (l['label']=='false' and t=='claim' or l['label']=='true-useful' and t=='gone'):print('  ',r,l['label'],t,x['kind'],x['subject'][:110],'|',str(l.get('note'))[:170])
    print(lab,{t:dict(c) for t,c in C.items()})
for t in('claim','hunch','gone'):
    n=sum(v for (a,_),v in T.items() if a==t);print(f"{t:6} {n:4} false {T[t,'false']} {100*T[t,'false']/max(1,n):.1f}%  useful {100*T[t,'true-useful']/max(1,n):.0f}%")
