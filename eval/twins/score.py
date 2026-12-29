"""python3 -I score.py SET SNAPSHOTS LEXIS_TWINS CASES [-v]: is each migration named, and what else is?"""
import subprocess,sys
want,at,tool,cases=sys.argv[1:5]
near=lambda a,b:a==b or a.startswith(b+'/') or b.startswith(a+'/')
hit=other=0;rows=[l.rstrip('\n').split('\t') for l in open(cases)][1:]
for s,repo,commit,one,two,why in rows:
    if s!=want:continue
    out=subprocess.run([tool,f'{at}/{repo}-{commit}'],capture_output=True,text=True).stdout.split('\n')
    pairs=[l.split('\t') for l in out if l.count('\t')>=7]
    def is_(p):
        a,b=p[3],p[5]
        return any(near(x,one) and near(y,two) and not near(x,two) and not near(y,one) for x,y in((a,b),(b,a)))
    mine=[i for i,p in enumerate(pairs) if is_(p)]
    hit+=bool(mine);other+=len(pairs)-len(mine)
    print('FOUND at %d'%(mine[0]+1) if mine else 'missed',repo,commit,one,'~',two,'|',len(pairs),'pairs')
    if '-v' in sys.argv:
        for i,p in enumerate(pairs):print('   ','*' if i in mine else ' ','\t'.join(p)[:230])
print(want,'found',hit,'other pairs',other)
