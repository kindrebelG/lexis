// What the person does, and the address that remembers it.

function address() {
  const p = [];
  if (state.as !== firstView) p.push('view=' + state.as);
  if (state.lens !== 'outside') p.push('colour=' + state.lens);
  if (state.as === 'time' && river.at) p.push('folder=' + encodeURIComponent(river.at));
  if (state.focus) p.push('at=' + paths[state.focus]);
  if (state.sel > 0) p.push('sel=' + paths[state.sel]);
  if (state.concept >= 0) p.push('concept=' + encodeURIComponent(concepts[state.concept].name));
  if (state.note >= 0) p.push('note=' + encodeURIComponent(noteKey(notes[state.note])));
  return '#' + p.join('&');
}
const noteKey = n => n.kind + ':' + (n.at.length ? paths[n.at[0]] : n.says);

// A step the person chose is a new entry, so Back undoes it.
function remember(step) {
  const next = address();
  if (next === (location.hash || '#')) return;
  try { window.history[step ? 'pushState' : 'replaceState'](null, '', next); } catch { /* opened where history is closed */ }
}

function recall() {
  // Values stay encoded until used: a path's own slashes separate its parts.
  const p = Object.fromEntries(location.hash.slice(1).split('&').filter(Boolean).map(s => {
    const k = s.indexOf('=');
    return [s.slice(0, k), s.slice(k + 1)];
  }));
  const decode = s => { try { return decodeURIComponent(s); } catch { return s; } };
  state.as = viewThere(p.view) ? p.view : firstView;
  state.lens = lensThere(p.colour) ? p.colour : 'outside';
  river.at = decode(p.folder || '');
  state.focus = byPath.get(p.at || '') ?? 0;
  state.sel = p.sel ? byPath.get(p.sel) ?? -1 : -1;
  state.concept = p.concept ? concepts.findIndex(c => c.name === decode(p.concept)) : -1;
  state.note = p.note && state.concept < 0 ? notes.findIndex(n => noteKey(n) === decode(p.note)) : -1;
  state.part = wholeView(state.as) ? partHere() : -1;
  state.hover = -1;
  setMarks();
}

function update(step) {
  const at = document.activeElement?.dataset?.key;
  setMarks();
  remember(step);
  renderCrumbs();
  renderPanel();
  renderLegend();
  redraw();
  // What had the focus keeps it when the panel is drawn anew.
  if (at) document.querySelector(`[data-key="${CSS.escape(at)}"]`)?.focus({ preventScroll: true });
}

function say(text) { $('#live').textContent = text; }

// Go to a node: into it if it holds things, else to what holds it, with it chosen.
function goTo(i) {
  // An overview has no inside: what was asked for is shown on the map.
  if (wholeView(state.as)) { state.as = firstView; state.part = -1; turn(); }
  const into = kids[i].length ? i : parent[i];
  state.focus = into;
  state.sel = kids[i].length ? -1 : i;
  state.hover = -1;
  tip.hidden = true;
  flyTo(into);
  update(true);
  say(i ? kindName(i) + ' ' + nodes[i].name : data.name);
}

function out() {
  tip.hidden = true;
  if (state.part >= 0) return pickPart(-1);
  if (state.sel > 0) { state.sel = -1; update(true); }
  else if (state.concept >= 0 || state.note >= 0) { state.concept = state.note = -1; update(true); }
  else if (state.focus) goTo(parent[state.focus]);
}

function chooseConcept(i) {
  if (i >= 0 && wholeView(state.as)) { state.as = firstView; state.part = -1; turn(); }
  state.concept = i;
  state.note = state.sel = -1;
  if (i >= 0) { state.focus = 0; flyTo(0); }
  $('#side').scrollTop = 0;
  update(true);
}

function chooseNote(i) {
  if (i >= 0 && wholeView(state.as)) { state.as = firstView; state.part = -1; turn(); }
  state.note = i;
  state.concept = state.sel = -1;
  if (i >= 0 && notes[i].at.length) {
    const at = notes[i].at;
    let meet = at.reduce(common);
    // One place is shown inside what holds it, so it has surroundings.
    if (at.length === 1 || !kids[meet].length) meet = Math.max(0, parent[meet]);
    state.focus = meet;
    flyTo(meet);
  }
  $('#side').scrollTop = 0;
  update(true);
}

