// Module explorer: how high and how clean, at every depth.
let selected=null;const unfolded=new Set();
function renderModules(){
  let start=0;
  while(R.modules[start].children.length===1&&R.modules[R.modules[start].children[0]].files.length===R.modules[start].files.length){unfolded.add(start);start=R.modules[start].children[0]}
  unfolded.add(start);
  R.modules[start].children.filter(m=>R.modules[m].children.length&&R.modules[m].files.length>20).forEach(m=>unfolded.add(m));
  selectModule(selected??start);
}
function drawTree(){
  const rows=[];
  const walk=(i,depth)=>{
    const m=R.modules[i],kids=[...m.children].sort((a,b)=>R.modules[b].lines-R.modules[a].lines);
    const name=(i===0?R.name:m.path.split('/').pop())+'/',fold=kids.length?(unfolded.has(i)?'▾':'▸'):'';
    const row=clickable('row'+(i===selected?' sel':''),()=>{if(i&&i===selected&&unfolded.has(i))unfolded.delete(i);else unfolded.add(i);selectModule(i,false)},
      text('nm',text('tw',fold),name,text('faint','  '+m.files.length)),...apartCells(m));
    row.style.paddingLeft=12+depth*14+'px';rows.push(row);
    if(unfolded.has(i))kids.forEach(k=>walk(k,depth+1));
  };
  walk(0,0);replace($('#tree'),rows);
}
function selectModule(i,reveal=true){
  selected=i;const m=R.modules[i];
  if(reveal)for(let p=m.parent;p!=null;p=R.modules[p].parent)unfolded.add(p);
  const inside=[...m.children].sort((a,b)=>R.modules[b].lines-R.modules[a].lines).flatMap(k=>{
    const child=R.modules[k];
    return[clickable('p',()=>{unfolded.add(k);selectModule(k)},child.path.split('/').pop()+'/',text('faint','  '+child.top.slice(0,3).map(t=>t[0]).join(' · '))),...apartCells(child)];
  });
  const own=R.files.filter(f=>f.module===i).sort((a,b)=>!!b.mixes-!!a.mixes||(b.altitude??-1)-(a.altitude??-1));
  const contexts=m.contexts.slice(0,8).map(([c,n])=>chip(`${contextName(c)}  ${n}`,true,()=>{go('contexts');showContext(c)},hue(c)));
  replace($('#detail'),
    el('h3',{},(m.path||R.name)+'/'),measures(m),nameBar(m.names),nameLegend(m.names),
    box('halves sub',cloud(m.top,'domain',{max:24,largest:24}),cloud(m.tech,'technical',{max:16,largest:18})),
    contexts.length?box('sub',heading('contexts here'),box('ctxchips',...contexts)):'',
    inside.length?box('sub',heading('submodules'),box('files',...inside)):'',
    own.length?box('sub',heading('files'),fileList(own)):'');
  drawTree();
  if(current==='modules')history.replaceState(null,'','#modules/'+encodeURIComponent(m.path));
}
/* Files with their altitude; click one to see what it speaks. */
function fileList(files){
  return box('',...files.flatMap(f=>{
    const more=box('more',
      f.ctx!=null?box('dim mono',dot(hue(f.ctx)),contextName(f.ctx,3)):'',
      cloud(f.top,'domain',{max:12,largest:18}),cloud(f.tech,'technical',{max:8,smallest:11,largest:15}),
      f.mixes?box('sub',bothSides(f)):'');
    const row=box('files',clickable('p',()=>more.classList.toggle('on'),f.path.split('/').pop(),f.ctx!=null?dot(hue(f.ctx),'small'):'',f.mixes?text('faint','  mixes levels'):''),...altitudeCells(f));
    row.dataset.path=f.path;
    return[row,more];
  }));
}
/* Jump to a module ("a/b/") or a file ("a/b.rs"), wherever it was mentioned. */
function openPath(path){
  if(path.endsWith('/'))return go('modules',modByPath.get(path.slice(0,-1)));
  const f=R.files.find(f=>f.path===path);if(!f)return;
  go('modules',f.module);
  const row=[...document.querySelectorAll('#detail .files')].find(r=>r.dataset.path===path);
  if(row){row.nextSibling.classList.add('on');row.scrollIntoView({block:'center'})}
}
