// The views to choose from, and those that draw the project as a whole.
const MAPS = [
  { id: 'honeycomb', name: 'Honeycomb', mark: 'M30 3l8 5v9l-8 5-8-5V8zM20 21l8 5v9l-8 5-8-5v-9zM40 21l8 5v9l-8 5-8-5v-9zM12 4l7 4v8l-7 4-7-4V8zM48 4l7 4v8l-7 4-7-4V8z' },
  { id: 'fractal', name: 'Fractal honeycomb', fresh: true, mark: 'M30 15l6 3.500v7l-6 3.500-6-3.500v-7zM30 1l4 2.300v5l-4 2.300-4-2.300v-5zM30 33l4 2.300v5l-4 2.300-4-2.300v-5zM14 8l4 2.300v5l-4 2.300-4-2.300v-5zM46 8l4 2.300v5l-4 2.300-4-2.300v-5zM14 26l4 2.300v5l-4 2.300-4-2.300v-5zM46 26l4 2.300v5l-4 2.300-4-2.300v-5z' },
  { id: 'boxes', name: 'Boxes', mark: 'M2 2h30v28H2zM36 2h22v12H36zM36 18h22v12H36zM2 34h18v8H2zM24 34h34v8H24z' },
  { id: 'tree', name: 'Dependencies', mark: 'M4 22C18 22 14 8 28 8M4 22C18 22 14 36 28 36M28 8C42 8 40 4 54 4M28 8C42 8 40 15 54 15M28 36C42 36 40 29 54 29M28 36C42 36 40 40 54 40' },
  { id: 'time', name: 'History', mark: 'M2 40C20 38 30 34 58 30V42H2zM2 30C20 27 34 16 58 14V27C34 30 20 35 2 37z' },
];
const sketch = sketchOf(data);
const wholeView = as => drawings.find(d => d.id === as);
// With no links between parts there is nothing for them to show.
const drawable = sketch.links.length > 0;
const viewThere = as => (wholeView(as) ? drawable : MAPS.some(m => m.id === as) && (as !== 'time' || past.length > 1) && (as !== 'fractal' || lean.parts.length > 1));
const firstView = 'honeycomb';
const isDark = () => matchMedia('(prefers-color-scheme: dark)').matches;
// The place on the maps that a part stands for; loose files of the top have none.
const placeOf = k => (valid(lean.parts[k]?.at) && lean.parts[k].at > 0 ? lean.parts[k].at : -1);
const partHere = () => {
  if (state.part >= 0) return state.part;
  const at = state.sel > 0 ? state.sel : state.focus;
  return at > 0 ? partOf[at] : -1;
};

const gallery = { key: '' };
function drawWhole() {
  const d = wholeView(state.as);
  if (!d || !view.w) return;
  const key = [state.as, view.w, view.h, isDark()].join();
  if (key === gallery.key) return;
  gallery.key = key;
  const z = Math.min(view.w / 1400, view.h / 1000);
  sheet(d, sketch, $('#drawing'), z, { dark: isDark(), pick: pickPart }).style.margin = `${Math.min(20, Math.max(0, (view.h - 1000 * z) / 2))}px 0 0 ${Math.max(0, (view.w - 1400 * z) / 2)}px`;
}

// Choosing a part chooses its place on the maps too, so another view opens there.
function pickPart(k) {
  if (k === state.part) k = -1;
  state.part = k;
  state.concept = state.note = -1;
  const at = k >= 0 ? placeOf(k) : -1;
  state.focus = at > 0 ? Math.max(0, parent[at]) : 0;
  state.sel = at;
  flyTo(state.focus);
  $('#side').scrollTop = 0;
  update(true);
  if (k >= 0) say(sketch.parts[k].name);
}

// Which parts one uses and which use it, the most first.
function partLists(k) {
  const p = sketch.parts[k];
  const side = (title, ks, other) => (ks.length ? [el('dt', null, `${title} ${plural(ks.length, 'part')}`), el('dd', null, el('ul', null, ...ks.map(n => sketch.links[n]).sort((a, b) => b.count - a.count).map(l => {
    const to = sketch.parts[l[other]];
    return el('li', null, ...hinted(el('button', { class: 'place', 'data-key': `part ${title} ${to.path}`, onclick: () => (wholeView(state.as) ? pickPart(to.i) : placeOf(to.i) > 0 ? goTo(placeOf(to.i)) : null) },
      el('span', null, to.name), el('span', null, '×' + l.count.toLocaleString('en') + (l.circular ? ' · circular' : ''))), `${l.example.at} uses ${l.example.what}`));
  })))] : []);
  return el('dl', null, ...side('Used by', p.usedBy, 'from'), ...side('Uses', p.uses, 'to'));
}

function aboutPart(k) {
  const p = sketch.parts[k], at = placeOf(k);
  return [el('p', null, `${p.path === '.' ? 'Small files at the top' : p.path} · ${plural(p.files, 'file')} · ${plural(p.lines, 'line')}`),
    p.circled ? el('p', null, `${p.circled === p.files ? 'All' : p.circled} of its files in circles`) : '',
    at > 0 ? el('p', null, el('button', { class: 'term', 'data-key': 'inside', onclick: () => { state.sel = -1; state.focus = kids[at].length ? at : parent[at]; look(firstView); } }, 'Look inside')) : '',
    partLists(k)];
}

// ---- choosing a view ----
function renderViews() {
  const button = (id, name, says, picture) => hinted(el('button', { value: id, onclick: () => look(id) }, picture, el('span', null, name)), says);
  const glyph = m => {
    const box = el('div', { class: 'small' }), svg = document.createElementNS(SVG, 'svg'), path = document.createElementNS(SVG, 'path');
    svg.setAttribute('viewBox', '0 0 60 44');
    path.setAttribute('d', m.mark);
    svg.append(path);
    box.append(svg);
    return box;
  };
  const whole = drawable ? drawings.map(d => button(d.id, d.name, d.says, el('div', { class: 'small', 'data-small': d.id }))) : [];
  const maps = fresh => MAPS.filter(m => !m.fresh === !fresh && viewThere(m.id)).map(m => button(m.id, m.name, VIEW_SAYS[m.id], glyph(m)));
  const trying = [...maps(true), ...whole];
  $('#as').replaceChildren(...maps(false).flat(), ...(trying.length ? [el('h2', null, 'Experimental')] : []), ...trying.flat());
  drawSmall();
}
// One at a time and after the page is up, so that nobody waits for them.
let smalls = 0;
async function drawSmall() {
  const mine = ++smalls;
  for (const d of drawable ? drawings : []) {
    await new Promise(r => setTimeout(r, 0));
    const box = $(`[data-small=${d.id}]`);
    if (mine !== smalls || !box) return;
    sheet(d, sketch, box, box.clientWidth / 1400, { dark: isDark() }).inert = true;
  }
}
