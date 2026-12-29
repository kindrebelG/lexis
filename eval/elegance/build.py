"""build.py DESIGN_JS DATA_JSON OUT_HTML [labels|bare] [dark|light]: one page with the data, model.js and the design."""
import sys
js,data,out=sys.argv[1:4]; labels=(sys.argv[4:5] or ['labels'])[0]!='bare'; mode=(sys.argv[5:6] or ['dark'])[0]
model=open('/tmp/code/lexis/crates/explorer/assets/model.js').read()
bg,fg=('#101214','#d8dadd') if mode=='dark' else ('#fbfaf7','#25282c')
open(out,'w').write(f'''<!DOCTYPE html><meta charset=utf-8><title>view</title><style>html,body{{margin:0;height:100%;overflow:hidden;background:{bg};color:{fg};font:12px -apple-system,sans-serif}}#root{{position:fixed;inset:0}}</style>
<div id=root></div><script type="application/json" id=data>{open(data).read().replace('<','\\u003c')}</script>
<script>{model}
const LABELS={str(labels).lower()}, DARK={str(mode=='dark').lower()};
{open(js).read()}
const t0=performance.now(); draw(document.getElementById('root'), innerWidth, innerHeight); console.log('drawn in '+Math.round(performance.now()-t0)+' ms');
</script>''')
