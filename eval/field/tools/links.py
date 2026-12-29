"""Compare links lexis reads from names with what imports say, per language.
java/php/cs: fully qualified names; go: package paths; rust: crate dependencies (wrong if the crate is no dependency)."""
import json,subprocess,re,os,sys,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from plant import Repo,EXT
def truth(repo):
    F=repo.files; out=set(); known=set()
    byq={}; nsdir=collections.defaultdict(set)
    for f,(l,t) in F.items():
        ns=re.search(r'^[\s\ufeff]*(?:package|namespace) ([\w.\\]+)',t,re.M)
        if l in('java','php','cs') and ns:
            byq[(l,ns[1].replace('\\','.'),os.path.splitext(os.path.basename(f))[0])]=f; nsdir[(l,ns[1].replace('\\','.'))].add(f)
    godir=collections.defaultdict(set)
    for f,(l,t) in F.items():
        if l=='go':godir[os.path.dirname(f)].add(f)
    # C#: usings a whole project shares, by the directory of its .csproj
    proj={}
    for d,ds,fs in os.walk(repo.root):
        ds[:]=[x for x in ds if x not in('.git','bin','obj','node_modules')]
        for x in fs:
            if x.endswith('.csproj'):
                proj[os.path.relpath(d,repo.root)]=set(re.findall(r'<Using Include="([\w.]+)"',open(d+'/'+x,errors='replace').read()))
    of=lambda f:max((d for d in proj if f.startswith(d+'/')),key=len,default=None)
    for f,(l,t) in F.items():
        if l=='cs' and of(f):proj[of(f)]|=set(re.findall(r'^[\s\ufeff]*global using (?:static )?([\w.]+);',t,re.M))
    shared=lambda f:proj.get(of(f),set())
    memo={}
    def types(h):
        if h not in memo:memo[h]=set(re.findall(r'\b(?:class|interface|enum|struct|record|delegate \w+) (\w+)',re.sub(r'//.*','',F[h][1])))|{os.path.splitext(os.path.basename(h))[0]}
        return memo[h]
    for f,(l,t) in F.items():
        ns=re.search(r'^[\s\ufeff]*(?:package|namespace) ([\w.\\]+)',t,re.M); ns=ns and ns[1].replace('\\','.')
        words=set(re.findall(r'\w+',re.sub(r'//[^\n]*|/\*.*?\*/','',t,flags=re.S)))
        if l in('java','php'):
            known.add(f)
            for q in re.findall(r'^(?:import|use) (?:static )?\\?([\w.\\]+)',t,re.M):
                p=q.replace('\\','.').split('.')
                for i in(len(p)-1,len(p)-2):
                    h=byq.get((l,'.'.join(p[:i]),p[i])) if i>0 else None
                    if h and h!=f:out.add((f,h));break
            for h in nsdir[(l,ns)]:
                if h!=f and os.path.splitext(os.path.basename(h))[0] in words:out.add((f,h))
        if l=='cs':
            known.add(f); p=(ns or '').split('.')
            spaces=set(re.findall(r'^[\s\ufeff]*(?:global )?using (?:static )?(?:\w+ = )?([\w.]+);',t,re.M))|{'.'.join(p[:i]) for i in range(1,len(p)+1)}
            spaces|=shared(f)
            for s in spaces:
                for h in nsdir[(l,s)]:
                    if h!=f and types(h)&words:out.add((f,h))
        if l=='go':
            known.add(f)
            for alias,q in re.findall(r'^\s*(?:import )?(\w+ )?"([^"\n]+)"',t,re.M):
                d=max((d for d in godir if d and q.endswith('/'+d)),key=len,default=None)
                if not d:continue
                pk=alias.strip() or os.path.basename(d)
                names=set(re.findall(r'\b%s\.(\w+)'%re.escape(pk),t))
                for h in godir[d]:
                    if names&set(re.findall(r'^(?:type|func|const|var|\t)\s*(\w+)',F[h][1],re.M)):out.add((f,h))
            for h in godir[os.path.dirname(f)]:
                if h!=f and words&set(re.findall(r'^(?:type|func|func \([^)]*\)) (\w+)',F[h][1],re.M)):out.add((f,h))
    return out,known
def rust(root,links):
    crates={}
    for d,ds,fs in os.walk(root):
        ds[:]=[x for x in ds if x not in('target','.git')]
        if 'Cargo.toml' in fs:
            t=open(d+'/Cargo.toml').read();m=re.search(r'^name\s*=\s*"([^"]+)"',t,re.M)
            if m:crates[os.path.relpath(d,root)]=(m[1],set(re.findall(r'^([\w-]+)(?:\.workspace)?\s*=',t,re.M)))
    of=lambda f:max((c for c in crates if f.startswith(c+'/')),key=len,default=None)
    good=bad=0;ex=collections.Counter()
    for a,b,n in links:
        x,y=of(a),of(b)
        if not x or not y or not a.endswith('.rs'):continue
        if x==y or crates[y][0] in crates[x][1]:good+=1
        else:bad+=1;ex[(x,y,tuple(n[:2]))]+=1
    return good,bad,ex
if __name__=='__main__':
    exe,repos=sys.argv[1:3]
    for name in sys.argv[3:]:
        repo=Repo(repos+'/'+name);links=json.loads(subprocess.run([exe,repo.root],capture_output=True,text=True).stdout)
        if any(l=='rs' for l,_ in repo.files.values()) and name in('lemmy','meilisearch'):
            g,b,ex=rust(repo.root,links);print(f'{name:28} P {g/(g+b):.3f}  between crates that may not: {b} of {g+b}',ex.most_common(8));continue
        T,known=truth(repo);L={(a,b):n for a,b,n in links if a in known and b in repo.files}
        hit=set(L)&T;miss=T-set(L);wrong=set(L)-T
        w=collections.Counter(x for e in wrong for x in L[e][:1])
        print(f'{name:28} P {len(hit)/max(1,len(L)):.3f} R {len(hit)/max(1,len(T)):.3f}  {len(L)} read, {len(T)} true',w.most_common(5),'missed e.g.',sorted(miss)[:1])
