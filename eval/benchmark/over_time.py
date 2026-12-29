"""Part 1 again, one measure for the output of every build: a line that names the place of the fault and that the untouched repository
does not get, numbers aside. over_time.py KEY COPIES UNTOUCHED NAME=BINARY=ARGS ..."""
import json,sys,os,re,subprocess as sp,collections
def lines(t): return {re.sub(r'\d+','#',re.sub(r'‹.*','',l)).strip() for l in t.splitlines()}
def names(l,k):
    g=re.search(r'files? in (\S+?)/ use',l)
    for f in k['files']:
        f=re.sub(r'\d+','#',f)
        if f in l or g and f.startswith(g[1]+'/') and re.search(r'[\s;]'+re.escape(f[len(g[1])+1:])+r'\b',l): return True
    w=[re.sub(r'\d+','#',x) for x in k['where']]
    if k['kind']=='tangle': return all(re.search(re.escape(x)+r'(?=[/\s:,`]|$)',l) for x in w)
    return k['kind']=='copied-directory' and w[0] in l
if __name__=='__main__':
    K=json.load(open(sys.argv[1]));W,O=sys.argv[2:4];kinds=['reversed','tangle','leak','copied-type','copied-directory']
    print('| build | found of 100 | '+' | '.join(kinds)+' |');print('|'+'---|'*7)
    for spec in sys.argv[4:]:
        name,b,args=spec.split('=',2);c=collections.Counter()
        for r,ks in K.items():
            t,u=(lines(sp.run([b,*[x.replace('DIR',os.path.join(d,r)+'/') for x in args.split()]],capture_output=True,text=True).stdout) for d in(W,O))
            for k in ks: c[k['kind']]+=any(names(l,k) for l in t-u)
        print(f'| {name} | **{sum(c.values())}** | '+' | '.join(str(c[k]) for k in kinds)+' |')
