// The side panel. All text goes in as text, never as markup.
const $ = s => document.querySelector(s);
const tip = $('#tip');
const FEW = { notes: 3, concepts: 6 };
const all = { notes: false, concepts: false };
const LABELS_OF = {
  'one type written twice': 'Similar types',
  'one decision in many places': 'Repeated condition',
  'values without a type': 'Values passed together',
  'one step taken by hand everywhere': 'Repeated step',
  'one directory kept twice': 'Similar folders',
  'written more than once': 'Duplicate code',
};
const noteLabel = n => `${LABELS_OF[n.kind] || n.kind} · ${n.name}`;

function list(items, key, row) {
  const upTo = all[key] ? items.length : FEW[key];
  const chosen = key === 'notes' ? state.note : state.concept;
  const out = items.slice(0, upTo).map((item, i) => row(item, i));
  if (chosen >= upTo) out.push(row(items[chosen], chosen));
  if (items.length > FEW[key]) out.push(el('li', null, el('button', { class: 'more', 'data-key': 'all ' + key, onclick: () => { all[key] = !all[key]; renderPanel(); } },
    all[key] ? 'Show fewer' : 'Show all ' + items.length)));
  return out;
}

const spread = c => new Set(c.places.map(p => topOf(p[0]))).size;

function renderPanel() {
  renderNotes();
  renderConcepts();
  renderDetail();
}

function renderNotes() {
  const rows = list(notes, 'notes', (n, i) => el('li', null, ...hinted(el('button',
    { class: 'row', 'data-key': 'note ' + i, 'aria-pressed': state.note === i, onclick: () => chooseNote(state.note === i ? -1 : i) }, noteLabel(n)), n.says)));
  const open = state.note >= 0 || state.lens === 'outside';
  $('#notes').replaceChildren(notes.length
    ? fold('notes ' + state.lens, `Findings (${notes.length})`, open, el('ol', null, ...rows))
    : term('none', 'No findings', 'Nothing was found. That does not mean all is well.'));
}

function renderConcepts() {
  const box = $('#concepts');
  if (!concepts.length) return box.replaceChildren(el('p', { class: 'none' }, 'No common names'));
  const rows = list(concepts, 'concepts', (c, i) => el('li', null, el('button',
    { class: 'row', 'data-key': 'concept ' + i, 'aria-pressed': state.concept === i, onclick: () => chooseConcept(state.concept === i ? -1 : i) },
    `${c.name} · ${plural(spread(c), 'folder')}`)));
  box.replaceChildren(fold('concepts', `Common names (${concepts.length})`, state.concept >= 0,
    el('p', { class: 'dim' }, 'Words that many definitions are named after.'), el('ul', null, ...rows)));
}

