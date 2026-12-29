import json,random,collections
S='/tmp/work/'
V={v['id']:v for x in json.load(open(S+'duel5/judge/verdicts.json'))['result'] for v in x['r']['verdicts']};A=json.load(open(S+'arms-kept-apart/a.json'))
g={a:[(V[x['id']]['true'],V[x['id']]['true'] and V[x['id']]['breach']) for x in A if x['arm']==a] for a in(True,False)}
for a in g:print('with' if a else 'without',len(g[a]),'true',sum(x[0] for x in g[a]),'breach',sum(x[1] for x in g[a]))
r=random.Random(2);b=sorted(sum(r.choice(g[True])[1] for _ in range(100))-sum(r.choice(g[False])[1] for _ in range(100)) for _ in range(20000));print('breach difference 95%',b[500],b[19500])
K=collections.defaultdict(lambda:[0,0])
for x in A:K[x['arm'],x['kind']][0]+=V[x['id']]['true'] and V[x['id']]['breach'];K[x['arm'],x['kind']][1]+=1
print({('with' if k[0] else 'without',k[1]):v for k,v in sorted(K.items())})