function hover(px, py) {
  const i = hit(px, py);
  const next = i > 0 ? i : -1;
  canvas.style.cursor = next > 0 ? 'pointer' : 'default';
  if (next !== state.hover || tip.hidden) {
    state.hover = next;
    redraw();
    if (next < 0) { tip.hidden = true; return; }
    describe(next);
  }
  if (next < 0) return;
  tip.hidden = false;
  const w = tip.offsetWidth, h = tip.offsetHeight;
  tip.style.left = Math.max(4, px + 14 + w > view.w ? px - w - 14 : px + 14) + 'px';
  tip.style.top = Math.max(4, py + 16 + h > view.h ? py - h - 12 : py + 16) + 'px';
}

function describe(next) {
  const { kind, uses, used } = facts(next);
  const found = state.concept >= 0 && marks[next] ? `${concepts[state.concept].name}: ${plural(marks[next], 'time')}` : '';
  const circle = state.lens === 'outside' && circling.has(next) ? 'Part of a circle' : '';
  tip.replaceChildren(el('b', null, nodes[next].name),
    el('div', null, el('span', null, kind)),
    el('div', null, el('span', null, `uses ${uses.total.toLocaleString('en')} · used by ${used.total.toLocaleString('en')}`)),
    told(next) || circle ? el('div', null, el('span', null, told(next) || circle)) : '',
    found ? el('div', null, found) : '');
}

// Free zoom and pan. The focus follows what fills the view.
function zoom(px, py, by) {
  const least = frame(0, fit()).w * .8, most = frame(state.focus, fit()).w * 40;
  by = Math.max(least / camera.w, Math.min(by, Math.max(1, most / camera.w)));
  camera = { x: px - (px - camera.x) * by, y: py - (py - camera.y) * by, w: camera.w * by, h: camera.h * by };
  flight = null;
}
let settling = 0;
function moved() {
  tip.hidden = true;
  state.hover = -1;
  redraw();
  clearTimeout(settling);
  settling = setTimeout(() => {
    project(camera);
    const at = under();
    if (at !== state.focus) { state.focus = at; state.sel = -1; update(false); }
  }, 120);
}

const pointers = new Map();
let travelled = 0;
const local = e => { const r = canvas.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
canvas.addEventListener('pointerdown', e => {
  canvas.setPointerCapture(e.pointerId);
  pointers.set(e.pointerId, local(e));
  if (pointers.size === 1) travelled = 0;
});
canvas.addEventListener('pointermove', e => {
  const now = local(e), before = pointers.get(e.pointerId);
  if (!before) { if (e.pointerType === 'mouse' && !flight) hover(...now); return; }
  const other = [...pointers].find(([id]) => id !== e.pointerId)?.[1];
  pointers.set(e.pointerId, now);
  if (other) {
    const span = p => Math.hypot(p[0] - other[0], p[1] - other[1]) || 1;
    zoom((now[0] + other[0]) / 2, (now[1] + other[1]) / 2, span(now) / span(before));
    travelled += 20;
  }
  travelled += Math.hypot(now[0] - before[0], now[1] - before[1]);
  if (travelled > 5) {
    camera.x += (now[0] - before[0]) / pointers.size;
    camera.y += (now[1] - before[1]) / pointers.size;
    flight = null;
    moved();
  }
});
const lift = e => pointers.delete(e.pointerId);
canvas.addEventListener('pointercancel', lift);
canvas.addEventListener('pointerup', e => {
  lift(e);
  if (travelled > 5 || pointers.size || e.button) return;
  const i = hit(...local(e));
  if (i <= 0) return out();
  if (kids[i].length) return goTo(i);
  state.sel = state.sel === i ? -1 : i;
  state.hover = -1;
  tip.hidden = true;
  update(true);
});
canvas.addEventListener('pointerleave', () => { state.hover = -1; tip.hidden = true; redraw(); });
canvas.addEventListener('wheel', e => {
  e.preventDefault();
  const step = e.deltaMode === 1 ? e.deltaY * 16 : e.deltaY;
  zoom(...local(e), Math.exp(-step * (e.ctrlKey ? .01 : .0016)));
  moved();
}, { passive: false });

// Arrows choose the nearest block in that direction among those side by side.
function step(dx, dy) {
  const at = state.sel > 0 ? state.sel : -1;
  const among = at > 0 ? kids[parent[at]] : kids[state.focus];
  let best = -1, score = Infinity;
  if (at < 0) best = among[0] ?? -1;
  else for (const i of among) {
    const x = middle(i)[0] - middle(at)[0], y = middle(i)[1] - middle(at)[1];
    const ahead = x * dx + y * dy;
    const s = ahead + 3 * Math.abs(x * dy - y * dx);
    if (i !== at && ahead > 1 && s < score) { best = i; score = s; }
  }
  if (best < 0) return;
  state.sel = best;
  state.hover = -1;
  tip.hidden = true;
  update(false);
  say(kindName(best) + ' ' + nodes[best].name);
  // The same words as under the pointer, at what is selected.
  describe(best);
  const [x, y] = middle(best);
  tip.hidden = false;
  tip.style.left = Math.max(4, Math.min(x + 14, view.w - tip.offsetWidth - 4)) + 'px';
  tip.style.top = Math.max(4, Math.min(y + 16, view.h - tip.offsetHeight - 4)) + 'px';
}

const input = $('#q');
input.addEventListener('input', () => search(input.value));
input.addEventListener('blur', () => setTimeout(() => { $('#hits').hidden = true; }, 200));
input.addEventListener('focus', () => search(input.value));
document.addEventListener('keydown', e => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  if (e.target === input) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      cursor = (cursor + (e.key === 'ArrowDown' ? 1 : hits.length - 1)) % Math.max(1, hits.length);
      renderHits(input.value.trim());
    } else if (e.key === 'Enter') take(cursor);
    else if (e.key === 'Escape') { input.value = ''; search(''); input.blur(); canvas.focus(); }
    return;
  }
  if (e.key === '/') { e.preventDefault(); input.focus(); return; }
  if (e.key === 'Escape' || e.key === 'Backspace') { e.preventDefault(); out(); return; }
  if (e.target !== canvas && e.target !== document.body) return;
  const arrows = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
  if (arrows[e.key]) { e.preventDefault(); step(...arrows[e.key]); }
  else if (e.key === 'Enter' && state.sel > 0 && kids[state.sel].length) { e.preventDefault(); goTo(state.sel); }
});

