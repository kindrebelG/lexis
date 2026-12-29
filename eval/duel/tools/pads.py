"""One command of one word for each agent: python3 -I pads.py SECONDS TASKS.json"""
import json,sys,os
S='/tmp/work/'
for t in json.load(open(sys.argv[2])):
    i=f"{t['round']}-{t['repo']}-{'a' if t['lexis'] else 'b'}{t['rep']}";p=S+'pads/'+i;assert not os.path.exists(S+'box8/log/'+i+'.jsonl'),i
    open(p,'w').write(f'#!/bin/sh\nBOX={sys.argv[1]} exec python3 -I {S}bin/box8.py {i} "$@"\n');os.chmod(p,0o755);os.makedirs(S+'notes8/'+i,exist_ok=True)
