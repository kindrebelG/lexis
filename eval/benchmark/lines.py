"""The stricter count of direction faults: a line of the page names a planted file as the user of something, and no line for the untouched
repository says the same (numbers aside). lines.py KEY COPIES UNTOUCHED NAME=BINARY=ARGS ..."""
import json,sys,os,re,subprocess as sp,collections
def said(t,files):
    """(file, what it uses) as told, singly or in a group: `3 files in x/ use y/ (..): a.ts:3 uses `N` of b.ts; ...`"""
    out=set()
    for l in t.splitlines():
        l=re.sub(r'‹.*','',l);g=re.search(r'files? in (\S+?)/ use (\S+?)/ ',l)
        for f in files:
            own=f[len(g[1])+1:] if g and f.startswith(g[1]+'/') else f
            for m in re.finditer(r'(?:^|[\s;])'+re.escape(own)+r'(?::\d+)?\s+uses ([^;|]*)',l): out.add((f,re.sub(r'\d+','#',(g[2]+' ' if g else '')+m[1]).strip()))
    return out
def fresh(k,t,u): return bool(said(t,k['files'])-said(u,k['files']))
if __name__=='__main__':
    K=json.load(open(sys.argv[1]));W,O=sys.argv[2:4]
    for spec in sys.argv[4:]:
        name,b,args=spec.split('=',2);c=collections.Counter()
        for r,ks in K.items():
            t,u=(sp.run([b,*[x.replace('DIR',os.path.join(d,r)+'/') for x in args.split()]],capture_output=True,text=True).stdout for d in(W,O))
            for k in ks:
                if k['kind'] in('reversed','tangle'): c[k['kind']]+=fresh(k,t,u)
        print(name,dict(c))