// What every mark on the map means, for the way it is drawn now: only what is
// there, each with its sentence.
function renderLegend() {
  const cells = isComb(state.as), twin = state.lens === 'copies', lens = LENSES[state.lens];
  const some = nodes.some((_, i) => isWhole(i) && tint(i));
  const paint = {
    outside: [['touch', 'Orange: I/O', 'Uses files, network, databases, programs or the browser itself.', 'Often easier to test when kept in outer code.']],
    changes: [['changes', 'Stronger: more edits', 'Compared with the other files here.', 'Plain means hardly ever. Commits over 100 files are left out.']],
    heat: [['heat', 'Stronger: more callers', 'It probably runs more often. An estimate.', 'Calls made by libraries or frameworks are not seen.']],
    runs: [['runs', 'Stronger: run more', 'Counted in the tests.', 'Plain: never ran, or not in the report.']],
    tests: [...(report ? ['bare'] : []), 'pin', 'guard', 'outer'].map(k => [k, ...ADVICE[k]]).concat([['box', 'Plain: low priority', 'Few callers and few edits.']]),
    copies: [['copies', 'Stronger: more duplicated', 'Share of its lines also written elsewhere.', 'Same except values, or same name and nearly same. Short functions are left out.']],
    session: [['session', 'Gold: changed', 'Changed this session, or holds such a file.']],
  }[state.lens];
  const shown = some ? paint : [];
  const pointing = [['out', 'Blue: uses', 'What the thing you point at uses.'], ['in', 'Green: used by', 'What uses the thing you point at.']];
  const circle = back.length ? ['back', 'Dashed: circular', 'These use each other, directly or through others.', null] : null;
  const rows = state.as === 'tree' ? [
    ['spot plain', 'Dot: size in lines', 'A folder, file or definition.', 'Click a dot to open it.'],
    ['use', 'Thick: main use', 'The left item uses the right one.', 'Each item hangs under its heaviest user.'],
    ['faded grey', 'Thin: another use', 'A use beyond the main one.'],
    tree.plot?.back ? ['back', 'Dashed: circular', 'Uses something that already leads back to it.'] : null,
    ...shown,
    ...pointing,
  ] : state.as === 'time' ? [
    ['band', 'Band: folder', 'Its height is its lines at that date.', 'Click a band to open it.'],
    ['touch', 'Orange: I/O files', 'Share of the folder in files with I/O.'],
    ...(river.plot?.loops ? [
      ['back', 'Dashed arc: circle begins', 'From here the two folders use each other.', 'Neither can then be changed or tested fully alone.'],
      ['faded', 'Pale arc: older circle', 'It existed when the picture starts.'],
      ['over', 'Dotted arc: circle ends', 'One folder no longer uses the other.'],
      ['spot', 'Dot, ring: inside band', 'The same, within one band.', 'Dot: it begins. Ring: it ends.']] : []),
  ] : [
    cells ? ['cell', `Cell: about ${Math.round(comb?.each || 0)} lines`, 'Longer files have more cells.']
      : ['box', 'Box: size in lines', 'A folder, file or definition.'],
    cells ? ['gap', 'Gap: folder edge', 'Wider gaps separate folders further apart.'] : null,
    ['mid', 'Middle: used more deeply', 'Outer items use inner ones, circular links aside.', 'The edge holds what nothing beside it uses.'],
    ...shown,
    twin ? ['copies thin', 'Line: shared code', 'Thicker means more shared lines.'] : circle,
    cells || twin ? null : ['use', 'Grey: most links', 'Thicker means more links.', 'Only the most frequent are drawn.'],
    ...(twin ? [] : pointing),
    state.concept >= 0 ? ['concept', 'Purple: chosen name', 'Where the chosen name is found.'] : null,
    state.note >= 0 ? ['note', 'Yellow: chosen finding', 'The places the chosen finding is about.'] : null,
  ];
  if (wholeView(state.as)) return;
  const by = state.as === 'time' ? null : lens;
  $('#legend ul').replaceChildren(
    ...[[MAPS.find(m => m.id === state.as).name, VIEW_SAYS[state.as]], by ? [by.name, by.says] : null].filter(Boolean).map(([name, says]) => el('li', null, term('legend ' + name, name, says))),
    ...rows.filter(Boolean).map(([mark, name, says, more]) => {
      const t = term('legend ' + name, name, says, more ? [el('p', null, more)] : [], 'mark ' + mark);
      // The circle's row opens the list of them.
      if (mark === 'back' && state.as !== 'tree' && state.as !== 'time') t.firstChild.addEventListener('click', () => {
        unfolded.set(back.length ? 'rounds' : 'circles', true);
        if (state.lens !== 'outside') colour('outside'); else renderShape();
        $('#side').scrollTop = 0;
      });
      return el('li', null, t);
    }));
}
const VIEW_SAYS = { boxes: 'Folders and files, sized by lines.', honeycomb: 'The same map, drawn as cells.', fractal: 'Every part is its own comb, with its I/O on its rim.', tree: 'Which items use which, left to right.', time: 'How folders and circles changed.' };

// What each list is, in a sentence, and what a click adds.
const LISTS = {
  'Most edited': ['How often each file was edited.'],
  'Longest unedited': ['No commit has changed them for longest.'],
  'Most callers': ['Direct and indirect callers, read from the code.', 'Calls made by libraries or frameworks are not seen.'],
  'Share most': ['The most code written in both.'],
  'Most copies': ['The same function written again and again.'],
  'Run most': ['How often the tests ran it.'],
  'Never run, many callers': ['Much calls it, and no test runs it.'],
  Untested: ['Tests run under half its functions.', 'Also has many callers or many edits.'],
  'Unit + interface': ['Many callers and many edits.', 'Riskiest code. Test its interface, then its parts.'],
  'Unit tests': ['Many callers, few edits.', 'Unit tests pay off here and last.'],
  'Integration tests': ['Many edits, few callers.', 'Test from outside, so tests survive rewrites.'],
};

