"""A clock and a pad. box ID start | say KIND PATH [PATH ...] | left | take 1-9,12 (numbers of lexis). At most 60. Every finding is stamped; when the time is over the pad is shut."""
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
    held=sum(x.get('what')=='say' for x in rows)
    if what=='take':
        f2=D+'../../notes8/'+os.path.basename(who)+'/numbers.tsv'
        if not os.path.exists(f2):print('no numbers yet: run lexis first');return
        items={int(l.split('\t')[0]):l.rstrip('\n').split('\t')[1:] for l in open(f2)};want=[]
        for part in ','.join(rest).replace(' ',',').split(','):
            if part:
                a,_,b=part.partition('-');want+=range(int(a),int(b or a)+1)
        done={x['number'] for x in rows if 'number' in x};n=0;other=0
        for k in dict.fromkeys(want):
            if k not in items or items[k][0] not in KINDS:other+=1;continue
            if k in done or held+n>=60:continue
            put(what='say',kind=items[k][0],paths=items[k][1:],number=k);n+=1
        print(f'{n} noted, {held+n} of 60 used, {left:.0f} seconds left'+(f'; {other} are of no kind asked for' if other else ''));return
    if what=='say' and held>=60:print('the pad is full: 60 of 60');return
    if what=='say':
        if len(rest)<2 or rest[0] not in KINDS:print('use: say KIND PATH [PATH ...], KIND one of',', '.join(KINDS));return
        put(what='say',kind=rest[0],paths=rest[1:]);print(f'noted, {held+1} of 60 used, {left:.0f} seconds left');return
    print(f'{left:.0f} seconds left')
main()
