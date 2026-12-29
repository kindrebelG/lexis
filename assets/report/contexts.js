// Bounded contexts: what the directories fall into, going by links and words.
function renderContexts(){
  const cards=R.contexts.map((c,i)=>clickable('card ctx',()=>showContext(i),
    box('lab',dot(hue(i)),...c.label.slice(0,5).map((word,k)=>k?text('',word):tinted(hue(i),word))),
    box('ft',text('',c.files.length+' files'),text('','cohesion '+c.cohesion.toFixed(2)),text('',(c.home||'.')+(c.spread>1?` +${c.spread-1}`:'')))));
  $('#v-contexts').append(namedTable(),areaTable(),
    box('caption','The division of the directories that keeps most links and shared words together. A hint, not a map: on code laid out by layers it agrees poorly with what people draw. Compare it with the one you have in mind.'),
    cards.length?box('ctxgrid',...cards):empty('too little shared vocabulary'),
    el('div',{id:'ctxdetail'}));
}
/* The contexts somebody named, and where their files lie. */
function namedTable(){
  const own=A?.named;if(!own)return'';
  const places=c=>c.across.slice(0,3).map(([p,n])=>`${p||'.'}/ ${n}`).join(' · ')+(c.across.length>3?` · ${c.across.length-3} more`:'');
  const takes=c=>c.uses.length?'  ← '+c.uses.slice(0,3).map(u=>`${u.context} ${u.links}`).join(', '):'';
  const rows=own.contexts.flatMap(c=>[text('p',c.name),text('num dim',c.files.length),text('dim',places(c)+takes(c))]);
  return card('your contexts',box('caption','Where the files of the contexts you named lie, and after the arrow what each takes from most. About one file in four is put wrong: look before you move any.'+(own.unplaced?` ${own.unplaced} files belong to none.`:'')),box('areas',...rows));
}
/* What files are named for: the business, where directories are layers. */
function areaTable(){
  const spread=(A?.areas||[]).filter(a=>a.across.length>1);if(!spread.length)return'';
  const row=a=>[clickable('p',()=>findWord(a.name),a.name),text('num dim',a.files.length),text('dim',a.across.slice(0,3).map(([p,n])=>`${p||'.'}/ ${n}`).join(' · ')+(a.across.length>3?` · ${a.across.length-3} more`:''))];
  const table=box('areas',...spread.slice(0,8).flatMap(row));
  const more=spread.length>8?el('button',{class:'chip',onclick:e=>{e.target.remove();table.append(...spread.slice(8).flatMap(row))}},`${spread.length-8} more`):'';
  return card('areas across directories',box('caption','What files are named for, wherever they lie. Where the directories are layers, such as controllers and models, this shows the business and the cards below do not.'),table,more);
}
function showContext(i){
  const c=R.contexts[i],members=c.files.map(f=>R.files[f]);
  const homes=tally(members.map(f=>f.module)).slice(0,14);
  const places=homes.flatMap(([m,n])=>[clickable('p',()=>go('modules',m),(R.modules[m].path||'.')+'/'),meter(n/homes[0][1],hue(i)),text('num dim',n)]);
  const detail=replace($('#ctxdetail'),box('card',
    box('lab',dot(hue(i)),c.label.join(' · ')),
    box('halves sub',box('',heading('where it lives'),box('files',...places)),box('',heading('files'),fileList(members.slice(0,200))))));
  detail.scrollIntoView({behavior:'smooth',block:'start'});
}
