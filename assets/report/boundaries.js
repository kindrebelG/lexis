// Boundaries: who stands on whom, and where that does not hold.
const CLAIMS={
  'grab-bag':['var(--cyan)','long files whose parts have nothing to do with each other'],
  'entangled':['var(--red)','directories that use each other both ways'],
  'against-the-grain':['var(--amber)','one direction of use, but for a few places'],
  hub:['var(--red)','a directory that goes both ways with most of those beside it'],
  'copied-directory':['var(--green)','directories that hold nearly the same files'],
  'written-twice':['var(--green)','one concept, declared more than once'],
  'many-concerns':['var(--violet)','business files that also handle several unrelated machine matters'],
  leak:['var(--violet)','the one file of a business directory that deals with a machine matter itself'],
  'two-in-one':['var(--cyan)','files that serve separate places with separate things'],
};
const place=path=>path?path+'/':'./';
function layerTable(l){
  const line=(p,level)=>clickable('part',()=>openPath(p.path+'/'),
    text('faint',level),text('',p.path.split('/').pop()),text('dim',p.about.join(' · ')),
    text('num dim',p.files),meter(p.inside,'var(--dim)'),text('num',strong(altitudeColor(p.altitude==null?null:p.altitude/100),p.altitude??'–')));
  return card(`layers of ${place(l.path)}`,
    box('part head',text(''),text(''),text('','about'),text('num','files'),text('','stays inside'),text('num','near the business')),
    ...l.rows.map((row,n)=>box('layer',...row.map((p,i)=>line(p,i?'':n+1)))),
    l.apart.length?box('empty',`no links beside: ${l.apart.map(p=>p.split('/').pop()).join(', ')}`):'');
}
function claimCard(c,color){
  return box('claim',
    el('div',{class:'mono',style:`color:${color}`},c.subject),
    box('',c.says),
    ...c.exhibits.map(e=>box('exhibit',e.path?clickable('p',()=>openPath(e.path),`${e.path}:${e.line}`):'',text('dim',e.text))),
    box('action','→ ',c.action));
}
function renderBoundaries(){
  const view=$('#v-boundaries');
  if(!A){view.append(empty('not audited'));return}
  const layers=box('grid'),shown=A.layers.slice(0,2);
  layers.append(...shown.map(layerTable));
  if(A.layers.length>2)layers.append(el('button',{class:'chip',onclick:e=>{e.target.remove();layers.append(...A.layers.slice(2).map(layerTable))}},`${A.layers.length-2} more directories`));
  view.append(layers);
  let hunches=false;
  for(const hunch of[false,true])for(const[kind,[color,meaning]]of Object.entries(CLAIMS)){
    const found=A.claims.filter(c=>c.kind===kind&&c.hunch===hunch);if(!found.length)continue;
    if(hunch&&!hunches){hunches=true;view.append(box('caption','Hunches: these go by what words mean or rest on a single name. On unseen code one in nine was wrong in the last test, and up to one in three before. Look before you act.'))}
    const rest=found.slice(5),group=card('',...found.slice(0,5).map(c=>claimCard(c,color)));
    replace(group.firstChild,tinted(color,kind.replaceAll('-',' ')),text('meaning',meaning),text('meaning faint',found.length));
    if(rest.length)group.append(el('button',{class:'chip',onclick:e=>{e.target.remove();group.append(...rest.map(c=>claimCard(c,color)))}},`${rest.length} more`));
    group.classList.add('kind');view.append(group);
  }
  if(!A.claims.length)view.append(box('card sub',empty('Nothing to claim. Only what is listed under `lexis audit --help` was looked for.')));
}
