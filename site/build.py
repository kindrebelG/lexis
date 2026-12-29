"""Builds the demo site: python3 -I site/build.py LEXIS SOURCES OUT
LEXIS is a lexis built with --features circuits. SOURCES holds one checkout per id in
repos.json; a project with "local" is read from beside this repository. Needs node.
The pages hold names, paths and links of the projects, and none of their code."""
import sys,os,json,re,html,subprocess
from concurrent.futures import ThreadPoolExecutor
lexis,sources,out=map(os.path.abspath,sys.argv[1:4]); here=os.path.dirname(os.path.abspath(__file__)); root=os.path.dirname(here)
groups=json.load(open(here+'/repos.json')); css=open(here+'/site.css').read(); esc=html.escape
explorer=root+'/crates/explorer/'
# The drawings, in the order the page itself offers them.
order=re.findall(r'"\.\./drawings/(\w+)\.js"',open(explorer+'src/lib.rs').read())
sketcher=open(explorer+'assets/sketch.js').read()
DATA=re.compile(r'(<script type="application/json" id="data">)(.*?)(</script>)',re.S)
def page(title,body,cls=''): return f'<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{esc(title)}</title><style>{css}</style></head><body class="{cls}">{body}</body></html>'
def link(r): return f'{r["repo"]}/tree/{r["commit"]}/{r["dir"]}' if r['repo'] else ''
def source(r): return root if r['id']=='lexis' else os.path.join(os.path.dirname(root),r['local']) if r.get('local') else f'{sources}/{r["id"]}/{r["dir"]}'
def build(r):
    to=f'{out}/{r["id"]}'; os.makedirs(to,exist_ok=True)
    subprocess.run([lexis,'model',source(r),'--html',to+'/map.html','--history','0'],check=True,capture_output=True)
    text=open(to+'/map.html').read(); m=DATA.search(text); d=json.loads(m[2])
    d['name']=r['name']; d['nodes'][0]['name']=r['name']; d.pop('report',None)
    data=json.dumps(d,separators=(',',':'),ensure_ascii=False).replace('<','\\u003c')
    assert '/Users/' not in data,(r['id'],'a local path in the data')
    text=text[:m.start(2)]+data+text[m.end(2):]
    text=re.sub(r'<title>.*?</title>',lambda _:f'<title>{esc(r["name"])}</title>',text,count=1)
    open(to+'/map.html','w').write(text)
    ask=sketcher+';process.stdout.write(JSON.stringify(sketchOf(JSON.parse(require("fs").readFileSync(0,"utf8")))))'
    sketch=subprocess.run(['node','-e',ask],input=data,text=True,check=True,capture_output=True).stdout
    praise=''.join(f'<p>{esc(p["who"])}: {esc(p["says"])} <a href="{esc(p["url"])}">Source</a></p>' for p in r['praise'])
    about=f'<details><summary>Why it is here</summary><div>{praise}<p class="dim">Retold in our words. {esc(r["license"])}, read at {r["commit"][:10]}.</p></div></details>' if praise else ''
    src=f'<a href="{esc(link(r))}">Source on GitHub</a>' if r['repo'] else '<span class="dim">Source is private</span>'
    body=f'''<header class="top"><a href="../index.html">All projects</a><h1>{esc(r["name"])}</h1><span class="dim exp">Experimental</span>{src}{about}</header><iframe title="{esc(r["name"])}, map"></iframe>
<script>document.querySelector('iframe').src='map.html'+location.hash;addEventListener('keydown',e=>{{if(e.key==='Escape')for(const d of document.querySelectorAll('details[open]')){{d.open=false;d.querySelector('summary').focus()}}}})</script>'''
    open(to+'/index.html','w').write(page(r['name'],body,'one'))
    files=[n for n in d['nodes'] if n['kind']=='file']
    return r['id'],dict(files=len(files),lines=sum(n['lines'] for n in files),sketch=json.loads(sketch))
os.makedirs(out,exist_ok=True)
with ThreadPoolExecutor(4) as pool: built=dict(pool.map(build,[r for g in groups for r in g['repos']]))
def more(says,rest,cls): return f'<details class="tell {cls}"><summary>{esc(says)}</summary><div><p>{esc(rest)}</p></div></details>'
def card(r):
    c=built[r['id']]; src=f' · <a href="{esc(link(r))}">source</a>' if r['repo'] else ''
    what=more(r['what'],r['more'],'what') if r.get('more') else f'<p>{esc(r["what"])}</p>'
    return f'<article class="repo"><a data-id="{r["id"]}" href="{r["id"]}/index.html" aria-label="Open {esc(r["name"])}"><div class="pic"></div></a><h3>{esc(r["name"])}</h3>{what}<small>{r["language"]} · {c["files"]} files · {c["lines"]:,} lines{" · "+esc(r["license"]) if r["repo"] else ""}{src}</small></article>'
def said(g): return '' if not g['says'] else more(g['says'],g['more'],'says') if g.get('more') else f'<p>{esc(g["says"])}</p>'
sections=''.join(f'<section><h2>{g["title"]}</h2>{said(g)}<div class="grid">{"".join(map(card,g["repos"]))}</div></section>' for g in groups)
intro=('<h1>lexis</h1><div class="intro"><p>Shows how a codebase is put together. Experimental.</p>'
    '<p class="dim">Well-regarded projects, our own, and lexis itself, all drawn from source by one program. Pictures, not grades.</p></div>'
    '<div class="switch" role="group" aria-label="View"></div><p class="dim key"></p>')
script='''<script src="drawings.js"></script><script>
const pics=[...document.querySelectorAll('[data-id]')],bar=document.querySelector('.switch'),dark=matchMedia('(prefers-color-scheme:dark)');
let view=drawings.find(d=>d.id===location.hash.slice(1))||drawings[0],seen=new Set();
const paint=a=>{const box=a.firstElementChild;sheet(view,sketches[a.dataset.id],box,box.clientWidth/1400,{dark:dark.matches}).inert=true};
const watch=new IntersectionObserver(es=>{for(const e of es)if(e.isIntersecting&&!seen.has(e.target)){seen.add(e.target);paint(e.target)}},{rootMargin:'300px'});
const set=d=>{view=d;seen=new Set();for(const b of bar.children)b.setAttribute('aria-pressed',b.value===d.id);document.querySelector('.key').textContent=d.says;history.replaceState(0,'','#'+d.id);for(const a of pics){a.href=a.dataset.id+'/index.html#view='+d.id;watch.unobserve(a);watch.observe(a)}};
for(const d of drawings){const b=document.createElement('button');b.value=d.id;b.textContent=d.name;b.onclick=()=>set(d);bar.append(b)}
dark.onchange=()=>set(view);let later;addEventListener('resize',()=>{clearTimeout(later);later=setTimeout(()=>set(view),200)});set(view);
</script>'''
open(out+'/drawings.js','w').write("const SVG='http://www.w3.org/2000/svg';\n"+sketcher+'\n'.join(open(f'{explorer}drawings/{n}.js').read() for n in order)+'\nconst sketches='+json.dumps({i:c['sketch'] for i,c in built.items()},separators=(',',':'),ensure_ascii=False)+';')
open(out+'/index.html','w').write(page('lexis',f'<main class="page">{intro}{sections}</main>{script}'))
print(len(built),'projects,',len(order),'views')
