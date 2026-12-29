// A pannable, zoomable field of text labels on a canvas. Knows nothing about
// what the labels mean: points are {text,x,y,size,color,strength}.
function labelField(canvas,points,{alpha,onHover,onPick}){
  const FONT='ui-monospace,Menlo,monospace';
  const ctx=canvas.getContext('2d');
  const view={zoom:1,x:0,y:0};
  let boxes=[],hovered=-1,drag=null;
  spread();

  // Push overlapping labels apart once, in normalised space.
  function spread(){
    const S=900;
    points.forEach(p=>{ctx.font=`${p.size}px ${FONT}`;p.width=ctx.measureText(p.text).width});
    for(let round=0;round<120;round++){
      let moved=0;
      for(let i=0;i<points.length;i++)for(let j=i+1;j<points.length;j++){
        const a=points[i],b=points[j];
        const dx=(a.x-b.x)*S/2,dy=(a.y-b.y)*S/2;
        const ox=(a.width+b.width)/2+6-Math.abs(dx),oy=(a.size+b.size)/2*.75-Math.abs(dy);
        if(ox<=0||oy<=0)continue;
        moved++;
        const axis=oy<ox?'y':'x',gap=Math.min(ox,oy),side=(axis==='y'?dy:dx)<0?-1:1;
        const push=(gap/2+.5)*side*2/S,sum=a.strength+b.strength+.4;
        a[axis]+=push*(b.strength+.2)/sum;b[axis]-=push*(a.strength+.2)/sum;
      }
      if(!moved)break;
    }
  }
  function place(p,W,H){
    const s=Math.min(W,H)*.42*view.zoom;
    return[W/2+p.x*s*(W/Math.min(W,H))*.85+view.x,H/2+p.y*s+view.y];
  }
  function draw(){
    const ratio=devicePixelRatio||1,W=canvas.clientWidth,H=canvas.clientHeight;
    canvas.width=W*ratio;canvas.height=H*ratio;ctx.setTransform(ratio,0,0,ratio,0,0);
    ctx.textAlign='center';ctx.textBaseline='middle';boxes=[];
    for(const i of points.map((_,i)=>i).sort((a,b)=>points[a].strength-points[b].strength)){
      const p=points[i],opacity=i===hovered?1:alpha(i);if(!opacity)continue;
      const[x,y]=place(p,W,H);if(x<-100||x>W+100||y<-40||y>H+40)continue;
      const size=p.size*clamp(Math.sqrt(view.zoom),.8,1.6);
      ctx.font=`${size}px ${FONT}`;ctx.globalAlpha=opacity;ctx.fillStyle=p.color;ctx.fillText(p.text,x,y);
      const w=ctx.measureText(p.text).width;boxes.push([i,x-w/2,y-size/2,w,size]);
    }
  }
  function under(e){
    const r=canvas.getBoundingClientRect(),x=e.clientX-r.left,y=e.clientY-r.top;
    return boxes.findLast(([,bx,by,w,h])=>x>=bx&&x<=bx+w&&y>=by&&y<=by+h)?.[0]??-1;
  }
  canvas.addEventListener('wheel',e=>{
    e.preventDefault();
    const r=canvas.getBoundingClientRect(),mx=e.clientX-r.left-canvas.clientWidth/2,my=e.clientY-r.top-canvas.clientHeight/2;
    const zoom=clamp(view.zoom*Math.exp(-e.deltaY*.0015),.5,8),k=zoom/view.zoom;
    view.x=mx-(mx-view.x)*k;view.y=my-(my-view.y)*k;view.zoom=zoom;draw();
  },{passive:false});
  canvas.addEventListener('mousedown',e=>{drag={x:e.clientX,y:e.clientY,from:{...view},moved:false};canvas.classList.add('drag')});
  window.addEventListener('mouseup',e=>{if(drag&&!drag.moved){onPick(under(e));draw()}drag=null;canvas.classList.remove('drag')});
  canvas.addEventListener('mouseleave',()=>{hovered=-1;onHover(-1)});
  window.addEventListener('mousemove',e=>{
    if(drag){
      const dx=e.clientX-drag.x,dy=e.clientY-drag.y;drag.moved||=Math.abs(dx)+Math.abs(dy)>3;
      view.x=drag.from.x+dx;view.y=drag.from.y+dy;return draw();
    }
    if(e.target!==canvas)return;
    const i=under(e);if(i!==hovered){hovered=i;draw()}
    onHover(i,e);
  });
  window.addEventListener('resize',()=>canvas.clientWidth&&draw());
  return{draw};
}
