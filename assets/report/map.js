// The semantic map: words used in the same files sit near each other.
let drawMap=()=>{};
function renderMap(){
  const words=R.map;if(!words.length)return $('#mapwrap').append(empty('not enough shared vocabulary for a map'));
  const shown={domain:true,technical:true};let only=null,picked=null;
  const weights=words.map(w=>w.w),hi=Math.max(...weights),lo=Math.min(...weights);
  const layerOf=w=>w.cat===0?'domain':'technical';
  const points=words.map(w=>{
    const strength=hi>lo?Math.sqrt((w.w-lo)/(hi-lo)):1;
    return{text:w.t,x:w.x,y:w.y,strength,size:10+strength*16,color:w.cat===0?(w.ctx==null?HUES[0]:hue(w.ctx)):'#5ec8ff'};
  });
  const near=i=>new Set(words.map((w,j)=>[j,(w.x-words[i].x)**2+(w.y-words[i].y)**2]).sort((a,b)=>a[1]-b[1]).slice(0,14).map(x=>x[0]));
  let neighbours=null;
  const field=labelField($('#field'),points,{
    alpha:i=>{
      const w=words[i];if(!shown[layerOf(w)])return 0;
      let a=w.cat===0?.55+.45*points[i].strength:.35+.4*points[i].strength;
      if(only!=null&&w.ctx!==only)a*=.12;
      if(neighbours&&!neighbours.has(i))a*=.15;
      return i===picked?1:a;
    },
    onPick:i=>{picked=i<0||i===picked?null:i;neighbours=picked==null?null:near(picked)},
    onHover:(i,e)=>i<0?hideTip():showTip(e,describeWord(words[i])),
  });
  drawMap=field.draw;

  const layers=['domain','technical'].map(layer=>chip(layer,true,e=>{shown[layer]=!shown[layer];e.currentTarget.classList.toggle('on');drawMap()},LAYER_COLOR[layer]));
  const contexts=R.contexts.slice(0,10).map((_,i)=>chip(contextName(i),false,()=>{
    only=only===i?null:i;contexts.forEach((c,j)=>c.classList.toggle('on',j===only));drawMap();
  },hue(i)));
  $('#maptools').append(...layers,...contexts);
}
function describeWord(w){
  const speakers=termFiles.get(w.t)||[];
  return[
    el('div',{class:'word',style:`color:${w.cat===0?LAYER_COLOR.domain:LAYER_COLOR.technical}`},w.t),
    box('dim',category(w.cat).name,w.ctx!=null?` · ${contextName(w.ctx)}`:''),
    ...speakers.slice(0,6).map(f=>box('faint',R.files[f].path)),
    speakers.length>6?box('faint',`+ ${speakers.length-6} more`):''];
}
