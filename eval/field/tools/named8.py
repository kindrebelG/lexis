import sys;sys.path.insert(0,'code')
from named import *
if __name__=='__main__':
    names=[n for n in sorted(os.listdir('mat')) if n.startswith('sealed8@')]
    S=collections.defaultdict(list)
    for n in names:
        b,r,F,U,G,T,D=load(n);B=bodies(n);row={}
        for l,p in(('names',dict(body=.5,rounds=5,self=1)),('names+line',dict(about=.3,body=.5,rounds=5,self=1))):
            q={**BN,**p};lab=place(F,U,B,seeds(reading(b,r),q['about']),q);row[l]=ari(lab,T,True);row[l+' right']=sum(lab.get(f)==t for f,t in T.items())/len(T)
        j=json.load(open(f'run8old/{r}.json'));row['today, better of two']=max(ari({f:i for i,g in enumerate(j[k]) for f in g['files']},T,True) for k in('contexts','areas'))
        c=collections.Counter(T.values());row['all in the biggest, right']=c.most_common(1)[0][1]/len(T)
        print(f'{r:12}',{k:round(v,2) for k,v in row.items()},len(c),'contexts')
        for k,v in row.items():S[k].append(v)
    print({k:round(sum(v)/len(v),3) for k,v in S.items()})
