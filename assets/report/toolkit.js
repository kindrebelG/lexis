// Generic page-building helpers. Knows nothing about lexis.
const $=s=>document.querySelector(s);
const el=(tag,attrs={},...kids)=>{
  const e=document.createElement(tag);
  for(const[k,v]of Object.entries(attrs)){
    if(k==='class')e.className=v;
    else if(k==='style')e.style.cssText=v;
    else if(k.startsWith('on'))e.addEventListener(k.slice(2),v);
    else e.setAttribute(k,v);
  }
  for(const c of kids.flat()){if(c==null||c===false||c==='')continue;e.append(c.nodeType?c:document.createTextNode(c))}
  return e;
};
const box=(cls,...kids)=>el('div',{class:cls},...kids);
const text=(cls,...kids)=>el('span',{class:cls},...kids);
const strong=(color,...kids)=>el('b',{style:`color:${color}`},...kids);
const tinted=(color,...kids)=>el('span',{style:`color:${color}`},...kids);
const heading=(...kids)=>el('h2',{},...kids);
const card=(title,...kids)=>box('card',heading(title),...kids);
const empty=message=>box('empty',message);
const clickable=(cls,onclick,...kids)=>el('div',{class:cls,onclick},...kids);
const chip=(label,on,onclick,color)=>el('button',{class:'chip'+(on?' on':''),onclick},color?el('i',{style:`background:${color}`}):'',label);
const dot=(color,cls='')=>el('i',{class:'dot '+cls,style:`background:${color}`});
const meter=(share,color)=>box('mini',el('i',{style:`width:${(share||0)*100}%;background:${color}`}));
const stacked=segments=>{
  const total=segments.reduce((a,[share])=>a+share,0)||1;
  return box('layers',...segments.map(([share,color])=>el('i',{style:`width:${share/total*100}%;background:${color}`})));
};
const replace=(node,...kids)=>{node.innerHTML='';node.append(...kids.flat().filter(k=>k&&k!==''));return node};

const clamp=(x,lo,hi)=>Math.max(lo,Math.min(hi,x));
const mix=(a,b,t)=>`rgb(${a.map((x,i)=>Math.round(x+(b[i]-x)*clamp(t,0,1))).join(',')})`;
const percent=x=>x==null?'·':String(Math.round(x*100));
const human=n=>n>=1e6?(n/1e6).toFixed(1)+'M':n>=1e4?(n/1e3).toFixed(1).replace('.0','')+'k':String(n);
const tally=list=>{const m=new Map();for(const x of list)m.set(x,(m.get(x)||0)+1);return[...m].sort((a,b)=>b[1]-a[1])};
