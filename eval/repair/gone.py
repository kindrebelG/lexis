"""Without a judge: is a planted fault gone? By the lines the planter added: a fault is gone when the added lines that name the other
directory, the service or the copied type are no longer in any file. gone.py ORIG PLANTED FIXED"""
import json,sys,os,re,difflib,collections,random
O,W,F=sys.argv[1:4];H=os.path.dirname(os.path.abspath(__file__));P=json.load(open(H+'/../benchmark/planted.json'))
def rd(p):
    try:return open(p,errors='replace').read().split('\n')
    except OSError:return []
def added(r,f): 
    o=collections.Counter(rd(f'{O}/{r}/{f}'));return [l.strip() for l in rd(f'{W}/{r}-1/{f}') if not o[l] and len(l.strip())>12]
IMP=re.compile(r'\bimport\b|\bfrom\b|\brequire\(|^\s*use |^"[\w./-]+"$|^\w* ?"[\w./-]+"$')
out={}
for x in P:
    r=x['repo'][:-2]
    for s in'ab':
        D=f'{F}/{r}-{s}'
        for i,k in enumerate(x['faults']):
            if k['kind'] in('copied-directory','copied-type'): 
                c=[f for f in k['created']];v=not any(os.path.exists(f'{D}/{f}') for f in c)
                if not v and k['kind']=='copied-directory':
                    src=k['a'].rstrip('/');v=not os.path.exists(f'{D}/{src}')
            else:
                fs=[f for f in k['edited']+k['created'] if re.search(r'\.(tsx?|jsx?|vue|py|go|rs)$',f)]
                hold=0
                for f in fs:
                    imp=[l for l in added(r,f) if IMP.search(l)] or added(r,f)[:3]
                    now={l.strip() for l in rd(f'{D}/{f}')};hold+=any(l in now for l in imp)
                v=hold==0 if k['kind']!='tangle' else hold<=1 and hold<len(fs)
            out[f'{r}-{s}-{i}']=(k['kind'],bool(v))
json.dump(out,open(H+'/gone.json','w'),indent=0)
for s,w in(('a','with'),('b','without')):
    c=collections.Counter(v[0] for n,v in out.items() if v[1] and n.rsplit('-',2)[1]==s);print(w,sum(c.values()),dict(c))
rs=[x['repo'][:-2] for x in P];l={r:sum(out[f'{r}-a-{i}'][1]-out[f'{r}-b-{i}'][1] for i in range(10)) for r in rs};g=random.Random(1);b=sorted(sum(l[g.choice(rs)] for _ in rs) for _ in range(20000));print('lead',sum(l.values()),'95%',b[500],b[19500],l)
