import sys,json,os,glob,math,collections
sys.path.insert(0,'code')
from ctx import parts
L='/tmp/code/lexis/eval/field/levels/'
def rank(v):
    o=sorted(range(len(v)),key=lambda i:v[i]);r=[0]*len(v);i=0
    while i<len(o):
        j=i
        while j+1<len(o) and v[o[j+1]]==v[o[i]]:j+=1
        for k in range(i,j+1):r[o[k]]=(i+j)/2
        i=j+1
    return r
def spear(a,b):
    a,b=rank(a),rank(b);n=len(a);ma,mb=sum(a)/n,sum(b)/n;c=sum((x-ma)*(y-mb) for x,y in zip(a,b));d=math.sqrt(sum((x-ma)**2 for x in a)*sum((y-mb)**2 for y in b));return c/d if d else 0
D={}
for s in('dev','sealed-5'):
    for f in sorted(glob.glob(L+s+'/*.levels.json')):
        r=os.path.basename(f)[:-12];m=glob.glob(f'mat/*@{r}.json')
        if not m:print('no material',r);continue
        P={x['id']:x['path'] for x in json.load(open(f.replace('.levels','.files')))};D[s,r]=(m[0],{P[x['id']]:x['level'] for x in json.load(open(f))})
FE=collections.OrderedDict()
def feats(path):
    j=json.load(open(path));F=j['files'];W=j['words'];n=len(F);G={w:v[2] for w,v in W.items()}
    decl=collections.Counter();typ=collections.Counter();tw=collections.Counter()
    for f in F:
        for d in f['declared']:
            decl[d[0]]+=1
            if d[1] in'tc':
                typ[d[0]]+=1
                for w in set(parts(d[0])):tw[w]+=1
    df=collections.Counter(w for f in F for w in {x for m in f['mentions'] for x in parts(m[0])}|{x for d in f['declared'] for x in parts(d[0])})
    top=sum(tw.values()) or 1;out={}
    nt=sum(typ.values()) or 1
    for f in F:
        names={m[0] for m in f['mentions']}|{d[0] for d in f['declared']}|set(f['bound'])
        g=[];g2=[];own=tot=0;ownT=0;sub=0;cnt=0
        for x in names:
            ws=parts(x);gs=[G.get(w) for w in ws];gs=[v for v in gs if v is not None]
            if gs:g.append(sum(gs)/len(gs))
            # the collection's own subjects: words many of its types are named with
            hs=[max(G.get(w) or 0,min(4,4*math.sqrt(tw[w]/nt/.05)) if tw[w]>=3 else 0) if (G.get(w) is not None or tw[w]>=3) else None for w in ws];hs=[v for v in hs if v is not None]
            if hs:g2.append(sum(hs)/len(hs))
        for m in f['mentions']:
            if m[1]:continue
            tot+=1;own+=decl[m[0]]>0;ownT+=typ[m[0]]>0
        for m in f['mentions']:
            for w in parts(m[0]):cnt+=1;sub+=tw[w]
        p=[G.get(w) for w in parts(f['path'].rsplit('.',1)[0])];p=[v for v in p if v is not None]
        nm=[G.get(w) for w in parts(f['path'].rsplit('/',1)[-1].split('.')[0])];nm=[v for v in nm if v is not None]
        br=[m for m in f['mentions'] if m[1]];fo=sum(decl[m[0]]==0 for m in br)/len(br) if br else 0
        out[f['path']]=dict(alt=sum(g)/len(g) if g else 1,alt2=sum(g2)/len(g2) if g2 else 1,own=own/tot if tot else 0,ownT=ownT/tot if tot else 0,sub=math.log(1+sub/max(1,cnt)),path=sum(p)/len(p) if p else 1,name=sum(nm)/len(nm) if nm else 1,foreign=-fo,users=-math.log(1+f['users']),uses=math.log(1+len(f['uses'])))
    return out
if __name__=='__main__':
    X=[]
    for (s,r),(m,T) in D.items():
        f=feats(m);X.append((s,r,[(f[p],l) for p,l in T.items() if p in f]))
    K=list(X[0][2][0][0]);print(sum(len(x[2]) for x in X),'files')
    for k in K:
        v={s:[spear([a[k] for a,_ in x],[l for _,l in x]) for ss,r,x in X if ss==s] for s in('dev','sealed-5')};print(f'{k:8}',{s:round(sum(c)/len(c),2) for s,c in v.items()})
    # rank within a repository, then a sum of a few, weights by least squares on the other repositories
    def z(x,k):
        r=rank([a[k] for a,_ in x]);n=len(r);return [(t-(n-1)/2)/n for t in r]
    def solve(A,b):
        n=len(b);M=[r[:]+[b[i]] for i,r in enumerate(A)]
        for i in range(n):
            q=max(range(i,n),key=lambda q:abs(M[q][i]));M[i],M[q]=M[q],M[i]
            for q in range(n):
                if q!=i:
                    c=M[q][i]/M[i][i];M[q]=[u-c*v for u,v in zip(M[q],M[i])]
        return [M[i][n]/M[i][i] for i in range(n)]
    def loo(ks):
        Z=[([z(x,k) for k in ks],z([({'l':l},l) for _,l in x],'l')) for _,_,x in X];o={}
        for i,(s,r,x) in enumerate(X):
            R=[(c,y) for q,(f,t) in enumerate(Z) if q!=i for *c,y in zip(*f,t)]
            A=[[sum(c[a]*c[b] for c,_ in R)+(1 if a==b else 0) for b in range(len(ks))] for a in range(len(ks))];w=solve(A,[sum(c[a]*y for c,y in R) for a in range(len(ks))])
            o[s,r]=spear([sum(u*v for u,v in zip(w,c)) for c in zip(*Z[i][0])],[l for _,l in x])
        return o
    for ks in(['alt'],['alt','path'],['alt','name'],['alt','alt2'],['alt','own'],['alt','path','own'],['alt','alt2','path','own','users'],K):
        o=loo(ks);print(ks,{s:round(sum(v for (a,_),v in o.items() if a==s)/sum(a==s for a,_ in o),3) for s in('dev','sealed-5')})
    print({r:round(v,2) for (s,r),v in loo(['alt']).items()})
