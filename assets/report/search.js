// Find a module, a file, or everything that speaks a word.
let results=null;
function findWord(word){$('#q').value=word;search(word)}
function closeResults(){results?.remove();results=null}
function search(query){
  closeResults();
  const q=query.trim().toLowerCase();if(!q)return;
  const matches=list=>list.filter(x=>x.path.toLowerCase().includes(q)).slice(0,6);
  const group=(title,units)=>units.length?[box('dim',title),...units.map(([path,unit])=>clickable('hit',()=>{openPath(path);closeResults()},path,unit?strong(altitudeColor(unit.altitude),percent(unit.altitude)):''))]:[];
  const found=[
    ...group(`files that speak “${q}”`,(termFiles.get(q)||[]).slice(0,8).map(f=>[R.files[f].path])),
    ...group('modules',matches(R.modules).map(m=>[m.path+'/',m])),
    ...group('files',matches(R.files).map(f=>[f.path,f]))];
  results=box('tip results on',...(found.length?found:[empty('nothing matches')]));
  document.body.append(results);
}
$('#q').addEventListener('input',e=>search(e.target.value));
document.addEventListener('keydown',e=>{
  if(e.key==='/'&&document.activeElement!==$('#q')){e.preventDefault();$('#q').focus()}
  if(e.key==='Escape'){$('#q').value='';closeResults();$('#q').blur()}
});
document.addEventListener('mousedown',e=>{if(!results?.contains(e.target)&&e.target!==$('#q'))closeResults()});

start();