// The colour's own lists: the first open, the rest closed.
function renderPlaces(few = 5) {
  const box = $('#places'), groups = state.as === 'time' || wholeView(state.as) ? [] : telling().filter(g => g[1].length);
  box.hidden = !groups.length;
  const rows = (name, items) => el('ul', null, ...items.slice(0, few).map(([i, says]) => placeButton(i, says, name === 'Most copies' && !copyOf.get(i)?.same ? 'The copies are no longer identical.' : '')));
  const head = (name, first) => {
    const [says, more] = LISTS[name] || [];
    const detail = more ? [el('p', null, more)] : [];
    if (name === 'Run most' && report) detail.push(el('p', null, `From a report on ${plural(report.files, 'file')}.`),
      el('p', null, report.stale ? `${plural(report.stale, 'file')} changed since and are left out.` : ''), el('p', null, 'Tests run most may differ from what users do.'));
    return term('list ' + name, first, says, detail);
  };
  box.replaceChildren(
    state.lens === 'copies' && groups.length ? term('duplicated', `${shareDoubled(0) < .01 ? 'Under 1' : Math.round(100 * shareDoubled(0))}% duplicated`, `${plural(doubled[0], 'line')} appear in more than one file.`,
      [el('p', null, 'Some may be on purpose. Open both. Short functions are not compared.')], 'figure') : '',
    ...groups.flatMap(([name, items], k) => (k ? [fold('rows ' + name, `${name} (${Math.min(items.length, few)})`, false, head(name, 'What this is'), rows(name, items))]
      : [el('h2', null, head(name, name)), rows(name, items)])),
    state.lens === 'tests' && groups.length ? term('rule', 'Rule of thumb', 'Not a measured result.', [el('p', null, '"Many" means the top third of files. Edits come from git.')]) : '');
  // Over the limit: shorter rows.
  if (few > 3 && !box.hidden && wordsAtRest() > 60) renderPlaces(3);
}

// Words the panel shows without anything opened or pointed at.
const wordsAtRest = () => $('#side').innerText.split(/\s+/).filter(w => /[\p{L}\p{N}]/u.test(w)).length;

function renderShape() {
  const box = $('#lean');
  box.hidden = !links.length || state.as === 'time' || (state.lens !== 'outside' && !wholeView(state.as));
  if (box.hidden) return;
  const most = sketch.parts.filter(p => p.usedBy.length > 1).sort((a, b) => b.usedBy.length - a.usedBy.length || a.i - b.i);
  box.replaceChildren(
    most.length ? term('rests', el('span', null, 'Rests on ', el('b', null, most[0].name)), `Used by ${most[0].usedBy.length} of ${sketch.parts.length} parts, more than any other.`,
      [el('ul', null, ...most.slice(0, 6).map(p => el('li', null, el('button', { class: 'place', 'data-key': 'rests ' + p.path, onclick: () => (wholeView(state.as) ? pickPart(p.i) : placeOf(p.i) > 0 && goTo(placeOf(p.i))) }, el('span', null, p.name), el('span', null, `used by ${p.usedBy.length}`)))))], 'figure') : '',
    ...circles((from, to) => {
      if (wholeView(state.as)) return;
      const a = lean.parts[from].at, b = lean.parts[to].at;
      if (!valid(a) || !valid(b) || !isUnfolded('pair ' + lean.parts[from].name + ' ' + lean.parts[to].name)) return;
      state.concept = state.note = -1;
      state.focus = common(a, b);
      state.sel = -1;
      flyTo(state.focus);
      update(true);
    }),
    ...innerCircles(),
    term('free', `${Math.round(100 * lean.free / (lean.lines || 1))}% reaches no I/O`, 'Lines in files with no I/O, direct or indirect.',
      [el('p', null, 'Found from library names. Unknown libraries are missed. Naming an interface does not count as using what implements it.')], 'figure'));
}

