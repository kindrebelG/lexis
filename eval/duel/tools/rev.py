import json,os,re,subprocess,sys,collections,time
S='/tmp/work/';E='/tmp/code/lexis/eval/duel/';B=os.path.expanduser('~/.cache/lexis/bench/')
M={'reversed':'direction','tangle':'direction','leak':'machine','copied-type':'type','copied-directory':'copy'};tot=collections.Counter();extra=0
for d,ws,o in(('eighth','ws8','duel8'),('tenth','ws10','duel10'),('twelfth','ws12','duel12')):
    for r,ks in json.load(open(E+d+'/key.json')).items():
        a=B+o+'/orig/'+r[:-2]
        if not os.path.isdir(a):print('no original',r);continue
        t=time.time();p=subprocess.run([S+'bin/'+sys.argv[1],'review',a,S+ws+'/'+r,'--json'],capture_output=True,text=True)
        if p.returncode:print(r,p.stderr[:300]);continue
        J=json.loads(p.stdout);F=J['findings'];used=set();miss=[]
        for k in ks:
            hit=[i for i,f in enumerate(F) if (f['path'].rstrip('/')==k['where'][0] or f['path'].startswith(k['where'][0]+'/') if k['kind']=='copied-directory' else f['path'] in k['files']) and f['matter']==M[k['kind']]]
            used|=set(hit);tot[ws,k['kind'],bool(hit)]+=1
            if not hit:miss.append((k['kind'],k['files'][0]))
        x=[f for i,f in enumerate(F) if i not in used];extra+=len(x)
        print(r,f'{time.time()-t:.1f}s changed',len(J['changed']),'findings',len(F),'other',len(x))
        if '-v' in sys.argv:
            for m in miss:print('     MISS',*m)
            for f in x[:4]:print('     other',f['matter'],f['path'],f['line'],f['says'][:200])
for ws in('ws8','ws10','ws12'):print(ws,{k:f"{tot[ws,k,True]}/{tot[ws,k,True]+tot[ws,k,False]}" for k in M},sum(v for (w,k,h),v in tot.items() if w==ws and h))
print('other findings',extra)
