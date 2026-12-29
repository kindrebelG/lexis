"""Reviews of one change against a clock. pr_score.py KEY LOG_DIR ROUND SECONDS ANSWERS"""
import json,glob,os,re,sys,random,collections,statistics as St
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from grade import hit,norm
KEY,LOG,RND,BOX,ANS=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4]),sys.argv[5]
K=json.load(open(KEY));MOST=12
clean=lambda p:re.sub(r'^(before|after|a|b)/','',re.sub(r'^.*/(before|after)/','',norm(p)))
runs=collections.defaultdict(dict)
for f in glob.glob(f'{LOG}/{RND}-*.jsonl'):
    m=re.match(RND+r'-(.+)-([ab])(\d)\.',os.path.basename(f));L=[json.loads(l) for l in open(f)];t0=L[0]['at']
    runs[m[1],m[2]][int(m[3])]=[(x['at']-t0,dict(kind=x['kind'],paths=[clean(p) for p in x['paths']])) for x in L if x['what']=='say' and x['at']-t0<=BOX][:MOST]
found=lambda c,r,t:[hit(k,[q for a,q in c if a<=t and q['kind']==k['kind']]) for k in K[r]]
other=lambda c,r:[q for _,q in c if not any(k['kind']==q['kind'] and hit(k,[q]) for k in K[r])]
def ci(d):
    g=random.Random(1);o=sorted(sum(g.choice(d) for _ in d) for _ in range(20000));return f'{sum(d):+.1f} (95% {o[500]:.1f} to {o[19500]:.1f})'
n=sum(map(len,K.values()));print(sum(len(v) for v in runs.values()),'runs,',len(K),'changes,',n,'planted mistakes')
for t in[x for x in(15,30,45,60,90,120) if x<=BOX]:
    s={a:{r:St.mean(sum(found(c,r,t)) for c in runs[r,a].values()) for r in K} for a in'ab'}
    print(f'  by {t:3} s   with {sum(s["a"].values()):5.1f}   without {sum(s["b"].values()):5.1f}   lead {ci([s["a"][r]-s["b"][r] for r in K])}')
for kind in('reversed','tangle','leak','copied-type','copied-directory'):
    v={a:St.mean([found(c,r,BOX)[i] for r in K for i,k in enumerate(K[r]) if k['kind']==kind for c in runs[r,a].values()]) for a in'ab'};print(f'    {kind:17} with {v["a"]:.0%} without {v["b"]:.0%}')
for a in'ab':
    C=[(r,c) for r in K for c in runs[r,a].values()];both=either=0;Jd=[]
    for r in K:
        x,y=(runs[r,a][i] for i in(1,2));p,q=found(x,r,BOX),found(y,r,BOX);both+=sum(i and j for i,j in zip(p,q));either+=sum(i or j for i,j in zip(p,q))
        A,B=({(q['kind'],q['paths'][0]) for _,q in z} for z in(x,y));Jd.append(len(A&B)/max(1,len(A|B)))
    print('with   ' if a=='a' else 'without',f'findings {St.mean(len(c) for _,c in C):.1f}  others {St.mean(len(other(c,r)) for r,c in C):.1f}  first {St.mean(c[0][0] for _,c in C if c):.0f}s last {St.mean(c[-1][0] for _,c in C if c):.0f}s  found by both runs {both}/{either}={both/max(1,either):.0%}  all findings in both {St.mean(Jd):.0%}')
o=json.load(open(ANS));o=o['result'] if isinstance(o,dict) else o;o=json.loads(o) if isinstance(o,str) else o;g=collections.defaultdict(list)
for x in o:g[x['repo'],x['lexis']].append(x['r']['grade'])
for l in(True,False):
    v=[g[r,l] for r in K];print('grade','with   ' if l else 'without',f'mean {St.mean(sum(v,[])):.2f}, two runs differ by {St.mean(abs(a-b) for a,b in v):.2f}, same in {sum(a==b for a,b in v)} of {len(v)}')
