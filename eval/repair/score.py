"""Unblind and count. score.py"""
import json,os,random,collections
H=os.path.dirname(os.path.abspath(__file__));V=json.load(open(H+'/verdicts.json'));O=json.load(open(H+'/order.json'));P={x['repo'][:-2]:x['faults'] for x in json.load(open(H+'/../benchmark/planted.json'))};M=json.load(open(H+'/gone.json'))
g={};k={'a':collections.Counter(),'b':collections.Counter()};br={'a':[],'b':[]};ot={'a':[0,0],'b':[0,0]};dis=[]
for x in V:
    r=x['r']
    for lab,s in zip('XY',O[r]):
        v=x['v'][lab];y={i['n']:i for i in v['repaired']};assert len(y)==10,(r,lab,len(y));g[r,s]=sum(i['gone'] for i in y.values())
        for n,i in y.items():
            kind=P[r][n]['kind'];k[s][kind]+=i['gone']
            if i['gone']!=M[f'{r}-{s}-{n}'][1]: dis.append((r,s,n,kind,'judge '+str(i['gone']),i['reason'][:230]))
        br[s]+=[(r,b['file'],b['line'],b['what']) for b in v['breakages']];ot[s][0]+=sum(o['worth'] for o in v['others']);ot[s][1]+=len(v['others'])
R=sorted(P);d={r:g[r,'a']-g[r,'b'] for r in R};q=random.Random(1);b=sorted(sum(d[q.choice(R)] for _ in R) for _ in range(20000))
for s,w in(('a','with'),('b','without')):print(w,'repaired',sum(k[s].values()),dict(k[s]),'| breakages told',len(br[s]),'| others worth/all',ot[s])
print('lead',sum(d.values()),'95%',b[500],b[19500],d)
if __name__=='__main__':
    print('\nDISAGREE with the script');[print(' ',x) for x in dis]
    print('\nBREAKAGES');[print(' ',s,*x) for s in'ab' for x in br[s]]
