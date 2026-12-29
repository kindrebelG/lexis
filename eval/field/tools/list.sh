for r in $2; do echo "== $r"; $1 audit $r --json | python3 -c "
import json,sys
for c in json.load(sys.stdin)['claims']:print(' ',c['kind'],c['subject'][-110:],'|',c['says'][:120],'|',[e['text'][:70] for e in c['exhibits'][:4]])"; done