const placeButton = (i, extra, hint) => el('li', null, ...hinted(el('button', { class: 'place', 'data-key': 'place ' + i + ' ' + (extra || ''), onclick: () => goTo(i) },
  el('span', null, nodes[i].name, el('small', null, pathOf(parent[i]))), el('span', null, extra || '')), hint || (where(i) ? 'In ' + pathOf(parent[i]) + '.' : '')));

// The part of the overviews that is exactly this folder or file.
const partHolding = i => (i > 0 ? lean.parts.findIndex(p => p.at === i) : -1);
// What is known of one block, for the detail.
function about(i) {
  const { kind, uses, used } = facts(i), c = state.lens === 'copies' ? copyOf.get(i) : null;
  return [el('p', null, kind),
    el('p', null, `uses ${uses.total.toLocaleString('en')} · used by ${used.total.toLocaleString('en')}`),
    told(i) ? el('p', null, told(i)) : '',
    c ? el('div', null, el('p', null, c.same ? 'Identical except values' : 'Nearly identical'), el('ul', { class: 'paths' }, ...c.at.filter(j => j !== i).map(j => el('li', null, pathOf(fileOf(j)))))) : '',
    state.lens === 'heat' && led[i] === 0 ? el('p', null, 'Framework calls are not seen.') : '',
    circling.has(i) ? term('circling', 'Part of a circle', `This ${kindName(i)} and others use each other, directly or through others.`) : '',
    partHolding(i) >= 0 ? partLists(partHolding(i)) : '',
    el('dl', null, ...[['Used by', used], ['Uses', uses]].filter(([, side]) => side.total).flatMap(([label, side]) =>
      [el('dt', null, partHolding(i) >= 0 ? `${label}, by name` : label), el('dd', null, el('ul', null, ...side.most.map(([j, n]) => placeButton(j, '×' + n))))]))];
}

function renderDetail() {
  const box = $('#detail');
  const chosen = state.note >= 0 || state.concept >= 0 || state.sel > 0;
  // A tap on a folder goes into it; what it is stays one tap away.
  box.hidden = !chosen && !(state.focus > 0 && state.as !== 'time') && state.part < 0;
  if (box.hidden) return box.replaceChildren();
  if (wholeView(state.as)) {
    if (state.part < 0) { box.hidden = true; return box.replaceChildren(); }
    return box.replaceChildren(el('button', { class: 'close', 'aria-label': 'Close', onclick: () => out() }, '×'), el('h3', null, sketch.parts[state.part].name), ...aboutPart(state.part));
  }
  if (!chosen) return box.replaceChildren(fold('about ' + state.focus, `About ${nodes[state.focus].name}`, true, ...about(state.focus)));
  const close = el('button', { class: 'close', 'aria-label': 'Close', onclick: () => out() }, '×');
  if (state.sel > 0) {
    // What is chosen on the map, for those who cannot hover.
    box.replaceChildren(close, el('h3', null, nodes[state.sel].name), ...about(state.sel));
  } else if (state.note >= 0) {
    const n = notes[state.note];
    box.replaceChildren(close, el('h3', null, noteLabel(n)), el('p', null, n.says), el('dl', null,
      el('dt', null, 'Why'), el('dd', null, n.why),
      el('dt', null, 'Try'), el('dd', null, n.try),
      el('dt', null, plural(n.at.length, 'place'))),
      el('ul', null, ...n.at.slice(0, 12).map(i => placeButton(i))));
  } else {
    const c = concepts[state.concept];
    const homed = valid(c.home);
    box.replaceChildren(close, el('h3', null, c.name), el('p', null, homed ? c.says : 'No type has this name.'),
      el('p', null, `${plural(c.total, 'time')}, in ${spread(c)} of ${kids[0].length} top folders.`),
      el('ul', null, ...(homed ? [placeButton(c.home, 'type', 'The type with this name.')] : []),
        ...c.places.slice().sort((a, b) => b[1] - a[1]).slice(0, 8).map(([i, n]) => placeButton(i, '×' + n))));
  }
}

