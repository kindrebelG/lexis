import json,random,re
o=json.load(open('full.output'));o=o if isinstance(o,list) else o['result'];o=json.loads(o) if isinstance(o,str) else o
L=[(t['repo'],t['lexis'],p) for t in o if t['task']=='review' for p in t['r']['problems']];random.Random('blind').shuffle(L);L.sort(key=lambda x:x[0])
c=lambda s:re.sub(r'(?i)\blexis( audit)?\b','[tool]',re.sub(r'/private/tmp/\S*?/ws/[\w-]+/?','',s))
json.dump([dict(id=i,repo=r,arm=a) for i,(r,a,p) in enumerate(L)],open('arms.json','w'))
json.dump([dict(id=i,repo=r,problem=c(p['problem']),paths=[c(x) for x in p['paths']],evidence=c(p['evidence']),advice=c(p['advice'])) for i,(r,a,p) in enumerate(L)],open('blind.json','w'),indent=1)
print(len(L),'claims, mention the tool:',sum('[tool]' in json.dumps(x) for x in json.load(open('blind.json'))))
