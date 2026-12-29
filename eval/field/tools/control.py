import sys;sys.path.insert(0,'code')
from proto import *
def depth(fs,k):
    # below the part of the path nearly all files share
    pre=[]
    while True:
        c=collections.Counter(f.split('/')[len(pre)] for f in fs if f.split('/')[:len(pre)]==pre and len(f.split('/'))>len(pre)+1)
        if not c or c.most_common(1)[0][1]<.9*len(fs):break
        pre.append(c.most_common(1)[0][0])
    g=collections.defaultdict(list)
    for f in fs:g['/'.join(f.split('/')[:-1][:len(pre)+k])].append(f)
    return [x for x in g.values() if len(x)>=3]
R=collections.defaultdict(list)
for name in sorted(os.listdir('dev')):
    r,fs,L,W=load(name,False);t=truth(json.load(open(f'readings/{name}.json')),fs)
    for k in(1,2,3):R[f'depth {k}'].append((name[:7],score(depth(fs,k),t)))
    _,G=graph(fs,L,W,1,1);R['cut'].append((name[:7],score(cut(fs,G,merge=False),t)))
    rnd=random.Random(1);p=list(range(len(fs)))
    rnd.shuffle(p);H={tuple(sorted((p[a],p[b]))):w for (a,b),w in G.items()}
    R['cut, evidence shuffled'].append((name[:7],score(cut(fs,H,merge=False),t)))
for k,v in R.items():
    ok=[s for _,s in v if s['P'] is not None];print(f"{k:24} P {sum(s['P'] for s in ok)/len(ok):.2f} R {sum(s['R'] for s in ok)/len(ok):.2f} ARI {sum(s['ari'] for s in v and [x for _,x in v])/len(v):.2f} |",' '.join(f"{n}:{s['ari']:.2f}/{s['groups']}" for n,s in v))
