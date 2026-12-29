"""A clock and a pad. box ID start | say KIND PATH [PATH ...] | left. Every finding is stamped; when the time is over the pad is shut."""
import sys,os,json,time
D=os.path.dirname(os.path.abspath(__file__))+'/../box8/log/'
BOX=int(os.environ.get('BOX','120'));KINDS=['reversed','tangle','leak','copied-type','copied-directory']
def main():
    who,what,*rest=sys.argv[1:];f=D+os.path.basename(who)+'.jsonl';now=time.time()
    rows=[json.loads(l) for l in open(f)] if os.path.exists(f) else []
    def put(**k):
        with open(f,'a') as o:o.write(json.dumps(dict(at=round(now,2),**k))+'\n')
    if not rows:
        put(what='start');rows=[dict(at=now)]
        if what=='start':print(f'The clock runs: {BOX} seconds.');return
    left=BOX-(now-rows[0]['at'])
    if left<=0:put(what='late',rest=rest);print('TIME IS UP. The pad is shut; what is on it counts. Stop now and answer.');return
    if what=='say':
        if len(rest)<2 or rest[0] not in KINDS:print('use: say KIND PATH [PATH ...], KIND one of',', '.join(KINDS));return
        put(what='say',kind=rest[0],paths=rest[1:]);print(f'noted, {left:.0f} seconds left');return
    print(f'{left:.0f} seconds left')
main()
