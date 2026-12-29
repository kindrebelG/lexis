import json,glob,os,collections,sys
d,res=sys.argv[1:3]
def ci(k,n,z=1.96):
    p=k/n;m=(p+z*z/2/n)/(1+z*z/n);h=z*((p*(1-p)+z*z/4/n)/n)**.5/(1+z*z/n);return f'{100*p:.1f}% (95%: {100*max(0,m-h):.0f}-{100*(m+h):.0f})'
A=[]
for f in sorted(glob.glob(d+'/*.claims.json')):
    r=os.path.basename(f)[:-12];J=json.load(open(f'{res}/{r}.json'))['claims'];L={x['id']:x for x in json.load(open(f.replace('.claims','.labels')))}
    assert set(L)==set(range(len(J))),r
    A+=[(r,c,L[i]) for i,c in enumerate(J)]
st=[a for a in A if not a[1]['hunch']]
for n,S in (('stated',st),('hunches',[a for a in A if a[1]['hunch']]),('all',A),('stated: one file twice',[a for a in st if 'nearly the same file' in a[1]['says']])):
    k=sum(a[2]['label']=='false' for a in S);u=sum(a[2]['label']=='true-useful' for a in S);print(f'{n:24} {len(S):4} false {k} = {ci(k,len(S))} useful {u} = {100*u/len(S):.0f}%')
K=collections.defaultdict(collections.Counter)
for r,c,l in st:K[c['kind']][l['label']]+=1
print({k:dict(v) for k,v in K.items()});print({r:f"{sum(a[2]['label']=='false' for a in st if a[0]==r)}/{sum(a[0]==r for a in st)}" for r in sorted({a[0] for a in st})})
for r,c,l in A:
    if l['label']=='false':print('##','HUNCH' if c['hunch'] else 'STATED',r,c['kind'],c['subject'][:120],'|',c['says'][:110],'\n   ',next(str(v) for k,v in l.items() if k not in('id','label'))[:260])
