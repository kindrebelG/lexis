for r in $2; do $1 audit $r --json | python3 -c "
import json,sys
for c in json.load(sys.stdin)['claims']:
  if c['kind'] in('grab-bag','leak'):print('$(basename $r)',c['kind'],c['subject'][-80:],'|',c['says'][:130],'|',[e['text'][:80] for e in c['exhibits'][:4]])"; done
