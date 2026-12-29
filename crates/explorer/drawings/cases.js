drawings.push({
  id: 'cases', name: 'Type cases',
  says: 'Find a part in large type. Below: who uses it, how often.',
  draw(root, sketch, {W,H,dark,pick,hover}) {
    const {parts,links,circles,files}=sketch;
    const svg=document.createElementNS(SVG,'svg');
    root.append(svg);
    const width=Math.max(1120,W), height=Math.max(800,H), margin=34, space=width-2*margin;
    svg.setAttribute('viewBox', '0 0 '+width+' '+height);
    svg.setAttribute('width',W); svg.setAttribute('height',H);
    const [paper,ink,sub,rule,sea,foam,plum,rose,hi]=dark?
      ['#101214','#f0ede6','#afb9bc','#42494a','#74c7bb','#192b2c','#b3a0ea','#262133','#353d44']:
      ['#fbfaf7','#182829','#515e5e','#c7cdca','#12675e','#e5efeb','#6f52b5','#efeaf7','#ede4cd'];
    const font='Arial, sans-serif', display='Georgia, serif';
    function add(tag,attr,par=svg){
      let e=document.createElementNS(svg.namespaceURI,tag);
      for(let k in attr)e.setAttribute(k,attr[k]);
      par.append(e); return e;
    }
    const ctx=document.createElement('canvas').getContext('2d');
    function measure(s,z,b=400,f=font){ctx.font=b+' '+z+'px '+f;return ctx.measureText(s).width}
    function rect(x,y,w,h,c,g){return add('rect',{x,y,width:w,height:h,fill:c},g)}
    function label(s,x,y,z,c=ink,b=400,anchor='start',f=font,g=svg,max=Infinity){
      z=Math.max(11,Math.min(z,z*max/Math.max(.01,measure(s,z,b,f))));
      let t=add('text',{x,y,fill:c,'font-size':z,'font-family':f,'font-weight':b,
        'text-anchor':anchor,'dominant-baseline':'central'},g);
      if(measure(s,z,b,f)>max+1){t.setAttribute('textLength',max);t.setAttribute('lengthAdjust','spacingAndGlyphs')}
      t.textContent=s;return t;
    }
    const number=n=>n.toLocaleString('en-US');
    const marks=[];
    const detail=add('g',{});
    function describe(p,target,link){
      detail.replaceChildren();
      const sentence=!p?'Each heading counts the parts that use it. Read down for names and use counts.':
        link?p.name+' uses '+target.name+'   ·   '+number(link.count)+(link.circular?'   ↻   Same circle':link.nested?'   ·   Nested':''):
        p.name+'   ·   Used by '+p.usedBy.length+'   ·   Uses '+p.uses.length;
      label(sentence,width-margin,68,15,sub,400,'end',font,detail,space*.61);
    }
    function item(p,x,y,w,h,base=paper,target,link){
      const g=add('g',{role:'button',tabindex:0,'aria-label':p.name,style:'cursor:pointer'});
      const r=rect(x,y,w,h,base,g); marks.push({i:p.i,r,base});
      function light(i){
        hover(i);
        describe(i===-1?null:p,target,link);
        for(const m of marks)m.r.setAttribute('fill',i===m.i?hi:m.base);
      }
      g.onmouseenter=g.onfocus=()=>light(p.i);
      g.onmouseleave=g.onblur=()=>light(-1);
      g.onclick=()=>pick(p.i);
      g.onkeydown=e=>{if(e.key==='Enter')pick(p.i)};
      return g;
    }
    const ranked=parts.slice().sort((a,b)=>b.usedBy.length-a.usedBy.length||b.step-a.step||a.i-b.i);
    const used=ranked.filter(p=>p.usedBy.length);
    const others=ranked.filter(p=>!p.usedBy.length&&p.uses.length);
    const alone=ranked.filter(p=>!p.usedBy.length&&!p.uses.length);
    const allCircular=links.length&&links.every(l=>l.circular);
    const notes=[allCircular?'All links are circular':
      circles.length?'↻  In the same circle':'No circles between parts'];
    if(links.some(l=>l.nested))notes.push('⌂  Nested link');
    notes.push(number(files.inCircles)+' of '+number(files.all)+' files in circles');
    label(sketch.name,margin,45,41,ink,700,'start',display,svg,space*.34);
    const headline=circles.length===1&&circles[0].length===parts.length?
      'All '+parts.length+' parts form one circle':'Who uses each part';
    label(headline,width-margin,35,24,allCircular?plum:sea,700,'end');
    describe();
    rect(margin,91,space,2,ink);
    let bottom=height-56;
    rect(margin,bottom,space,1,ink);
    // Name each group when it fits. The marks remain beside the actual links.
    const groups=circles.map(group=>group.map(i=>parts[i].name).join(', ')).join('   /   ');
    if(!allCircular&&circles.length&&measure(groups,14)<space*.35)notes[0]=(circles.length>1?'↻  Circles of parts     ':'↻  Circle of parts     ')+groups;
    label(notes.join('     /     '),margin,height-29,14,sub,400,'start',font,svg,space*.57);

    // Parts with no incoming links have their own strip, including isolated parts.
    function strip(list,title){
      if(!list.length)return;
      const widest=Math.max(...list.map(p=>measure(p.name,17,700)))+32;
      const cols=Math.min(list.length,Math.max(4,Math.floor((space-187)/widest)));
      const rows=Math.ceil(list.length/cols), w=(space-187)/cols, h=used.length?Math.min(parts.length>30?34:52,(height-200)*.39/rows):(height-150)/rows;
      bottom-=h*rows;
      label(title,margin,bottom+h/2,15,sub,700);
      list.forEach((p,i)=>{
        let x=margin+187+w*(i%cols),y=bottom+Math.floor(i/cols)*h;
        let g=item(p,x+1,y+1,w-2,h-2);
        rect(x,y,1,h,rule);
        label(p.name,x+14,y+h/2,Math.min(h*.4,25),ink,700,'start',font,g,w-26);
      });
      rect(margin,bottom,space,1,ink);
    }
    strip(alone,'No links'); strip(others,'Used by no parts');
    const top=93, avail=bottom-top;
    // Fit contiguous runs into rows. Budget label space before allocating bar space.
    const cost=p=>Math.min(space/(used.length>30?5:3),Math.max(202,Math.max(...p.usedBy.map(k=>measure(parts[links[k].from].name,12)))+116,
      measure(p.name,19,700,display)+56));
    const need=p=>p.usedBy.length+2.85;
    const maxUsers=used[0]?.usedBy.length||1;
    const maxCols=used.length<=6?3:6;
    const best=[{score:0,rows:[]}];
    for(let j=1;j<=used.length;j++){
      let winner={score:Infinity};
      for(let i=j-1;i>=Math.max(0,j-maxCols);i--){
        const items=used.slice(i,j), min=items.reduce((n,p)=>n+cost(p),0);
        if(min>space+.01&&j-i>1)break;
        const units=need(used[i]), waste=items.reduce((n,p)=>n+units-need(p),0)/items.length;
        const score=best[i].score+units+2*waste+1.1*(space/min-1)**2;
        if(score<winner.score)winner={score,rows:best[i].rows.concat({items,units,min})};
      }
      best.push(winner);
    }
    const layout=best[used.length].rows;
    let total=layout.reduce((n,r)=>n+r.units,0);
    // Keep the complete headings even if the lists exceed the page.
    let limit=maxUsers;
    while(total*14>avail && limit>1){
      limit--;
      for(const r of layout)r.units=Math.min(r.units,limit+2.85);
      total=layout.reduce((n,r)=>n+r.units,0);
    }
    label((limit<maxUsers?'Only the most frequent users shown. ':'')+'Bars compare uses within each list.',
      width-margin,height-29,14,sub,400,'end',font,svg,space*.41);
    let y=top;
    for(let {items,units,min} of layout){
      const h=units*avail/total;
      let x=margin;
      for(const p of items){
        const w=cost(p)*space/min, pad=Math.min(21,w*.054), isCircle=p.circle!=null;
        const accent=isCircle?plum:sea;
        const incoming=p.usedBy.map(k=>links[k]).sort((a,b)=>b.count-a.count||a.from-b.from).slice(0,limit);
        const head=Math.min(88,h*2.36/units);
        const step=(h-head-Math.min(15,h*.05))/incoming.length;
        const g=item(p,x+1,y+1,w-2,head-1,isCircle?rose:foam);
        const titleSize=Math.min(18+21*Math.sqrt(p.usedBy.length/maxUsers),head*.56);
        label(p.name,x+pad,y+head*.48,titleSize,ink,700,'start',display,g,w-pad*2-42);
        label(p.usedBy.length,x+w-pad,y+head*.49,titleSize*.85,accent,400,'end',display,g);
        let size=Math.min(21,step*.74,w*.062,13+8*Math.sqrt(p.usedBy.length/maxUsers));
        const names=incoming.map(l=>(l.circular&&!allCircular?'↻  ':l.nested?'⌂  ':'')+parts[l.from].name);
        const col=Math.min(w*.54,Math.max(...names.map(s=>measure(s,Math.max(size,11))))+10);
        const countW=measure(number(incoming[0].count),Math.max(11,size*.88),700)+10;
        const track=w-pad*2-col-countW;
        incoming.forEach((l,i)=>{
          const mid=y+head+step*(i+.5), q=parts[l.from], c=l.circular?plum:sea;
          const row=item(q,x+1,mid-step/2,w-2,step,paper,p,l);
          label(names[i],x+pad,mid,size,l.circular&&!allCircular?plum:ink,400,'start',font,row,col-8);
          const bh=Math.max(4,Math.min(step*.57,31));
          rect(x+pad+col,mid-bh/2,track,bh,l.circular?rose:foam,row);
          rect(x+pad+col,mid-bh/2,Math.max(.9,track*l.count/incoming[0].count),bh,c,row);
          label(number(l.count),x+w-pad,mid,size*.88,c,700,'end',font,row);
        });
        if(x>margin)rect(x-1,y,1,h,rule);
        x+=w;
      }
      y+=h;
      if(y<bottom-.1)rect(margin,y,space,1,ink);
    }
  }
});
