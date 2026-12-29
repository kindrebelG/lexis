import json,glob,os,collections,sys
H={'many-concerns','leak','two-in-one'}
def ci(k,n,z=1.96):
    p=k/n;m=(p+z*z/2/n)/(1+z*z/n);h=z*((p*(1-p)+z*z/4/n)/n)**.5/(1+z*z/n);return f'{100*p:.1f}% (95%: {100*max(0,m-h):.0f}-{100*(m+h):.0f})'
A=[]
for d in sys.argv[1:]:
    for f in sorted(glob.glob(d+'/*.claims.json')):
        g=f.replace('.claims','.labels')
        if not os.path.exists(g):print('missing',g);continue
        L={x['id']:x for x in json.load(open(g))}
        for c in json.load(open(f)):A.append((os.path.basename(f)[:-12],c,L[c['id']]))
for n,S in (('all',A),('no hunches',[a for a in A if a[1]['kind'] not in H]),('without crater',[a for a in A if a[0]!='crater'])):
    k=sum(a[2]['label']=='false' for a in S);u=sum(a[2]['label']=='true-useful' for a in S);print(n,len(S),'false',k,ci(k,len(S)),'useful',u,f'{100*u/len(S):.0f}%')
K=collections.defaultdict(collections.Counter)
for r,c,l in A:K[c['kind']][l['label']]+=1
print({k:dict(v) for k,v in K.items()})
for r,c,l in A:
    if l['label']=='false':print('##',r,c['kind'],c['subject'],'|',c['says'][:120],'\n   ',l['note'][:300],'\n   ',[(e.get('path'),e.get('line'),e['text'][:110]) for e in c['exhibits'][:3]])
