"""Did an answer name a planted fault? DUEL chooses the round: '', third, fourth, fifth, sixth, seventh."""
import json,re,os
HERE=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DUEL=os.environ.get('DUEL','')
def _load(name,duel=DUEL):return json.load(open(os.path.join(HERE,duel,name)))
# The sixth and seventh were run on the copies of the fifth.
K=_load('key.json','fifth' if DUEL in('sixth','seventh') else DUEL)
def planted(repo):return [k for k in K[repo] if not k.get('none')]
def answers():
    o=_load('answers.json')['result'];o=json.loads(o) if isinstance(o,str) else o
    return [t for t in o if t['task']=='faults']
def norm(p):return re.sub(r'^.*/ws/[^/]+/','',p.strip()).strip('/').split(':')[0]
def hit(k,cands):
    """Did one of the candidates of this kind name the place? Strict on the place, lenient on the words."""
    for c in cands:
        P=[norm(p) for p in c.get('paths',[])];text=json.dumps(c)
        if k['kind'] in('reversed','leak'):
            if k['files'][0] in P or k['files'][0] in text:return True
        elif k['kind']=='tangle':
            if sum(f in P or f in text for f in k['files'])>=1:return True
            a,b=k['where'];under=lambda d:any(p==d or p.startswith(d+'/') for p in P)
            if a in P and b in P:return True
        elif k['kind']=='copied-type':
            if k['files'][0] in P or k['files'][0] in text:return True
        else:
            if any(p==k['where'][0] or p.startswith(k['where'][0]+'/') for p in P) or k['where'][0] in text:return True
    return False
