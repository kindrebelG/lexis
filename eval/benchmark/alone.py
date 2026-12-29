"""Lexis by itself, old builds and new, on the same copies. alone.py KEY COPIES UNTOUCHED NAME=BINARY=ARGS ...
A place that the build names in the untouched repository too is not counted as found: it was not named for the fault."""
import json,sys,os,subprocess as sp,time,collections
K=json.load(open(sys.argv[1]));W,O=sys.argv[2:4];kinds=['reversed','tangle','leak','copied-type','copied-directory']
def shown(k,t):
    # The place of the fault stands on the page.
    if k['kind']=='tangle': return any(f in t for f in k['files']) or all(w+'/' in t or w+' ' in t or w+'\n' in t or w+'`' in t for w in k['where'])
    if k['kind']=='copied-directory': return k['where'][0] in t
    return k['files'][0] in t
print('| build | found of 100 | named, whatever for | '+' | '.join(kinds)+' | lines a page | seconds, median and most |');print('|---|---|'+'---|'*8)
for spec in sys.argv[4:]:
    name,b,args=spec.split('=',2);c=collections.Counter();every=0;lines=[];secs=[]
    for r,ks in K.items():
        a=time.time();t=sp.run([b,*[x.replace('DIR',os.path.join(W,r)) for x in args.split()]],capture_output=True,text=True).stdout;secs.append(time.time()-a);lines.append(len(t.splitlines()))
        u=sp.run([b,*[x.replace('DIR',os.path.join(O,r)+'/') for x in args.split()]],capture_output=True,text=True).stdout
        for k in ks:
            every+=shown(k,t);c[k['kind']]+=shown(k,t) and not shown(k,u)
    secs.sort();print(f'| {name} | **{sum(c.values())}** | {every} | '+' | '.join(str(c[k]) for k in kinds)+f' | {sum(lines)/len(lines):.0f} | {(secs[4]+secs[5])/2:.1f}, {secs[-1]:.1f} |')
