"""DUEL=fifth python3 -I tools/alone.py LEXIS COPIES: what lexis claims by itself."""
import sys,subprocess,collections,os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from grade import *
E={'reversed':{'against-the-grain','entangled','hub'},'tangle':{'entangled','hub','against-the-grain'},'leak':{'leak','many-concerns'},'copied-type':{'written-twice'},'copied-directory':{'copied-directory','written-twice'}}
S=collections.defaultdict(collections.Counter)
for n,ks in K.items():
    j=json.loads(subprocess.run([sys.argv[1],'audit',os.path.join(sys.argv[2],n),'--json'],capture_output=True,text=True).stdout)
    for k in ks:
        if k.get('none'):continue
        c=[dict(paths=[e['path'] or '' for e in x['exhibits']]+x['subject'].split(', '),t=x['says']) for x in j['claims'] if x['kind'] in E[k['kind']]]
        S[k['kind']][hit(k,c)]+=1
for k,v in S.items():print(k,v[True],'of',sum(v.values()))
print(sum(v[True] for v in S.values()))
