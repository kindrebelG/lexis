"""Imports that lead nowhere after the repair and did not before, both sides alike: TS/JS by path and by exported name, Python by module
and name, Go by package. dead.py FIXED"""
import os,re,sys,subprocess as sp,functools
F=sys.argv[1];X=('.ts','.tsx','.js','.jsx','.mjs','.vue','.d.ts','.json','.css','.svg','.png','.astro','')
def tree(d,rev):
    out=set(sp.run(['git','-C',d]+(['ls-tree','-r','--name-only','HEAD'] if rev else ['ls-files','-co']),capture_output=True,text=True).stdout.splitlines())
    return out if rev else {f for f in out if os.path.exists(d+'/'+f)}
def check(d,rev):
    T=tree(d,rev);dirs={os.path.dirname(f) for f in T};dirs|={x for f in list(dirs) for x in['/'.join(f.split('/')[:i]) for i in range(1,f.count('/')+1)]};bad=set();cache={}
    def rd(f):
        if f not in cache:
            try: cache[f]=(sp.run(['git','-C',d,'show','HEAD:'+f],capture_output=True).stdout.decode(errors='replace') if rev and f in changed else open(d+'/'+f,errors='replace').read())
            except OSError: cache[f]=''
        return cache[f]
    pk={f[:-3] for f in T if f.endswith('.py')}|{x for x in dirs}
    suf={}
    for p in pk:
        s=p.split('/')
        for i in range(len(s)): suf.setdefault('/'.join(s[i:]),p)
    def ts(p):
        p=re.sub(r'\?.*','',p)
        for b in(p,re.sub(r'\.(js|jsx|mjs)$','',p)):
            for e in X:
                if e and b+e in T or not e and b in T:return b+e
            for e in X[:6]:
                if f'{b}/index{e}' in T:return f'{b}/index{e}'
    roots=sorted({x for x in dirs if x.endswith(('/src','/app','/lib')) or x in('src','app','lib')}|{os.path.dirname(f) for f in T if f.endswith('package.json')},key=len)
    def gives(f,n,seen=()):
        if f in seen:return False
        t=rd(f)
        if not f.endswith(('.ts','.tsx','.js','.jsx','.mjs')) or f.endswith('.d.ts'):return True
        if re.search(r'export\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:const|let|var|function\*?|class|type|interface|enum|namespace)\s+'+re.escape(n)+r'\b',t):return True
        if re.search(r'export\s+(?:type\s+)?\*\s+as\s+'+re.escape(n)+r'\b',t):return True
        for g in re.findall(r'export\s+(?:type\s+)?\{([^}]*)\}',t):
            if n in[re.split(r'\s+as\s+',re.sub(r'^type\s+','',q.strip()))[-1] for q in g.split(',')]:return True
        if re.search(r'export\s+(?:const|let|var)\s*[\{\[][^=]*\b'+re.escape(n)+r'\b',t):return True
        for m in re.findall(r'''export\s+(?:type\s+)?\*\s*from\s*['"]([^'"]+)''',t):
            if not m.startswith('.'):return True
            q=ts(os.path.normpath(os.path.join(os.path.dirname(f),m)))
            if q is None or gives(q,n,(*seen,f)):return True
        return False
    for f in T:
        if f.endswith(('.ts','.tsx','.js','.jsx','.mjs')) and 'node_modules' not in f:
            t=re.sub(r'(?m)^\s*(//|\*).*$','',rd(f))
            for names,m in re.findall(r'''(?:import|export)\s+(?:type\s+)?([^;'"`]*?)\s*from\s*['"]([^'"]+)['"]''',t)+[('',m) for m in re.findall(r'''(?:import|require|mock|importActual)\(\s*['"]([^'"]+)['"]''',t)]:
                if m.startswith('.'): q=ts(os.path.normpath(os.path.join(os.path.dirname(f),m)))
                elif re.match(r'(@|~)/',m):
                    q=None
                    near=sorted((r for r in roots if f.startswith(re.sub(r'/?(src|app|lib)$','',r)) or not r),key=len,reverse=True)
                    for r in near:
                        q=ts(os.path.normpath(os.path.join(r,m[2:])))
                        if q:break
                else: continue
                if q is None: bad.add((f,m,''));continue
                g=re.search(r'\{([^}]*)\}',names)
                for n in(g[1].split(',') if g else []):
                    n=re.split(r'\s+as\s+',re.sub(r'^type\s+','',n.strip()))[0].strip()
                    if n and n!='default' and not gives(q,n): bad.add((f,m,n))
        elif f.endswith('.py'):
            t=rd(f)
            for m,ns in re.findall(r'(?m)^\s*from\s+([.\w]+)\s+import\s+(\([^)]*\)|[^\n#]+)',t):
                n=len(m)-len(m.lstrip('.'));b=m.lstrip('.').replace('.','/')
                if n:
                    base=os.path.dirname(f)
                    for _ in range(n-1):base=os.path.dirname(base)
                    p=(base+'/'+b).rstrip('/');p=p if p in pk else None
                    if p is None:bad.add((f,m,''));continue
                else:
                    p=suf.get(b)
                    if p is None:
                        if suf.get(b.split('/')[0]) and '/' in b:bad.add((f,m,''))
                        continue
                body=rd(p+'.py') if p+'.py' in T else rd(p+'/__init__.py')
                if '__getattr__' in body or 'import *' in body or n==0 and '/' not in b:continue
                for x in re.sub(r'#.*','',ns.strip('()')).split(','):
                    x=x.split(' as ')[0].strip()
                    if x and x!='*' and not re.search(r'\b'+re.escape(x)+r'\b',body) and p+'/'+x not in pk:bad.add((f,m,x))
        elif f.endswith('.go'):
            for m in re.findall(r'(?m)^\s*(?:import\s+)?(?:[\w.]+\s+)?"([\w./-]+)"',rd(f)):
                if 'YesPlayMusic/' in m and m.split('YesPlayMusic/')[1] not in dirs or m.startswith('pentagi/') and 'backend/'+m[8:] not in dirs:bad.add((f,m,''))
    return bad
for n in sorted(os.listdir(F)):
    d=F+'/'+n;changed=set(sp.run(['git','-C',d,'diff','--name-only','--no-renames','HEAD'],capture_output=True,text=True).stdout.splitlines())
    new=check(d,False)-check(d,True);print(n,len(new));[print('    ',*x) for x in sorted(new)[:14]]
