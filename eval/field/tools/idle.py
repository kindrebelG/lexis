import json,glob,os,collections,random,sys,re
B='/tmp/code/lexis/eval/field/labels/'
R=[]
for d in sorted(os.listdir(B)):
    for f in sorted(glob.glob(B+d+'/*.claims.json')):
        g=f.replace('.claims','.labels')
        if not os.path.exists(g):continue
        L={x['id']:x for x in json.load(open(g))}
        for c in json.load(open(f)):
            if c['id'] in L:R.append((d,os.path.basename(f)[:-12],c,L[c['id']]['label'],' '.join(str(v) for k,v in L[c['id']].items() if k not in('id','label'))))
if __name__=='__main__':
    for kind in sys.argv[1:]:
        S=[r for r in R if r[2]['kind']==kind];random.Random(3).shuffle(S)
        for lab,n in(('true-useful',16),('true-idle',24)):
            for d,r,c,l,w in [s for s in S if s[3]==lab][:n]:
                print(lab[5:],r,'|',c['subject'][:90],'|',c['says'][:150],'|',w[:210])
    print(json.dumps([r for r in R if r[2]['kind']==sys.argv[1]][0][2],indent=0)[:1500])
