"""Do altitude and separation agree with readers? levels.py LEXIS LEVELSDIR REPOS..."""
import sys,json,os,subprocess,collections
def ranks(v):
    o=sorted(range(len(v)),key=lambda i:v[i]);r=[0]*len(v);i=0
    while i<len(o):
        j=i
        while j+1<len(o) and v[o[j+1]]==v[o[i]]:j+=1
        for k in range(i,j+1):r[o[k]]=(i+j)/2
        i=j+1
    return r
def corr(a,b):
    n=len(a);x,y=sum(a)/n,sum(b)/n;c=sum((p-x)*(q-y) for p,q in zip(a,b));d=(sum((p-x)**2 for p in a)*sum((q-y)**2 for q in b))**.5
    return c/d if d else 0
def spear(a,b):return corr(ranks(a),ranks(b))
def auc(s,y):
    p=[a for a,b in zip(s,y) if b];n=[a for a,b in zip(s,y) if not b]
    return sum((a>b)+.5*(a==b) for a in p for b in n)/(len(p)*len(n)) if p and n else float('nan')
def load(exe,d,bases):
    rows=[]
    for fn in sorted(os.listdir(d)):
        if not fn.endswith('.levels.json'):continue
        r=fn[:-12];root=next(f'{b}/{r}' for b in bases if os.path.isdir(f'{b}/{r}'))
        S={f['path']:f for f in json.loads(subprocess.run([exe,'scan',root,'--json','-','-q'],capture_output=True,text=True).stdout)['files']}
        P={x['id']:x['path'] for x in json.load(open(f'{d}/{r}.files.json'))}
        for l in json.load(open(f'{d}/{fn}')):rows.append(dict(l,repo=r,path=P[l['id']],s=S.get(P[l['id']])))
    return rows
if __name__=='__main__':
    rows=load(sys.argv[1],sys.argv[2],sys.argv[3:]);have=[r for r in rows if r['s'] and r['s']['altitude'] is not None]
    print(len(rows),'files,',len(rows)-len(have),'without altitude')
    print('altitude ~ level  pooled',round(spear([r['s']['altitude'] for r in have],[r['level'] for r in have]),2))
    per=[]
    for repo in sorted({r['repo'] for r in have}):
        h=[r for r in have if r['repo']==repo];c=spear([r['s']['altitude'] for r in h],[r['level'] for r in h]);per.append(c);print(f'   {repo:24}{c:5.2f}',end='')
    print('\n   mean within a repository',round(sum(per)/len(per),2))
    pairs=[(a,b) for a in have for b in have if a['repo']==b['repo'] and a['level']-b['level']>=2]
    print('   of two files 2+ levels apart, the higher one is higher:',round(sum((a['s']['altitude']>b['s']['altitude'])+.5*(a['s']['altitude']==b['s']['altitude']) for a,b in pairs)/len(pairs),2),len(pairs))
    for i,n in enumerate(('function','file')):
        h=[r for r in have if r['s']['soc'][i] is not None and r['s']['soc'][i]>=0]
        print(f'separation[{n}] tells mixes: AUC',round(auc([-r['s']['soc'][i] for r in h],[r['mixes'] for r in h]),2),len(h),sum(r['mixes'] for r in h))
    print('altitude nearness to .5 tells mixes: AUC',round(auc([-abs(r['s']['altitude']-.5) for r in have],[r['mixes'] for r in have]),2))
