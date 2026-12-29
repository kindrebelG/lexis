# Commits that empty a directory of source: at least 8 files and 80% of it gone.
import subprocess,sys,re,os
from collections import Counter
skip=re.compile(r'(^|/)(tests?|__tests__|__mocks__|e2e|fixtures?|docs?|examples?|playgrounds?|bench\w*|snapshots?|vendor|node_modules|dist|generated|__snapshots__|website|www|locales?|i18n|migrations|storybook|stories|icons|testdata|resources)(/|$)|\.(test|spec|snap|d|stories)\.')
code=re.compile(r'\.(ts|tsx|js|jsx|rs|vue|svelte|go)$')
for repo in sys.argv[1:]:
    p=subprocess.run(['git','--no-optional-locks','-C',repo,'log','--reverse','--first-parent','-m','--no-renames','--diff-filter=AD','--name-status','--format=@%h|%ad|%s','--date=short'],capture_output=True,text=True,errors='replace').stdout
    here=Counter();out=[];cur=None;gone=Counter();add=[];names=Counter()
    def dirs(f):
        q=f.split('/')[:-1];return ['/'.join(q[:k]) for k in range(1,len(q)+1)]
    def flush():
        if cur is None:return
        new=Counter();base=set(os.path.basename(a) for a in add)
        big=[d for d,c in gone.items() if c>=8 and c>=.8*here[d]]
        top=[d for d in big if not any(d.startswith(e+'/') for e in big)]
        for d in top:
            mv=sum(1 for f in rem if f.startswith(d+'/') and os.path.basename(f) in base)
            if mv<.4*gone[d]:out.append((gone[d],here[d],d,cur,mv))
        for d,c in gone.items():here[d]-=c
        for a in add:
            for d in dirs(a):here[d]+=1
    rem=[]
    for line in p.split('\n'):
        if line.startswith('@'):flush();cur=line[1:];gone=Counter();add=[];rem=[];continue
        q=line.split('\t')
        if len(q)==2 and code.search(q[1]) and not skip.search(q[1]):
            if q[0]=='A':add.append(q[1])
            else:
                rem.append(q[1])
                for d in dirs(q[1]):gone[d]+=1
    flush()
    print('##',os.path.basename(repo),len(out))
    for n,h,d,c,mv in sorted(out,key=lambda o:-o[0])[:26]:print('  %d/%d %s | %s'%(n,h,d,c[:150]))
