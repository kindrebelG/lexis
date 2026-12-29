"""Before the planting: in how many files did A use B, and B use A? Imports resolved to paths. direction.py ORIG COPIES"""
import json,sys,os,re
O,W=sys.argv[1:3];H=os.path.dirname(os.path.abspath(__file__));P=json.load(open(H+'/planted.json'))
CODE=re.compile(r'\.(tsx?|jsx?|vue|mjs|py|go|rs)$')
def files(r,p): return [os.path.relpath(os.path.join(a,f),r) for a,_,fs in os.walk(os.path.join(r,p)) for f in fs if CODE.search(f)]
def refs(r,f):
    t=open(os.path.join(r,f),errors='replace').read();d=os.path.dirname(f);out=[]
    if re.search(r'\.(tsx?|jsx?|vue|mjs)$',f):
        for m in re.findall(r'''(?:from|import|require\()\s*\(?['"]([^'"]+)['"]''',t):
            out.append(os.path.normpath(os.path.join(d,m)) if m.startswith('.') else re.sub(r'^(@|~|#[\w]*|@\w+)/','*/',m))
    elif f.endswith('.py'):
        for m,names in re.findall(r'(?m)^\s*from\s+([.\w]+)\s+import\s+\(?([\w, \n]+)',t):
            n=len(m)-len(m.lstrip('.'));base=d
            for _ in range(n-1): base=os.path.dirname(base)
            p=(base+'/' if n else '*/')+m.lstrip('.').replace('.','/')
            out+=[p.rstrip('/')]+[p.rstrip('/')+'/'+x.strip() for x in names.split(',')]
        out+=['*/'+m.replace('.','/') for m in re.findall(r'(?m)^\s*import\s+([.\w]+)',t)]
    elif f.endswith('.go'): out+=['*/'+m for m in re.findall(r'(?m)^\s*(?:import\s+)?(?:\w+\s+)?"([\w./-]+)"',t)]
    return out
def into(ref,target):
    if not ref.startswith('*/'): return ref==target or ref.startswith(target+'/')
    s=ref[2:].split('/')
    # Written from some root: the target has to end in how the path begins.
    for k in range(len(s),0,-1):
        if ('/'+target).endswith('/'+'/'.join(s[:k])) and (k>1 or '/' not in target or target.split('/')[-1] in('lib',)): return True
    x='/'.join(s);return any(x==y or x.startswith(y+'/') for y in(re.sub(r'^.*?/(src|app)/','',target),))or x.startswith(target+'/')
def n(r,a,b,skip=()): return sum(any(into(x,b) for x in refs(r,f)) for f in files(r,a) if f not in skip and not re.search(r'test|spec',f))
for x in P:
    r=x['repo'][:-2]
    for k in x['faults']:
        if k['kind'] in('reversed','tangle'):
            a,b=k['a'].rstrip('/'),k['b'].rstrip('/');o=os.path.join(O,r);w=os.path.join(W,x['repo'])
            fwd,back,now=n(o,a,b),n(o,b,a),n(w,b,a)
            print('LOOK' if fwd<2 or back or now<1 else '    ',r,k['kind'],a,'->',b,'| before',fwd,'and back',back,'| now back',now)
