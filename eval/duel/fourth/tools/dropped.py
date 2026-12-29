import json,sys,subprocess,re,os
S='/tmp/work/'
for d in sys.argv[1:]:
    sys.path.insert(0,S+d+'/code')
    for m in('grade',):sys.modules.pop(m,None)
    import grade;grade.K=json.load(open(S+d+'/key.json'))
    for t in json.load(open(S+d+'/full.output'))['result']:
        if not t['lexis']:continue
        b=subprocess.run([S+'bin/lexis3','audit',S+'ws/'+t['repo'],'--brief'],capture_output=True,text=True).stdout
        F=(t['r'] or {'findings':[]})['findings'];L=b.split('\n')
        for k in grade.K[t['repo']]:
            if k.get('none') or not grade.hit(k,[{'t':b}]) or grade.hit(k,[f for f in F if f['kind']==k['kind']]):continue
            i=next((i for i,l in enumerate(L) if any(f in l for f in k['files']) or k['where'][0]+'/' in l and k['where'][-1] in l),0)
            sec=next((x for x in reversed(L[:i+1]) if re.match('CLAIMS|HUNCHES|LEADS',x)),'?')[:28]
            head=next((x for x in reversed(L[:i+1]) if re.match(r'  \S',x)),'')
            nk=sum(bool(re.match(r'  C\d+ \[(against|entangled|hub)|  \S.* -> ',x)) for x in L) if k['kind'] in('reversed','tangle') else 0
            print('##',t['repo'],k['kind'],'| line',i,'of',len(L),'|',sec,'| direction items on screen',nk);print('   shown:',head.strip()[:170]);print('   said :',[ (f['paths'][:2],f['explanation'][:170]) for f in F if f['kind']==k['kind']] or 'nothing of this kind')
