import sys,json,collections,math,re,os
sys.path.insert(0,'code')
from idle import R
from levels import auc
N={}
def names(r):
    if r not in N:
        p=f'names/{r}.json';N[r]={f['path']:f for f in json.load(open(p))['files']} if os.path.exists(p) else {}
    return N[r]
def go(kind,feat):
    S=[(x,feat(x)) for x in R if x[2]['kind']==kind];S=[(x,f) for x,f in S if f]
    print(kind,len(S),'useful',sum(x[3]=='true-useful' for x,_ in S))
    for k in S[0][1]:
        v=[f[k] for _,f in S];y=[x[3]=='true-useful' for x,_ in S];q=sorted(v);cut=[q[int(len(q)*p)] for p in(.33,.5,.67,.8)]
        out=[]
        for c in sorted(set(cut)):
            hi=[b for a,b in zip(v,y) if a>=c];out.append(f'>={c:.3g}: {sum(hi)}/{len(hi)}={sum(hi)/max(1,len(hi)):.2f}')
        print(f'  {k:14} AUC {auc(v,y):.2f}',' '.join(out))
def twice(x):
    c=x[2];n=names(x[1]);ex=c['exhibits'];many='of the same concepts' in c['says']
    ins=[];ln=[]
    for e in ex:
        f=n.get(e['path'])
        if f:
            ln.append(f['lines']);ins+=[d[2] for d in f['declared'] if d[0]==c['subject']]
    paths=[e['path'] for e in ex if e.get('path')];common=os.path.commonpath(paths) if len(paths)>1 else ''
    lang={n[e['path']]['lang'] for e in ex if e['path'] in n}
    return dict(inside=min(ins) if ins else 0,maxin=max(ins) if ins else 0,lines=min(ln) if ln else 0,copies=-len(ex),differ='differ' in c['says'],many=many,near=len([p for p in common.split('/') if p]),depth=-max([len(p.split('/')) for p in paths] or [0]),users=max([n[p]['users'] for p in paths if p in n] or [0]),minusers=min([n[p]['users'] for p in paths if p in n] or [0]))
go('written-twice',twice)
def dirn(x):
    s=x[2]['says'];nums=[int(a) for a in re.findall(r'\((\d+) links',s)];back=re.search(r'in (?:at least )?(\d+) place',s);n=names(x[1])
    e=[a for a in x[2]['exhibits'] if a.get('path')];sub=x[2]['subject'].rstrip('/');m=re.search(r'by (\S+?)/? \(',s);o=m.group(1).rstrip('/') if m else ''
    size=lambda d:sum(p.startswith(d+'/') for p in n)
    a,b=size(sub),size(o) if o else 0
    return dict(links=nums[0] if nums else 0,back=int(back.group(1)) if back else 0,ratio=(nums[0] if nums else 0)/max(1,int(back.group(1)) if back else 1),depth=-sub.count('/'),size=min(a,b),sizeA=a,sizeB=b,exhibits=len(e),shared=len([1 for p,q in zip(sub.split('/'),o.split('/')) if p==q]))
go('against-the-grain',dirn)
def ent(x):
    s=x[2]['says'];nums=[int(a) for a in re.findall(r'(\d+)',re.sub(r'\S*/\S*','',s))];return dict(least=min(nums) if nums else 0,most=max(nums) if nums else 0,depth=-x[2]['subject'].count('/'),share=min(nums)/max(nums) if nums else 0)
go('entangled',ent);go('hub',ent)