function renderCrumbs() {
  const nav = $('#crumbs');
  if (wholeView(state.as)) return nav.replaceChildren(el('button', { onclick: () => state.part >= 0 && pickPart(-1) }, data.name || nodes[0].name));
  if (state.as === 'time') {
    const steps = river.at ? river.at.split('/') : [];
    nav.replaceChildren(el('button', { onclick: () => riverTo('') }, data.name || nodes[0].name), ...steps.flatMap((s, k) =>
      [el('i', null, '›'), el('button', { onclick: () => riverTo(steps.slice(0, k + 1).join('/')) }, s)]));
    return;
  }
  const trail = chain(state.focus).flatMap((i, k) => [
    k ? el('i', null, '›') : null,
    el('button', { onclick: () => goTo(i) }, i ? nodes[i].name : data.name || nodes[0].name),
  ]).filter(Boolean);
  nav.replaceChildren(...trail);
  nav.scrollLeft = nav.scrollWidth;
}

// The day it was where the commit was made, whatever the reader's time zone.
const day = at => { const d = new Date(/^\d{4}-\d\d-\d\dT/.test(at) ? at.slice(0, 10) : at); return isNaN(d) ? String(at) : d.toLocaleDateString('en', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }); };

// The names the analysis gives its numbers, and what a reader calls them.
const METRICS = {
  Lines: ['Lines'],
  Directories: ['Folders'],
  'Each linked to': ['Links per folder', 'Average other folders each one uses or serves.'],
  'Lines each needs': ['Borrowed lines', 'Average lines of definitions a folder uses from elsewhere.'],
  'Folder loops': ['Two-way folder pairs', 'Sibling folders that use each other directly.', 'Longer circles are not counted here.'],
  'Folders free of outside %': ['Folders without I/O %', 'No file in them does I/O itself.'],
};
const metric = (key, name) => {
  const [label, says, more] = METRICS[name] || [name];
  return says ? term(key, label, says, more ? [el('p', null, more)] : []) : el('span', null, label);
};
// A change that got worse, as the page is told it.
const worseItem = w => el('li', null, w.says, el('small', null, w.at));

// One small line per quality, each on its own scale.
function renderTime() {
  const box = $('#time');
  box.hidden = past.length < 2 || state.as !== 'time';
  if (box.hidden) return;
  const when = el('div', { id: 'when' }), added = el('ul', { id: 'added' });
  const newUses = el('span'), end = past.length - 1;
  let shown = end;
  const rows = past[0].facts.map(([name], q) => {
    const series = past.map(h => h.facts[q][1]), label = (METRICS[name] || [name])[0];
    const spark = el('canvas', { role: 'slider', tabindex: 0, 'aria-label': label, 'aria-valuemin': 0, 'aria-valuemax': end });
    const value = el('b');
    return { marks: q >= past[0].facts.length - 2, series, lo: Math.min(...series), hi: Math.max(...series), spark, value, row: el('div', { class: 'spark' }, metric('metric ' + name, name), spark, value) };
  });
  const paint = at => {
    shown = at;
    const ratio = window.devicePixelRatio || 1;
    for (const r of rows) {
      const g = r.spark.getContext('2d');
      r.spark.width = 72 * ratio; r.spark.height = 22 * ratio;
      g.scale(ratio, ratio);
      const x = i => 4 + 64 * i / end, y = v => r.hi === r.lo ? 11 : 19 - 16 * (v - r.lo) / (r.hi - r.lo);
      g.strokeStyle = color.dim; g.lineWidth = 2; g.lineJoin = g.lineCap = 'round';
      g.beginPath();
      r.series.forEach((v, i) => (i ? g.lineTo(x(i), y(v)) : g.moveTo(x(i), y(v))));
      g.stroke();
      if (r.marks) past.forEach((h, i) => { if (h.worsened) { g.fillStyle = color.text; g.beginPath(); g.arc(x(i), y(r.series[i]), 2.5, 0, 7); g.fill(); } });
      g.fillStyle = color.text;
      g.beginPath(); g.arc(x(at), y(r.series[at]), 3, 0, 7); g.fill();
      r.value.textContent = r.series[at].toLocaleString('en');
      r.spark.setAttribute('aria-valuenow', at);
      r.spark.setAttribute('aria-valuetext', `${day(past[at].at)}: ${r.series[at]}`);
    }
    const h = past[at];
    when.textContent = [day(h.at), h.commit].filter(Boolean).join(' · ');
    newUses.textContent = plural(h.news, 'new folder use');
    const worse = (h.worse || []).map(worseItem);
    if (h.worsened > worse.length) worse.push(el('li', null, `+${h.worsened - worse.length} more`));
    added.replaceChildren(...worse, ...h.new.map(([a, b]) => el('li', null, `${a} → ${b}`)));
  };
  for (const r of rows) {
    const to = e => paint(Math.max(0, Math.min(end, Math.round((e.offsetX - 4) / 64 * end))));
    r.spark.addEventListener('pointermove', to);
    r.spark.addEventListener('pointerdown', to);
    r.spark.addEventListener('keydown', e => {
      const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
      if (by) { e.preventDefault(); e.stopPropagation(); paint(Math.max(0, Math.min(end, shown + by))); }
    });
  }
  const worsened = past.reduce((n, h) => n + (h.worsened || 0), 0);
  const hint = worsened ? term('worsened', plural(worsened, 'new circle or I/O', 'new circles or I/O'), 'Select a dot to see them.',
    [el('ul', null, ...past.flatMap(h => (h.worse || []).map(worseItem)))]) : '';
  box.lastElementChild.replaceChildren(...rows.map(r => r.row), hint, when, fold('added', newUses, false, added));
  paint(end);
}

