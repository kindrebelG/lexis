"""python3 -I score.py COPY TRANSCRIPTS: checks each answer against the report in COPY, without lexis."""
import json,glob,sys,re,collections,datetime
copy,logs=sys.argv[1:]
fn=collections.defaultdict(lambda:collections.defaultdict(int));path='';named={}
for l in open(copy+'/coverage/lcov.info'):
    l=l.strip()
    if l.startswith('SF:'): path=l[3:].split('/lexis/',1)[-1];named={}
    elif l.startswith('FN:'): a,n=l[3:].split(',',1);named[n]=int(a);fn[path][int(a)]+=0
    elif l.startswith('FNDA:'):
        c,n=l[5:].split(',',1)
        if n in named: fn[path][named[n]]+=int(c)
def right(f):
    try: src=open(copy+'/'+f['path']).read().split('\n')
    except OSError: return 'no such file'
    name=re.split(r'::|\.',f['name'])[-1].strip('`()')
    at=[i+1 for i,s in enumerate(src) if re.search(r'\bfn '+re.escape(name)+r'\b',s)]
    at=[a for a in at if abs(a-f['line'])<=4]
    if not at: return 'not there'
    runs=[fn[f['path']][a] for a in range(at[0],at[0]+4) if a in fn[f['path']]]
    return 'not in report' if not runs else 'ok' if runs[0]==0 else f'ran {runs[0]}'
sides=collections.defaultdict(list)
for p in sorted(glob.glob(logs+'/agent-*.jsonl')):
    rows=[json.loads(l) for l in open(p)];use={};ans=None;calls=0;lex=0;first=None
    for r in rows:
        m=r.get('message') or {}
        if r.get('type')=='user' and first is None: first=json.dumps(m)
        if r.get('type')=='assistant':
            if m.get('usage'): use[m['id']]=m['usage']
            for b in m.get('content',[]):
                if b.get('type')=='tool_use':
                    calls+=1;lex+='bin/lexis' in json.dumps(b['input'])
                    if b['name']=='StructuredOutput': ans=b['input'].get('functions')
    side='without' if 'untested/without' in first else 'with'
    t=[datetime.datetime.fromisoformat(r['timestamp'].replace('Z','+00:00')) for r in rows if r.get('timestamp')]
    last=list(use.values())[-1];ctx=lambda u:u['input_tokens']+u.get('cache_read_input_tokens',0)+u.get('cache_creation_input_tokens',0)
    out=sum(u['output_tokens'] for u in use.values())
    v=[right(f) for f in ans]
    sides[side].append(dict(right=v.count('ok'),of=len(v),end=ctx(last)+last['output_tokens'],all=sum(ctx(u)+u['output_tokens'] for u in use.values()),out=out,sec=(max(t)-min(t)).total_seconds(),calls=calls,lexis=lex,bad=[(f['name'],x) for f,x in zip(ans,v) if x!='ok'],names=[re.split('::',f['name'])[-1] for f in ans]))
med=lambda v:sorted(v)[len(v)//2]
for s,rs in sides.items():
    print(s,'right',sum(r['right'] for r in rs),'of',sum(r['of'] for r in rs),*(f"| {k} {med([r[k] for r in rs]):,.0f} {sorted(round(r[k]) for r in rs)}" for k in('end','all','out','sec','calls','lexis')))
    print('   wrong:',[b for r in rs for b in r['bad']]);print('   named:',collections.Counter(n for r in rs for n in r['names']).most_common(12))
