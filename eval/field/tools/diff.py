"""Claims two versions make differently. diff.py OLD NEW ROOT..."""
import sys,json,subprocess
def run(e,r):return {(c['kind'],c['subject']):c for c in json.loads(subprocess.run([e,'audit',r,'--json'],capture_output=True,text=True).stdout)['claims']}
for r in sys.argv[3:]:
    a,b=run(sys.argv[1],r),run(sys.argv[2],r)
    for k in sorted(a.keys()-b.keys()):print(r.split('/')[-1][:18],'-',*k)
    for k in sorted(b.keys()-a.keys()):print(r.split('/')[-1][:18],'+',*k,'|',b[k]['says'][:110],'|',[((e['path'] or '')[-50:],e['text'][:90]) for e in b[k]['exhibits'][:3]])
