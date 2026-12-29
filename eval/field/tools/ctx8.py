import sys,json,os,collections
sys.path.insert(0,'code')
from ctx import ari
from contexts import truth
from plant import Repo
S=collections.defaultdict(list)
for fn in sorted(os.listdir('readings-sealed8')):
    r=fn[:-5];T=truth(json.load(open('readings-sealed8/'+fn)),Repo('sealed8/'+r).files)
    row={}
    for tag,d in(('now','run8'),('before','run8old')):
        j=json.load(open(f'{d}/{fn}'))
        for k in('contexts','areas'):
            l={f:i for i,g in enumerate(j[k]) for f in g['files']};row[tag+' '+k]=ari(l,T,True);row[tag+' '+k+' lenient']=ari(l,T,False)
        row[tag+' better']=max(row[tag+' contexts'],row[tag+' areas'])
        row[tag+' better lenient']=max(row[tag+' contexts lenient'],row[tag+' areas lenient'])
    print(f"{r:12} files {len(T):5} contexts {row['now contexts']:.2f} areas {row['before areas']:.2f} -> {row['now areas']:.2f} better {row['now better']:.2f}")
    for k,v in row.items():S[k].append(v)
for k,v in S.items():print(f'{k:26} {sum(v)/len(v):.3f}')