// The same place and choice, drawn the other way.
function look(as) {
  if (as === state.as) return;
  if (as === 'time') river.at = realPath(state.focus);
  state.part = wholeView(as) ? partHere() : -1;
  state.as = as;
  state.hover = -1;
  tip.hidden = true;
  turn();
  update(true);
}
function turn() {
  for (const b of document.querySelectorAll('#as button')) b.setAttribute('aria-pressed', b.value === state.as);
  $('#as [aria-pressed=true]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  const whole = !!wholeView(state.as);
  for (const b of document.querySelectorAll('#lens button')) b.setAttribute('aria-pressed', b.value === state.lens);
  const time = state.as === 'time';
  canvas.toggleAttribute('hidden', time || whole || state.as === 'tree');
  $('#drawing').toggleAttribute('hidden', !whole);
  $('#legend').hidden = whole;
  $('#tree').toggleAttribute('hidden', state.as !== 'tree');
  $('#shape').hidden = state.as !== 'tree';
  tree.key = '';
  $('#river').toggleAttribute('hidden', !time);
  $('#lens').hidden = time || whole;
  $('#notes').hidden = $('#concepts').hidden = time;
  rolled.key = own.key = null;
  resize();
  renderPanel();
  renderShape();
  renderTime();
  drawRiver();
  renderPlaces();
  renderLegend();
}
function colour(by) {
  state.lens = by;
  turn();
  update(true);
}
$('#lens').append(...Object.keys(LENSES).filter(lensThere).flatMap(k => hinted(el('button', { value: k, onclick: () => colour(k) }, LENSES[k].name), LENSES[k].says)));
renderViews();

function restore() {
  recall();
  turn();
  flyTo(state.focus);
  renderCrumbs();
  renderPanel();
  redraw();
}
window.addEventListener('popstate', restore);

document.title = 'lexis · ' + (data.name || 'repository');
$('#meta').textContent = [day(data.at), data.commit].filter(Boolean).join(' · ');
readTheme();
recall();
new ResizeObserver(resize).observe($('#stage'));
resize();
renderCrumbs();
renderPanel();
renderTime();
renderSession();
turn();
window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => { drawSmall(); readTheme(); tree.key = ''; renderTime(); drawRiver(); redraw(); });
// Lets a test drive the page and time a frame.
window.lexis = { state, river, tree, colour, riverTo, look, goTo, flyTo, chooseConcept, chooseNote, draw, frameMs: () => lastFrameMs, box: i => [X[i], Y[i], W[i], H[i]] };
