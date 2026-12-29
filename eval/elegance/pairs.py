import json,random,os
E='/tmp/work/elegance/'; V=os.path.expanduser('~/.cache/lexis/bench/spectrum/')
seen={'ripgrep','trpc','lexis','moody-alpha','violet','litescope'}
n=lambda r:len(json.load(open(E+'data/'+r+'.json'))['nodes'])
good=[r for r in os.listdir(V+'crafted') if not r.startswith('.') and r not in seen]; vibe=[r for r in os.listdir(V+'vibe') if not r.startswith('.') and r not in seen]
size={r:n(r) for r in good+vibe}; left=set(vibe); pairs=[]
# nearest first, each vibe-coded one once
while len(pairs)<len(good):
    done={p[0] for p in pairs}
    g,v=min(((g,v) for g in good if g not in done for v in left),key=lambda p:abs(__import__('math').log(size[p[0]]/size[p[1]])))
    pairs.append((g,v)); left.discard(v)
random.seed(20261229); out=[]
random.shuffle(pairs)
for k,(g,v) in enumerate(pairs): out.append(dict(pair=k+1,left=g,right=v,good='left') if random.random()<.5 else dict(pair=k+1,left=v,right=g,good='right'))
json.dump(out,open(E+'key.json','w'),indent=1)
for o in out: print(o,size[o['left']],size[o['right']])