// What a node is and whom it deals with, counted across its whole inside.
function facts(i) {
  const uses = new Map(), used = new Map();
  for (const [a, b, n] of links) {
    const from = within(a, i), to = within(b, i);
    if (from && !to) uses.set(b, (uses.get(b) || 0) + n);
    if (to && !from) used.set(a, (used.get(a) || 0) + n);
  }
  const side = m => ({ total: [...m.values()].reduce((s, n) => s + n, 0), most: [...m].sort((a, b) => b[1] - a[1]).slice(0, 6) });
  const holds = kids[i].length ? ` · ${plural(kids[i].length, 'item')}` : '';
  return {
    kind: `${kindName(i)}${nodes[i].open ? ' · public' : ''} · ${plural(Math.round(loc[i]), 'line')}${holds}`,
    uses: side(uses), used: side(used),
  };
}

// Search over names and concepts.
const lowered = nodes.map(n => n.name.toLowerCase());
let hits = [], cursor = 0;
function search(text) {
  const q = text.trim().toLowerCase();
  hits = [];
  if (q) {
    concepts.forEach((c, i) => { if (c.name.toLowerCase().includes(q) && hits.length < 5) hits.push({ concept: i, label: c.name, note: 'common name' }); });
    const found = [];
    for (let i = 1; i < N; i++) {
      const at = lowered[i].indexOf(q);
      // Exact names first, then those that start with the text, then the rest.
      if (at >= 0) found.push([lowered[i] === q ? 0 : at === 0 ? 1 : 2, depth[i], i]);
    }
    found.sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]);
    for (const [, , i] of found.slice(0, 20)) hits.push({ node: i, label: nodes[i].name, note: kindName(i) + (where(i) ? ' in ' + where(i) : '') });
  }
  cursor = 0;
  renderHits(q);
}
function renderHits(q) {
  const ul = $('#hits');
  ul.hidden = !q;
  ul.replaceChildren(...hits.map((h, k) => el('li', { role: 'option', 'aria-selected': k === cursor, onclick: () => take(k) },
    el('b', null, h.label), el('span', null, h.note))));
  if (q && !hits.length) ul.append(el('li', null, el('span', null, 'No match')));
  ul.children[cursor]?.scrollIntoView({ block: 'nearest' });
}
function take(k) {
  const h = hits[k];
  if (!h) return;
  $('#q').value = '';
  search('');
  canvas.focus();
  if (h.concept !== undefined) chooseConcept(h.concept); else goTo(h.node);
}
