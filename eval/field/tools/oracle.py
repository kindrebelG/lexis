import sys;sys.path.insert(0,'code')
from ctx2 import *
names=[n for n in sorted(os.listdir('mat')) if not n.startswith('sealed6@')]
tot=collections.defaultdict(list)
for n in names:
    b,r,F,U,G,T,D=load(n)
    if len(set(T.values()))<2:continue
    lab=pick(F,U,G,{**BASE,'order':'first','self':1})
    maj={}
    for w in set(lab.values()):
        c=collections.Counter(T[f] for f,x in lab.items() if x==w and f in T)
        if c:maj[w]=c.most_common(1)[0][0]
    merged={f:maj[w] for f,w in lab.items() if w in maj}
    placed={**{f:t for f,t in T.items() if f not in lab},**lab}
    any_=[f for f in T if f not in lab]
    # best word per file: any word of its path whose majority is right
    row=[ari(lab,T,True),ari(merged,T,True),ari(merged,T,False),ari({**merged,**{f:T[f] for f in any_}},T,True)]
    tot[b].append(row);print(f"{b+'/'+r:36} now {row[0]:.2f} | perfect merging {row[1]:.2f} (of placed {row[2]:.2f}) | and perfect placing {row[3]:.2f} | unplaced e.g. {[f.split('/')[-1] for f in any_[::max(1,len(any_)//3)][:3]]}")
A=[x for v in tot.values() for x in v];print([round(sum(x[i] for x in A)/len(A),3) for i in range(4)])
