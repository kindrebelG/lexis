import json,glob,sys,re,collections,os
def runs(d):
    for f in sorted(glob.glob(d+'/agent-*.jsonl')):
        cmds=[];tok=collections.Counter();seen=set();first='';times=[];model=''
        for l in open(f):
            try:j=json.loads(l)
            except:continue
            if j.get('timestamp'):times.append(j['timestamp'])
            m=j.get('message') or {}
            if j.get('type')=='user' and '/ws/' not in first:first+=m['content'] if isinstance(m.get('content'),str) else json.dumps(m.get('content'))
            if j.get('type')=='assistant':
                model=m.get('model',model)
                if m.get('id') not in seen:
                    seen.add(m.get('id'));u=m.get('usage') or {}
                    for k in('input_tokens','output_tokens','cache_read_input_tokens','cache_creation_input_tokens'):tok[k]+=u.get(k) or 0
                for c in m.get('content') or []:
                    if isinstance(c,dict) and c.get('type')=='tool_use':cmds.append((c['name'],json.dumps(c['input'])))
        r=re.search(r'/ws/([\w-]+)',first);yield dict(file=f,repo=r and r[1],arm='scratchpad/bin/lexis' in first,task='faults' if 'Somebody damaged' in first else 'review',cmds=cmds,tok=tok,times=times,model=model)
if __name__=='__main__':
    for x in runs(sys.argv[1]):
        lx=[c for n,c in x['cmds'] if 'lexis' in c.replace('/tmp/work','') and n!='StructuredOutput'];stray=[c[:160] for n,c in x['cmds'] if re.search(r'duel|key\.json|done-|/ws/(?!'+re.escape(x['repo'] or '')+r')\S',c) or re.search(r'ls [^|]*scratchpad/(ws)?/?["\s]',c)]
        print(x['repo'],x['task'],'LEXIS' if x['arm'] else 'plain',x['model'],len(x['cmds']),'calls, lexis used',len(lx),'| stray',stray[:3],dict(x['tok']))
        for c in lx[:4]:print('    ',c[:200])
