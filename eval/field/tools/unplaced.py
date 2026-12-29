import sys;sys.path.insert(0,'code')
from ctx2 import *
import json
why=collections.Counter();word=collections.defaultdict(lambda:collections.Counter());good=collections.defaultdict(list)
for n in sorted(os.listdir('mat')):
    if n.startswith('sealed6@'):continue
    b,r,F,U,G,T,D=load(n)
    if len(set(T.values()))<2:continue
    lab=pick(F,U,G,{**BASE,'order':'first'});W=words_of(F);df=collections.Counter(w for d,x in W for w in {y for s in d for y in s}|set(x));ix={f:i for i,f in enumerate(F)}
    share=collections.Counter(T.values())
    holds=collections.defaultdict(collections.Counter)
    for f,t in T.items():
        d,x=W[ix[f]]
        for w in {y for s in d for y in s}|set(x):holds[w][t]+=1
    for f in T:
        if f in lab:continue
        d,x=W[ix[f]];ws={y for s in d for y in s}|set(x)
        c=[(k.most_common(1)[0][1]/sum(k.values()),w) for w in ws for k in [holds[w]] if sum(k.values())>=3 and k.most_common(1)[0][0]==T[f] and k.most_common(1)[0][1]>=.7*sum(k.values())]
        if not c:why['no word would do']+=1;continue
        w=max(c)[1];g=G.get(w);why[f'grade {g}' if len(w)>2 else 'short']+=1
        if df[w]>.25*len(F):why['too common']+=1
        word[g][w]+=1
print(why)
for g,c in word.items():print('grade',g,[f'{w}:{k}' for w,k in c.most_common(45)])
