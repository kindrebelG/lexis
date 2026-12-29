drawings.push({
  id:'foldout', name:'Foldout',
  says: 'Read left to right: each name uses those at its right edge.',
  draw(root,sketch,{W,H,dark,pick,hover}){
    const {parts,links,circles,files}=sketch;
    const svg=document.createElementNS(SVG,'svg');
    root.append(svg);
    let width=Math.max(W,1200), height=Math.max(H,900);
    function make(tag,attrs,g=svg){
      const e=document.createElementNS(svg.namespaceURI,tag);
      Object.entries(attrs).forEach(([k,v])=>e.setAttribute(k,v));
      g.append(e);return e;
    }
    const [paper,ink,muted,rule,accent,hot,loop,loopBG]=dark?
      ['#101214','#edf3fa','#adbdcb','#404753','#8ccccc','#f8c272','#b3a0ea','#443a63']:
      ['#fbfaf7','#122d37','#4a616c','#becbcf','#156867','#f3bb60','#6f52b5','#e6def4'];
    const font='Arial, sans-serif', ctx=document.createElement('canvas').getContext('2d');
    function length(name,z,b){ctx.font=b+' '+z+'px '+font;return ctx.measureText(name).width}
    function text(s,x,y,z,color=ink,b=400,max=Infinity,g=svg,end=false){
      z=Math.max(11,Math.min(z,z*max/Math.max(.1,length(s,z,b))));
      const t=make('text',{x,y,fill:color,'font-weight':b,'font-size':z,'font-family':font,
        'text-anchor':end?'end':'start','dominant-baseline':'central'},g);
      if(length(s,z,b)>max+1){t.setAttribute('textLength',max);t.setAttribute('lengthAdjust','spacingAndGlyphs')}
      t.textContent=s;
    }
    const m=35, top=116, span=width-m*2, bottom=height-64;
    const alone=parts.filter(p=>!p.usedBy.length&&!p.uses.length);
    const active=parts.filter(p=>p.usedBy.length||p.uses.length);
    const aside=alone.length?Math.ceil(alone.length/6)*42+19:0;
    const room=bottom-top-aside;
    // Use one occurrence to carry each continuation. Deeper parents tend to
    // keep the longest paths intact. Never continue through a reversed edge.
    const parent=new Map();
    for(const p of active){
      const incoming=p.usedBy.map(k=>links[k]).filter(l=>!l.nested&&!l.back);
      incoming.sort((a,b)=>parts[b.from].step-parts[a.from].step||a.from-b.from);
      if(incoming.length)parent.set(p.i,incoming[0]);
    }
    const order=(a,b)=>b.p.step-a.p.step||a.p.i-b.p.i;
    function branch(p,link=null,expand=true){
      const kids=expand?p.uses.map(k=>{
        const l=links[k]; return branch(parts[l.to],l,parent.get(l.to)===l);
      }):[];
      const rows=kids.reduce((n,k)=>n+k.rows,0)||1;
      const levels=1+Math.max(0,...kids.map(k=>k.levels));
      kids.sort((a,b)=>b.levels-a.levels||order(a,b));
      return {p,link,kids,rows,levels};
    }
    const starts=active.filter(p=>!parent.has(p.i)&&p.uses.length);
    let forest=starts.map(p=>branch(p));
    // Unfold repeated paths when there is room. A budget stops expansion
    // before a shared subgraph can generate exponentially many occurrences.
    let budget=Math.floor(room/24);
    function unfold(p,link=null){
      if(budget<=0)return null;
      const kids=[];
      if(!link||!link.nested&&!link.back){
        for(const k of p.uses){
          const l=links[k], child=unfold(parts[l.to],l);
          if(!child)return null;
          kids.push(child);
        }
      }
      if(!kids.length)budget--;
      return {p,link,kids:kids.sort((a,b)=>b.levels-a.levels||order(a,b)),
        levels:1+Math.max(0,...kids.map(t=>t.levels)),rows:kids.reduce((n,t)=>n+t.rows,0)||1};
    }
    const full=starts.map(p=>unfold(p));
    if(full.every(t=>t&&t.levels*123<=span))forest=full;
    const rows=trees=>trees.reduce((n,k)=>n+k.rows,0);
    const levels=trees=>Math.max(1,...trees.map(k=>k.levels));
    const orderTrees=(a,b)=>b.levels-a.levels||b.rows-a.rows||order(a,b);
    let books, abbreviated=false;
    if(rows(forest)*17>room||levels(forest)*123>span){
      // On dense webs lay out the direct lists side by side.
      forest=active.filter(p=>p.uses.length).map(p=>{
        const kids=p.uses.map(k=>branch(parts[links[k].to],links[k],false)).sort(order);
        return {p,kids,rows:kids.length,levels:2};
      }).sort((a,b)=>a.p.step-b.p.step||a.p.i-b.p.i);
      const count=Math.min(Math.floor(span/286),Math.ceil(rows(forest)*20/room));
      // Reserve label height. Split an overfull column at a part boundary.
      const capacity=Math.floor(room*.88/14);
      function pack(limit){
        const columns=[[]];
        for(const tree of forest){
          let list=tree.kids;
          if(list.length>limit)list=list.slice().sort((a,b)=>b.link.count-a.link.count).slice(0,limit);
          if(rows(columns.at(-1))+list.length>capacity)columns.push([]);
          columns.at(-1).push({...tree,kids:list,rows:list.length});
        }
        return columns;
      }
      let limit=Math.min(capacity,Math.max(...forest.map(t=>t.rows)));
      while(limit>1&&pack(limit).length>count)limit--;
      abbreviated=forest.some(t=>t.rows>limit);
      if(abbreviated)books=pack(limit);
      else {
        books=[];
        const rest=forest.slice();
        for(let n=count;n>0;n--){
          const target=rows(rest)/n, book=[];
          while(rest.length&&(!book.length||n===1||rows(book)+rest[0].rows*.5<=target))book.push(rest.shift());
          if(book.length)books.push(book);
        }
        if(books.some(book=>rows(book)>capacity))books=pack(limit);
      }
    }else{
      forest.sort(orderTrees);
      books=[forest];
    }
    const flat=books.length>1, sameCircle=links.length>0&&links.every(l=>l.circular);
    const gap=30, bookW=(span-gap*(books.length-1))/books.length;
    const instances=[];
    function register(p,g,shape){
      instances.push({p,shape,g});
      g.setAttribute('tabindex','0');g.setAttribute('role','button');g.setAttribute('aria-label',p.name);
      g.style.cursor='pointer';
      function focus(i){
        hover(i);
        for(const t of instances){
          t.shape.setAttribute('stroke',t.p.i===i?hot:paper);
          t.shape.setAttribute('stroke-width',t.p.i===i?3:1.6);
          t.g.style.opacity=i===-1||t.p.i===i?1:.64;
        }
      }
      g.onmouseenter=g.onfocus=()=>focus(p.i);g.onmouseleave=g.onblur=()=>focus(-1);
      g.onclick=()=>pick(p.i);g.onkeydown=e=>{if(e.key==='Enter')pick(p.i)};
    }
    const palette=dark?['#235c69','#236c71','#337b78','#70aa9f','#78ab95','#9cbda5','#c6d7b6']:
      ['#103e50','#145863','#1d7173','#69ab99','#7ab497','#acd3ab','#d6e7c4'];
    let continued=false;
    books.forEach((trees,j)=>{
      const start=m+j*(bookW+gap);
      const gutter=Math.min(16,room*.12/Math.max(1,trees.length-1)), unit=(room-gutter*(trees.length-1))/Math.max(1,rows(trees));
      function paint(node,d,y,x=start){
        const {p,kids,link}=node;
        const col=flat&&d===0?bookW*.43:(start+bookW-x)/node.levels, h=node.rows*unit, mid=y+h/2, tooth=Math.min(11,unit*.29);
        const circular=link?.circular, more=!flat&&!kids.length&&p.uses.length>0;
        if(more)continued=true;
        const tone=kids.length?Math.min(4,d):more?5:6;
        const color=circular?loopBG:palette[tone], fg=circular?loop:tone<=2?'#fff':'#0e3034';
        const g=make('g',{});
        let path='M'+x+' '+y+'H'+(x+col);
        let yy=y;
        for(const child of kids){
          const cy=yy+child.rows*unit/2;
          path+='V'+(cy-tooth)+'l'+tooth+' '+tooth+'l-'+tooth+' '+tooth;
          yy+=child.rows*unit;
        }
        path+='V'+(y+h)+'H'+x;
        if(d)path+='V'+(mid+tooth)+'l'+tooth+' -'+tooth+'l-'+tooth+' -'+tooth;
        const shape=make('path',{d:path+'Z',fill:color,stroke:paper,'stroke-width':1.6,'stroke-linejoin':'round'},g);
        register(p,g,shape);
        const pad=Math.min(19,col*.073), left=x+pad+(d?tooth:0);
        const z=Math.min(flat&&d?13:25,h*.61,col*.119);
        const title=(circular&&!sameCircle?'↻  ':link?.nested?'⌂  ':'')+p.name;
        const right=x+col-pad;
        const showCount=!!link;
        const count=showCount?link.count.toLocaleString('en-US'):'';
        const countSize=Math.max(11,Math.min(15,z*.8));
        const reserve=showCount?length(count,countSize,400)+9:0;
        text(title,left,mid,z,fg,700,col-(left-x)-pad-(more?18:0)-reserve,g);
        if(showCount)text(count,right-(more?18:0),mid,countSize,fg,400,reserve,g,true);
        if(more)text('…',x+col-pad,mid,Math.min(z,17),fg,700,16,g,true);
        yy=y;
        kids.forEach(child=>{paint(child,d+1,yy,x+col);yy+=child.rows*unit});
      }
      let y=top;
      trees.forEach(t=>{paint(t,0,y);y+=t.rows*unit+gutter});
    });
    if(alone.length){
      const y=active.length?bottom-aside+19:top;
      text('No links',m,y+20,15,muted,700);
      const n=Math.min(6,alone.length),w=(span-106)/n;
      alone.forEach((p,i)=>{
        const x=m+106+i%n*w,yy=y+Math.floor(i/n)*42;
        const g=make('g',{}),shape=make('rect',{x,y:yy,width:w,height:42,fill:paper,stroke:paper},g);
        register(p,g,shape);
        text(p.name,x+10,yy+20,16,ink,700,w-20,g);
      });
    }
    text(sketch.name,m,51,44,ink,700,span*.37);
    text(!active.length?'No links between parts':flat?'Read each pair of columns →':'Read from left to right →',width-m,39,22,accent,700,span*.55,svg,true);
    if(active.length)text('Each part uses the names touching its right edge. Counts show how often.',width-m,74,17,muted,400,span*.55,svg,true);
    make('path',{d:'M'+m+' 97h'+span+'M'+m+' '+(bottom+10)+'h'+span,stroke:rule});
    const notes=[sameCircle?(circles.length===1?'All linked parts form one circle':'All links are circular'):circles.length?'↻  Both parts are in the same circle':'No circles between parts'];
    if(links.some(l=>l.nested))notes.push('⌂  Nested');
    if(abbreviated)notes.push('Only the most frequent links shown. Some targets may be absent.');
    else if(!flat&&links.length)notes.push('Shared parts can appear more than once');
    if(continued&&!flat)notes.push('…  Find the same name to continue');
    if(flat)notes.push('Find a name on the left to continue');
    text(notes.join('      /      '),m,height-27,14,muted,400,span*.68);
    text(files.inCircles+' of '+files.all+' files in circles',width-m,height-27,14,muted,400,span*.29,svg,true);
    svg.setAttribute('viewBox','0 0 '+width+' '+height);svg.setAttribute('width',W);svg.setAttribute('height',H);
  }
});
