"""Is a forgotten file found? Real commits that take away a file of code: everything as committed, but one file that dropped its import of it is
left as it was. forgotten.py LEXIS PER_REPO SEED REPO ..."""
import json,sys,os,re,random,subprocess as sp,tempfile,collections
L,N,seed,*R=sys.argv[1:];g=random.Random(seed);CODE=re.compile(r'\.(tsx?|jsx?|mjs|py|go|rs)$');c=collections.Counter()
def git(r,*a,env=None):return sp.run(['git','-C',r,*a],capture_output=True,text=True,errors='replace',env=dict(os.environ,GIT_NO_LAZY_FETCH='1',GIT_AUTHOR_NAME='t',GIT_AUTHOR_EMAIL='t@t',GIT_COMMITTER_NAME='t',GIT_COMMITTER_EMAIL='t@t',**(env or {}))).stdout
IMP=re.compile(r'\bfrom\b|\bimport\b|\brequire\(|\buse\b|\bmod\b')
for r in R:
    found=[]
    for x in git(r,'log','--first-parent','-n','1500','--no-renames','--format=%x00%H','--name-status').split('\0')[1:]:
        h,*f=x.strip().split('\n');f=[y.split('\t') for y in f if '\t' in y and CODE.search(y)]
        gone=[y[1] for y in f if y[0]=='D'];ch=[y[1] for y in f if y[0]=='M']
        if gone and ch and len(f)<=150: found.append((h,gone,ch))
    g.shuffle(found);n=0
    for h,gone,ch in found:
        if n>=int(N):break
        pick=None
        for p in g.sample(ch,min(40,len(ch))):
            old,new=git(r,'show',f'{h}~1:{p}'),git(r,'show',f'{h}:{p}')
            for d in gone:
                s=re.sub(r'\.\w+$','',d).split('/');s=[y for y in s if y not in('index','mod','__init__')]
                if len(s)<2 or (p.rsplit('.',1)[-1][:2] if p[-2:]!='js' else 'ts') not in (d.rsplit('.',1)[-1],'ts','js')[0 if p.endswith(('.py','.go','.rs')) else 1:]:continue
                pat=re.compile(re.escape(s[-1])+r'''(\.js|\.ts|\.tsx)?['";:]|[.:]'''+re.escape(s[-1])+r'\b')
                ls=[l for l in old.split('\n') if IMP.search(l) and pat.search(l)]
                # The path as written has to be the file that went.
                ok=[l for l in ls if l not in new.split('\n') and (not re.search(r"""['"]\.""",l) or os.path.normpath(os.path.join(os.path.dirname(p),re.search(r"""['"](\.[^'"]*)""",l)[1])).split('.')[0].replace('/index','')=='/'.join(s).split('.')[0])]
                if ok: pick=(p,d,ok[0]);break
            if pick:break
        if not pick:continue
        p,d,l=pick;n+=1
        with tempfile.TemporaryDirectory() as t:
            e={'GIT_INDEX_FILE':t+'/i'};git(r,'read-tree',h,env=e);mode,_,blob=git(r,'ls-tree',h+'~1',p).split()[:3];git(r,'update-index','--cacheinfo',f'{mode},{blob},{p}',env=e)
            tree=git(r,'write-tree',env=e).strip()
        k=git(r,'commit-tree',tree,'-p',h+'~1','-m','x').strip()
        q=sp.run([L,'review',h+'~1',k,'--repo',r,'--json'],capture_output=True,text=True);
        if q.returncode:c['failed']+=1;print('failed',os.path.basename(r),h[:9],q.stderr[:160]);continue
        hit=any(x['path']==p for x in json.loads(q.stdout)['loose']);lang=p.rsplit('.',1)[-1];c[lang,'found' if hit else 'missed']+=1
        if not hit:print('missed',os.path.basename(r),h[:9],p,'<-',d,'|',l.strip()[:120])
print(dict(c))
