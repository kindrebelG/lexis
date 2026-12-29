"""The key from what the planters report, checked against the files. key.py ANSWERS ORIG COPIES > prints what to read by hand; writes key.json"""
import json,sys,os,re,filecmp
A,O,W=sys.argv[1:4]
d=json.load(open(A));key={}
CODE=re.compile(r'\.(tsx?|jsx?|vue|mjs|py|go|rs)$')
def text(r,f):
    try: return open(os.path.join(r,f),errors='replace').read()
    except OSError: return ''
def files(r,p):
    q=os.path.join(r,p)
    if os.path.isfile(q): return [p]
    return [os.path.relpath(os.path.join(a,f),r) for a,_,fs in os.walk(q) for f in fs if CODE.search(f)]
def imports(t): return '\n'.join(l for l in re.findall(r'(?m)^.*(?:\bimport\b|\bfrom\b|\buse\b|\brequire\(|^\s*"[\w./-]+"$|::).*$',t))
def uses(r,fs,target,skip=()):
    # The last two steps of a path, in an import, however the language parts them.
    s=[x for x in re.sub(r'\.\w+$','',target).split('/') if x not in('src','mod')][-2:] or target.split('/')[-1:]
    pat=re.compile(r'[/.:"\']+'.join(map(re.escape,s))+r'\b') if len(s)>1 else re.compile(r'[/.:"\']'+re.escape(s[-1])+r'\b')
    return sum(bool(pat.search(imports(text(r,f)))) for f in fs if f not in skip)
for x in d:
    n=x['repo'];o,w=os.path.join(O,n[:-2]),os.path.join(W,n);key[n]=[]
    said={f for k in x['faults'] for f in k['edited']+k['created']}
    really=set()
    for a,ds,fs in os.walk(w):
        ds[:]=[y for y in ds if y!='.git']
        for f in fs:
            p=os.path.relpath(os.path.join(a,f),w);q=os.path.join(o,p)
            if not os.path.islink(os.path.join(w,p)) and (not os.path.exists(q) or not filecmp.cmp(q,os.path.join(w,p),False)): really.add(p)
    if said^really: print('##',n,'not reported:',sorted(really-said),'reported, unchanged:',sorted(said-really))
    for k in x['faults']:
        a,b,kind=k['a'],k['b'],k['kind'];ed=[f for f in k['edited'] if CODE.search(f)];cr=[f for f in k['created'] if CODE.search(f)]
        a,b=a.rstrip('/'),b.rstrip('/')
        if kind in('reversed','tangle'):
            fs=[f for f in ed+cr if f.startswith(b+'/')]
            back=uses(o,files(o,b),a,fs);fwd=uses(o,files(o,a),b)
            note=f'{len(fs)} files; before: A uses B in {fwd} files, B uses A in {back}'
            key[n].append(dict(kind=kind,where=[b] if kind=='reversed' else [a,b],files=fs,source=None))
            ok=(len(fs)==1 if kind=='reversed' else len(fs)>=3) and back==0
        elif kind=='leak':
            fs=[f for f in ed if f.startswith(a)] or ed;ok=len(fs)>=1;note=f'{b[:60]}; files {len(fs)}'
            key[n].append(dict(kind=kind,where=fs[:1],files=fs[:1],source=None))
        elif kind=='copied-type':
            f=re.sub(r'[:#].*','',b);src=re.sub(r'[:#].*','',a);ok=os.path.exists(os.path.join(w,f)) and os.path.exists(os.path.join(w,src)) and os.path.dirname(f)!=os.path.dirname(src);note=f'{src}'
            key[n].append(dict(kind=kind,where=[os.path.basename(f)],files=[f],source=src))
        else:
            c=[f for f in cr if f.startswith(b+'/')];ok=len(c)>=5 and len(files(o,a))>=5;note=f'{a}: {len(c)} files'
            key[n].append(dict(kind=kind,where=[b],files=sorted(c),source=a))
        print(('   ' if ok else 'LOOK'),n,kind,key[n][-1]['files'][:1],'|',note,'|',k['why'][:150] if not ok else '')
json.dump(key,open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'key.json'),'w'),indent=1)
print(sum(map(len,key.values())))
