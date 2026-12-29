import sys,json,os,glob;sys.path.insert(0,'code')
from levels import spear
n=0
for f in sorted(glob.glob('levels8/*.levels.json')):
    L=json.load(open(f));assert sorted(x['id'] for x in L)==list(range(20)),f;n+=20
print(n,'files, complete')
a=[];b=[];m=[];k=[]
for f in sorted(glob.glob('levels8b/*.levels.json')):
    A={x['id']:x for x in json.load(open(f.replace('levels8b','levels8')))};B={x['id']:x for x in json.load(open(f))}
    a+=[A[i]['level'] for i in range(20)];b+=[B[i]['level'] for i in range(20)];m+=[A[i]['mixes'] for i in range(20)];k+=[B[i]['mixes'] for i in range(20)]
po=sum(x==y for x,y in zip(m,k))/60;pe=(sum(m)*sum(k)+(60-sum(m))*(60-sum(k)))/3600
print('reader and reader: level',round(spear(a,b),2),'within one step',sum(abs(x-y)<=1 for x,y in zip(a,b)),'of 60, mixes kappa',round((po-pe)/(1-pe),2))
