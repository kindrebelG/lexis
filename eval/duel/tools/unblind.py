import json,collections,random,sys,re,subprocess;sys.path.insert(0,'tools');from grade import *
A=json.load(open('arms.json'));G=json.load(open('grades.json'));S=collections.defaultdict(list);R=collections.defaultdict(collections.Counter)
for a,g in zip(A,G):S[a['arm']].append(g);R[a['repo']][a['arm']]+=g['worth']
for a,v in S.items():print('with' if a else 'without',len(v),'claims, true',sum(g['true']==1 for g in v),'partly',sum(g['true']==.5 for g in v),'false',sum(g['true']==0 for g in v),'worth acting on',sum(g['worth'] for g in v))
print({r:(c[True],c[False]) for r,c in R.items()})
o=json.load(open('full.output'));o=o if isinstance(o,list) else o['result'];o=json.loads(o) if isinstance(o,str) else o
E={'reversed':{'against-the-grain','entangled','hub'},'tangle':{'entangled','hub','against-the-grain'},'leak':{'leak','many-concerns'},'copied-type':{'written-twice'},'copied-directory':{'copied-directory','written-twice'}}
T=collections.defaultdict(collections.Counter);U=collections.Counter()
for n,ks in K.items():
    j=json.loads(subprocess.run(['../bin/lexis','audit','../ws/'+n,'--json'],capture_output=True,text=True).stdout);txt=subprocess.run(['../bin/lexis','audit','../ws/'+n],capture_output=True,text=True).stdout
    F={t['lexis']:t['r']['findings'] for t in o if t['task']=='faults' and t['repo']==n}
    for k in ks:
        c=[dict(paths=[e['path'] or '' for e in x['exhibits']]+x['subject'].split(', '),t=x['says']) for x in j['claims'] if x['kind'] in E[k['kind']]]
        L=hit(k,c);w=hit(k,[f for f in F[True] if f['kind']==k['kind']]);p=hit(k,[f for f in F[False] if f['kind']==k['kind']])
        T[k['kind']][('lexis had it' if L else 'lexis missed it','agent named' if w else 'agent did not')]+=1;U['lexis or plain agent']+=L or p;U['lexis or its agent']+=L or w
        if L and not w:
            shown=any(q in txt for q in(k['files'] if k['kind']!='tangle' else k['where']));U['dropped, shown by default']+=shown;U['dropped']+=1
for k,v in T.items():print(k,dict(v))
print(dict(U))
