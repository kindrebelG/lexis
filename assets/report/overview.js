// Five questions about the design, how the answers compare, and where to look.
const STANDING={'better than most':'var(--green)',typical:'var(--amber)','worse than most':'var(--red)','too little to tell':'var(--faint)'};
function renderOverview(){
  const look=f=>box('look',
    clickable('p',()=>visit(f.place),f.place),
    text('dim',f.hunch?text('faint','maybe: '):'',marked(f.says)));
  const quality=q=>{
    const color=STANDING[q.standing],first=q.findings.slice(0,3),rest=q.findings.slice(3),places=box('looks',...first.map(look));
    if(rest.length)places.append(el('button',{class:'chip',onclick:e=>{e.target.remove();places.append(...rest.map(look))}},`${rest.length} more`));
    return box('card quality',
      box('',box('name',dot(color),q.name),el('div',{class:'standing',style:`color:${color}`},q.standing),box('dim',q.question)),
      box('',box('summary',q.summary),first.length?places:''));
  };
  if(!A)return $('#v-overview').append(empty('not audited'));
  $('#v-overview').append(
    ...A.qualities.map(quality),
    box('caption','The five qualities are those Dave Farley names for software that stays easy to change. Each is compared with 63 open-source repositories, by findings per 100 files. \u201cMaybe\u201d marks a guess from what words mean: open the file before you act.'));
}
/* `names` in backquotes, set as code. */
const marked=says=>says.split('`').map((part,i)=>i%2?text('mono',part):part);
/* A finding may name a file, a directory or a type. */
function visit(place){
  const first=place.split(/, | and /)[0].replace(/\/$/,'');
  if(R.files.some(f=>f.path===first))openPath(first);
  else if(modByPath.has(first))openPath(first+'/');
  else go('boundaries');
}
