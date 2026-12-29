drawings.push({
  id:'spine', name:'Spine',
  says: 'Each arc points to a part in use. Bars show its files.',
  draw(root,sketch,{W,H,dark,pick,hover}){
    const {parts,links,files,circles}=sketch;
    const w=Math.max(W,1190),h=Math.max(H,850);
    const svg=document.createElementNS(SVG,'svg');
    root.append(svg);
    svg.setAttribute('viewBox','0 0 '+w+' '+h);
    svg.setAttribute('width',W);svg.setAttribute('height',H);
    const [bg,ink,gray,line,blue,soft,amber,pale,select]=dark?
      ['#101214','#ecebe5','#aeb6bd','#343a42','#85b7ed','#23446c','#b3a0ea','#3f365c','#26313d']:
      ['#fbfaf7','#15243a','#526072','#d7dce0','#285ea4','#d8e5f6','#6f52b5','#ebe4f6','#e0ebf6'];
    const font='Arial, sans-serif',ctx=document.createElement('canvas').getContext('2d');
    function add(tag,attrs,g=svg){
      const e=document.createElementNS(svg.namespaceURI,tag);
      for(let k in attrs)e.setAttribute(k,attrs[k]);
      g.append(e);return e;
    }
    function width(s,size,b=400){
      ctx.font=b+' '+size+'px '+font;return ctx.measureText(s).width;
    }
    function title(g,s){add('title',{},g).textContent=s}
    function text(s,x,y,z,c=ink,b=400,max=Infinity,end=false,g=svg){
      z=Math.max(11,Math.min(z,z*max/Math.max(.1,width(s,z,b))));
      const t=add('text',{x,y,fill:c,'font-size':z,'font-weight':b,'font-family':font,
        'text-anchor':end?'end':'start','dominant-baseline':'central'},g);
      if(width(s,z,b)>max+1){t.setAttribute('textLength',max);t.setAttribute('lengthAdjust','spacingAndGlyphs')}
      t.textContent=s;
    }
    const fmt=n=>n.toLocaleString('en-US');
    const top=135, m=34, bottom=h-62, axis=w*.43, xName=axis+21, xBars=w*.609;
    const xLines=w-204,xFiles=w-m;
    const maxLines=Math.max(1,...parts.map(p=>p.lines)), ruler=xLines-xBars-87;
    const order=parts.slice().sort((a,b)=>Number(!a.uses.length&&!a.usedBy.length)-Number(!b.uses.length&&!b.usedBy.length)||
      a.step-b.step||b.uses.length-a.uses.length||b.usedBy.length-a.usedBy.length||a.i-b.i);
    // Exchange peers in a step if it reduces intersections on the page.
    const position=[];
    order.forEach((p,i)=>position[p.i]=i);
    function crossings(){
      let score=0;
      for(let i=0;i<links.length;i++){
        const {from,to}=links[i],a=position[from],b=position[to];
        for(let j=0;j<i;j++){
          const c=position[links[j].from],d=position[links[j].to];
          if((c-a)*(c-b)*(d-a)*(d-b)<0)score++;
        }
      }
      return score;
    }
    if(links.length<180&&order.length*links.length<4500){
      let best=crossings();
      for(let pass=0;pass<2;pass++)for(let i=1;i<order.length;i++)for(let j=i-1;j>=0;j--){
        const a=order[i],b=order[j];
        if(a.step!==b.step||!a.uses.length&&!a.usedBy.length||!b.uses.length&&!b.usedBy.length)break;
        position[a.i]=j;position[b.i]=i;
        const trial=crossings();
        if(trial<best){best=trial;order[i]=b;order[j]=a}
        else{position[a.i]=i;position[b.i]=j}
      }
    }
    const step=(bottom-top)/order.length;
    const center=[];
    order.forEach((p,i)=>center[p.i]=top+(i+.5)*step);
    text(sketch.name,m,46,38,ink,700,w*.37);
    const circularOnly=links.length>0&&links.every(l=>l.circular);
    const caption=!links.length?'No links between parts':circularOnly&&circles.length===1?
      'All linked parts form one circle.':'Each arc points from a part to one it uses.';
    const heading=add('g',{});
    function status(message=caption){
      heading.replaceChildren();
      text(message,axis+20,41,20,ink,700,w-axis-20-m,false,heading);
    }
    status();
    text('Thicker arcs show more uses. Bars split into files, largest first.',axis+20,71,16,gray);
    text('Dependencies',axis-18,top-20,14,gray,700,180,true);
    text('Part',xName,top-20,14,gray,700);
    const column=add('g',{});
    function header(s){
      column.replaceChildren();
      text(s,xBars,top-20,14,gray,700,xLines-xBars-75,false,column);
    }
    header('Files by size');
    text('Lines',xLines,top-20,14,gray,700,90,true);
    text('Files in circles',xFiles,top-20,14,gray,700,154,true);
    const nodes=[],edges=[];
    function light(i){
      hover(i);
      header(i===-1?'Files by size':'Direct links in place of bars');
      status(i===-1?caption:parts[i].name+'   ·   Uses '+parts[i].uses.length+'   ·   Used by '+parts[i].usedBy.length);
      const adjacent=new Map();
      for(const {g,l} of edges){
        let active=i===l.from||i===l.to;
        if(active){
          const other=i===l.from?l.to:l.from;
          if(!adjacent.has(other))adjacent.set(other,[]);
          adjacent.get(other).push((l.circular?'↻  ':l.nested?'⌂  ':'')+
            (i===l.from?'Used by ':'Uses ')+parts[i].name+'  × '+fmt(l.count));
        }
        g.setAttribute('opacity',active?1:i===-1?normal:.055);
      }
      for(const {p,r,g,bars,detail} of nodes){
        detail.replaceChildren();
        const matches=adjacent.get(p.i);
        bars.style.display=matches?'none':'';
        if(matches){
          const z=Math.min(15,step*.39);
          text(matches.join('    /    '),xBars,center[p.i],z,ink,700,xLines-xBars-76,false,detail);
        }
        r.setAttribute('fill',p.i===i?select:p.circle!=null&&!circularOnly?pale:bg);
        g.setAttribute('opacity',i===-1||p.i===i||adjacent.has(p.i)?1:.45);
      }
    }
    const normal=links.length>180?.18:links.length>90?.55:.93;
    const arcGroup=add('g',{});
    const scale=Math.max(step,...links.map(l=>Math.abs(center[l.from]-center[l.to])));
    // Within each row, separate the starts from the points and nest short arcs inside long ones.
    const ports=new Map();
    for(const p of parts){
      const keys=[...p.uses,...p.usedBy];
      for(const sign of [-1,1]){
        const group=keys.filter(k=>(links[k].from===p.i?-1:1)===sign);
        const other=k=>center[sign<0?links[k].to:links[k].from];
        group.sort((a,b)=>Math.sign(other(a)-center[p.i])-Math.sign(other(b)-center[p.i])||other(b)-other(a)||a-b);
        group.forEach((k,i)=>{
          const l=links[k], slot=ports.get(l)||{};
          slot[sign<0?'start':'end']=center[p.i]+step*((keys.length===group.length?0:-sign*.208)+(keys.length===group.length?.72:.36)*((i+.5)/group.length-.5));
          ports.set(l,slot);
        });
      }
    }
    for(const l of links.slice().sort((a,b)=>b.count-a.count)){
      const {start:a,end:b}=ports.get(l);
      const distance=Math.abs(a-b);
      const reach=Math.min(axis-m,Math.max(26,(axis-m-4)*Math.pow(distance/scale,.88)));
      const thickness=(links.length>75?.64:1)*Math.min(6,1.55+Math.log2(l.count)*.38);
      const c=l.circular?amber:l.nested?gray:blue;
      const arrow=Math.max(2.1,Math.min(7,step*(parts[l.to].uses.length?.175:.35)/parts[l.to].usedBy.length));
      const g=add('g',{},arcGroup);
      const path='M'+axis+' '+a+' C'+(axis-reach*1.33)+' '+a+' '+(axis-reach*1.33)+' '+b+' '+(axis-arrow*1.85)+' '+b;
      add('path',{d:path,fill:'none',stroke:bg,'stroke-width':thickness+(links.length>75?.5:2)},g);
      add('path',{d:path,fill:'none',stroke:c,'stroke-width':thickness,
        'stroke-dasharray':l.circular&&!circularOnly?'8 4':l.nested?'2 4':'none'},g);
      add('path',{d:'M'+axis+' '+b+'l-'+(arrow*2.3)+' -'+arrow+'v'+(arrow*2)+'Z',fill:c},g);
      add('circle',{cx:axis,cy:a,r:Math.min(arrow*.62,3.4),fill:c},g);
      title(g,parts[l.from].name+' uses '+parts[l.to].name+' · '+fmt(l.count));
      edges.push({g,l});g.setAttribute('opacity',normal);
      g.onmouseenter=()=>{
        light(-1);
        for(const edge of edges)edge.g.setAttribute('opacity',edge.g===g?1:.075);
        status(parts[l.from].name+' uses '+parts[l.to].name+'   ·   '+fmt(l.count)+(l.circular?'   ↻   Same circle':l.nested?'   ·   Nested':''));
      };
      g.onmouseleave=()=>light(-1);
    }
    for(const p of order){
      const y=center[p.i], g=add('g',{role:'button',tabindex:0,'aria-label':p.name,style:'cursor:pointer'});
      const r=add('rect',{x:axis+6,y:y-step/2,width:w-axis-6-m,height:step,fill:bg},g);
      const bars=add('g',{},g),detail=add('g',{'pointer-events':'none'},g);
      nodes.push({g,p,r,bars,detail});
      add('path',{d:'M'+(axis+6)+' '+(y-step/2)+'H'+(w-m),stroke:line},g);
      const z=Math.min(23,step*.56);
      const loop=p.circle!=null;
      if(loop&&!circularOnly)r.setAttribute('fill',pale);
      text((loop?'↻  ':'')+p.name,xName,y,z,loop?amber:ink,700,xBars-xName-17,false,g);
      const bh=Math.min(36,step*.56);
      let x=xBars;
      for(const [i,file] of p.inner.entries()){
        const dx=ruler*file.lines/maxLines;
        const band=add('rect',{x,y:y-bh/2,width:Math.max(.2,dx-.6),height:bh,fill:i%2?soft:blue},bars);
        title(band,file.name+' · '+fmt(file.lines)+' lines');
        if(dx>width(file.name,12)+14&&bh>=16)
          text(file.name,x+6,y,12,i%2?ink:dark?bg:'#fff',400,dx-12,false,bars);
        x+=dx;
      }
      text(fmt(p.lines),xLines,y,Math.min(z,19),ink,400,70,true,g);
      text(p.circled+' of '+p.files,xFiles,y,Math.min(z,18),p.circled?amber:gray,p.circled?700:400,138,true,g);
      g.onclick=()=>pick(p.i);g.onkeydown=e=>{if(e.key==='Enter')pick(p.i)};
      g.onmouseenter=g.onfocus=()=>light(p.i);g.onmouseleave=g.onblur=()=>light(-1);
    }
    add('path',{d:'M'+m+' '+bottom+'H'+(w-m),stroke:line});
    const note=[circularOnly?'All links are circular':circles.length?'↻  Dashed arcs stay within a circle':'No circles between parts'];
    if(links.some(l=>l.nested))note.push('Dotted arcs connect nested parts');
    if(links.length)note.push('Point to a part for its direct links or trace a single arc');
    text(note.join('      /      '),m,h-30,14,gray,400,w*.69);
    text(files.inCircles+' of '+files.all+' files in circles',xFiles,h-30,14,gray,700,w*.25,true);
  }
});
