// How lexis concepts look everywhere in the report.
const AMBER=[255,181,84],CYAN=[94,200,255],RED=[255,107,107],GREEN=[126,231,135];
const LAYER_COLOR={domain:'var(--amber)',generic:'var(--grey)',technical:'var(--cyan)'};
const HUES=['#ffb554','#7ee787','#ff80ab','#c896ff','#ffdc6e','#ff966e','#aad278','#f0a0e6','#e6c8a0','#d0f080'];
const hue=context=>context==null?'var(--faint)':HUES[context%HUES.length];
const category=i=>R.categories[i]||{name:'?',layer:'generic'};
const contextName=(context,n=2)=>R.contexts[context]?.label.slice(0,n).join(' · ')||'?';

const altitudeColor=a=>a==null?'var(--faint)':mix(CYAN,AMBER,a);
/* red when half the files do both, green when none does */
const apartColor=s=>s==null?'var(--faint)':s<.75?mix(RED,AMBER,(s-.5)*4):mix(AMBER,GREEN,(s-.75)*4);
const apartCells=module=>[meter(module.apart,apartColor(module.apart)),text('num',strong(apartColor(module.apart),percent(module.apart)))];
const altitudeCells=file=>[meter(file.altitude,altitudeColor(file.altitude)),text('num',strong(altitudeColor(file.altitude),percent(file.altitude)))];
const measures=module=>box('kv',text('','near the business ',strong(altitudeColor(module.altitude),percent(module.altitude))),text('','one level per file ',strong(apartColor(module.apart),percent(module.apart))),text('','mix levels ',strong('var(--text)',`${module.mixed} of ${module.files.length}`)));
/* The names that make a file look mixed. */
const bothSides=file=>meeting(...file.mixes.map(names=>[...names].sort((a,b)=>a.length-b.length).filter(n=>n.length>3).slice(0,4)));

// `names` is [business, both, machine, plain], one vote for each declared name
const NAME_KINDS=[['business',LAYER_COLOR.domain],['both','var(--violet)'],['machine',LAYER_COLOR.technical],['plain','var(--line)']];
const nameBar=names=>stacked(NAME_KINDS.map(([,color],i)=>[names[i],color]));
const nameLegend=names=>{const all=names.reduce((a,n)=>a+n,0)||1;return box('legend',...NAME_KINDS.map(([kind,color],i)=>tinted(kind==='plain'?'var(--faint)':color,`${kind} ${percent(names[i]/all)}%`)))};
const meeting=(domain,technical)=>text('mono',tinted(LAYER_COLOR.domain,domain.join(' · ')),text('x','×'),tinted(LAYER_COLOR.technical,technical.join(' · ')));
const declared=name=>name==='(top)'?'module scope':name;

/* Words sized by weight; click one to find who speaks it. */
function cloud(terms,layer,{max=40,smallest=12,largest=30}={}){
  const shown=terms.slice(0,max);if(!shown.length)return empty('nothing here');
  const weights=shown.map(t=>t[2]),hi=Math.max(...weights),lo=Math.min(...weights);
  return box('cloud',...shown.map(([word,cat,weight])=>{
    const k=hi>lo?Math.sqrt((weight-lo)/(hi-lo)):1;
    return el('span',{style:`font-size:${(smallest+k*(largest-smallest)).toFixed(1)}px;color:${LAYER_COLOR[layer]};opacity:${(.55+.45*k).toFixed(2)}`,title:category(cat).name,onclick:()=>findWord(word)},word);
  }));
}
function technologyBars(cats,n=8){
  if(!cats.length)return empty('no technical vocabulary');
  const total=cats.reduce((a,c)=>a+c[1],0)||1;
  return box('bars',...cats.slice(0,n).flatMap(([cat,weight])=>[text('',category(cat).name),meter(weight/total,LAYER_COLOR.technical),text('num dim',Math.round(weight/total*100)+'%')]));
}
