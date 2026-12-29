"""Breaks that no import tells, new since the state before: a name imported twice in a TS file, a Python test that patches an attribute its
module no longer has, a member a Go package no longer declares. other_breaks.py FIXED"""
import os,re,sys,subprocess as sp,collections
F=sys.argv[1]
def git(d,*a):return sp.run(['git','-C',d,*a],capture_output=True,text=True,errors='replace').stdout
def twice(t):
    c=collections.Counter()
    for q in re.findall(r'''(?m)^import\s+(?:type\s+)?([^;'"]*?)\s+from\s*['"]''',t):
        g=re.search(r'\{([^}]*)\}',q);names=[re.split(r'\s+as\s+',re.sub(r'^type\s+','',x.strip()))[-1] for x in (g[1].split(',') if g else [])]+re.findall(r'^(\w+)',q)
        c.update(n for n in names if n)
    return {n for n,k in c.items() if k>1}
for n in sorted(os.listdir(F)):
    d=F+'/'+n
    if not os.path.isdir(d+'/.git'):continue
    git(d,'add','-A','-N');files=git(d,'ls-files').splitlines();out=[]
    ch=set(git(d,'diff','--name-only','--no-renames','HEAD').splitlines())
    rd=lambda f:open(d+'/'+f,errors='replace').read() if os.path.isfile(d+'/'+f) else ''
    old=lambda f:git(d,'show','HEAD:'+f)
    for f in ch:
        if f.endswith(('.ts','.tsx')):out+=[(f,'twice',x) for x in twice(rd(f))-twice(old(f))]
    # Names that left a Python module, still patched by text.
    lost=collections.defaultdict(set)
    for f in ch:
        if f.endswith('.py') and rd(f) and old(f):
            top=lambda t:set(re.findall(r'(?m)^(?:async\s+)?(?:def|class)\s+(\w+)|^(\w+)\s*[:=]',t) and [a or b for a,b in re.findall(r'(?m)^(?:async\s+)?(?:def|class)\s+(\w+)|^(\w+)\s*[:=]',t)])|{x.split(' as ')[-1].strip(' ()\n') for m in re.findall(r'(?m)^(?:from\s+\S+\s+)?import\s+(\([^)]*\)|.*)',t) for x in m.split(',')}
            lost[f]=top(old(f))-top(rd(f))
    for f in files:
        if f.endswith('.py') and re.search(r'(^|/)(tests?/|test_)',f):
            t=rd(f)
            for m,names in lost.items():
                stem=m[:-3].split('/')[-1]
                for x in names:
                    if re.search(r'''['"][\w.]*\b'''+re.escape('.'.join(m[:-3].split('/')[-2:]))+r'\.'+re.escape(x)+r'''\b''',t) or re.search(r'setattr\(\s*(\w+)\s*,\s*[\'"]'+re.escape(x)+r'[\'"]',t) and re.search(r'\b'+re.escape(stem)+r'\b',t):out.append((f,'patches',m+' '+x))
    # pkg.Name in Go files, where the package lost Name.
    gone=collections.defaultdict(set);decl=lambda t:set(re.findall(r'(?m)^(?:func|type|var|const)\s+([A-Z]\w*)|^\t([A-Z]\w*)\s*(?:=|\w)',t) and [a or b for a,b in re.findall(r'(?m)^(?:func|type|var|const)\s+([A-Z]\w*)|^\t([A-Z]\w*)\s*(?:=|\w)',t)])
    for f in ch:
        if f.endswith('.go'):gone[os.path.dirname(f)]|=decl(old(f))
    for p in gone:
        for f in files:
            if f.endswith('.go') and os.path.dirname(f)==p:gone[p]-=decl(rd(f))
    for f in files:
        if f.endswith('.go'):
            t=rd(f)
            for p,names in gone.items():
                if re.search(r'"[\w./-]*'+re.escape(p.split('internal/')[-1].split('pkg/')[-1])+r'"',t):out+=[(f,'gone from '+p,x) for x in names if re.search(r'\b'+re.escape(p.split('/')[-1])+r'\.'+x+r'\b',re.sub(r'//.*','',t))]
    print(n,len(out));[print('    ',*x) for x in out[:10]]
