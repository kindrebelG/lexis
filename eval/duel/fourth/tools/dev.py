import json,sys,collections,subprocess
sys.path.insert(0,'/tmp/work/duel4/code');from grade import *
def score(f,arm=True):
    T=collections.Counter();P={}
    for t in json.load(open(f))['result']:
        if t['lexis']!=arm:continue
        F=(t['r'] or {'findings':[]})['findings'];n=0
        for k in K[t['repo']]:
            if k.get('none'):continue
            h=hit(k,[x for x in F if x['kind']==k['kind']]);T[k['kind']]+=h;n+=h
        T['findings']+=len(F);P[t['repo']]=n
    return dict(T),P
for n,f,a in(('old layout','full.output',True),('new layout','dev5.output',True),('asks for each','dev6.output',True),('without','full.output',False)):
    t,p=score(f,a);print(n,sum(p.values()),t)
a=score('full.output')[1];b=score('dev6.output')[1];print({r:(b[r],a[r]) for r in b})
