// Tabs, addresses and the floating tip.
const termFiles=new Map();
R.files.forEach((f,i)=>{for(const[word]of[...f.top,...f.tech]){if(!termFiles.has(word))termFiles.set(word,[]);termFiles.get(word).push(i)}});
const modByPath=new Map(R.modules.map((m,i)=>[m.path,i]));

const VIEWS={
  overview:['Summary',()=>renderOverview()],
  boundaries:['Boundaries',()=>renderBoundaries()],
  modules:['Modules',()=>renderModules()],
  contexts:['Contexts',()=>renderContexts()],
  map:['Semantic map',()=>renderMap()],
};
let current=null;const rendered=new Set();
function go(id,module){
  current=id;
  document.querySelectorAll('nav button').forEach(b=>b.classList.toggle('on',b.dataset.v===id));
  document.querySelectorAll('section.view').forEach(s=>s.classList.toggle('on',s.id==='v-'+id));
  if(!rendered.has(id)){rendered.add(id);VIEWS[id][1]()}
  if(id==='map')drawMap();
  if(id==='modules'&&module!=null)selectModule(module);
  else history.replaceState(null,'','#'+id);
}
function showTip(e,content){
  const tip=replace($('#tip'),content);tip.classList.add('on');
  tip.style.left=Math.min(innerWidth-380,e.clientX+14)+'px';tip.style.top=e.clientY+14+'px';
}
function hideTip(){$('#tip').classList.remove('on')}

function start(){
  const seconds=R.stats.timings.reduce((a,t)=>a+t[1],0)/1000;
  $('#title').textContent=R.name;
  $('#meta').textContent=`${human(R.stats.files)} files · ${human(R.stats.lines)} lines · ${seconds.toFixed(2)}s`;
  $('#foot').textContent=`lexis ${R.version} · ${R.root} · ${R.stats.backend}`;
  const tabs=Object.entries(VIEWS).map(([id,[label]])=>el('button',{'data-v':id,onclick:()=>go(id)},label));
  $('#nav').append(tabs[0],text('sep','details'),...tabs.slice(1));
  const[view,module]=location.hash.slice(1).split('/');
  go(VIEWS[view]?view:'overview',module==null?null:modByPath.get(decodeURIComponent(module)));
}
