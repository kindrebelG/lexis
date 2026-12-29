// Who uses whom, from left to right. Everything hangs on the one that uses it
// most; every further use is drawn across. Few of those, and it is a tree; many,
// and it is a web.
const MOST = 44;
const tree = { key: '', plot: null };

// What the tree is made of below `at`: folders, opened from the largest on, and
// the files that lie loose in an opened one taken together.
function limbs(at) {
  if (at === 0 && lean.parts.length > 1) {
    const files = lean.parts.map(() => []);
    nodes.forEach((n, i) => { if (n.kind === 'file' && partOf[i] >= 0) files[partOf[i]].push(i); });
    return lean.parts.map((p, k) => ({ go: files[k].length === 1 ? files[k][0] : p.at > 0 ? p.at : -1, all: files[k], name: p.label, part: k, loose: p.at === 0 }));
  }
  const loose = i => kids[i].filter(c => !isFolder(c)), folders = i => kids[i].filter(isFolder);
  if (!isFolder(at) || !folders(at).length) {
    return kids[at].slice().sort((a, b) => size[b] - size[a]).slice(0, MOST).map(i => ({ go: i, all: [i], name: nodes[i].name }));
  }
  const open = i => {
    const files = loose(i), name = i === at ? 'loose files' : realPath(i).slice(at ? realPath(at).length + 1 : 0) + ' files';
    return folders(i).map(c => ({ go: c, all: [c], name: realPath(c).slice(at ? realPath(at).length + 1 : 0) }))
      .concat(files.length > 4 ? [{ go: -1, all: files, name, loose: true }] : files.map(f => ({ go: f, all: [f], name: nodes[f].name })));
  };
  let out = open(at);
  const whole = size[at];
  for (;;) {
    const next = out.filter(l => l.go > 0 && isFolder(l.go) && folders(l.go).length)
      .map(l => ({ l, into: open(l.go) })).filter(x => out.length + x.into.length - 1 <= MOST && (out.length < 4 || size[x.l.go] > whole * .04))
      .sort((x, y) => size[y.l.go] - size[x.l.go])[0];
    if (!next) return out;
    out.splice(out.indexOf(next.l), 1, ...next.into);
  }
}

// Which limb hangs on which, how far down each lies, and what crosses.
function grow(at) {
  const list = limbs(at), n = list.length, of = new Int32Array(N).fill(-1);
  list.forEach((l, k) => l.all.forEach(i => { of[i] = k; }));
  for (let i = 1; i < N; i++) if (of[i] < 0 && parent[i] >= 0) of[i] = of[parent[i]];
  const sums = new Map();
  for (const [a, b, times] of links) {
    const u = of[a], v = of[b];
    if (u >= 0 && v >= 0 && u !== v) sums.set(u * n + v, (sums.get(u * n + v) || 0) + times);
  }
  const uses = [...sums].map(([k, times]) => ({ a: Math.floor(k / n), b: k % n, n: times }));
  const down = list.map(() => []), up = list.map(() => []);
  for (const u of uses) { down[u.a].push(u); up[u.b].push(u); }
  const leads = (from, to) => {
    const seen = new Set([from]), next = [from];
    while (next.length) for (const u of down[next.pop()]) { if (u.b === to) return true; if (!seen.has(u.b)) { seen.add(u.b); next.push(u.b); } }
    return false;
  };
  // An order in which as few uses as can be point back: take who is used by
  // nobody left, put last who uses nobody left, and else who uses most for its use.
  const left = new Set(list.keys()), head = [], rear = [];
  const sum = (us, end) => us.reduce((s, u) => s + (left.has(u[end]) ? u.n : 0), 0);
  while (left.size) {
    const all = [...left];
    const sink = all.find(k => !sum(down[k], 'b')), source = all.find(k => !sum(up[k], 'a'));
    const pick = sink ?? source ?? all.reduce((x, y) => (sum(down[y], 'b') - sum(up[y], 'a') > sum(down[x], 'b') - sum(up[x], 'a') ? y : x));
    left.delete(pick);
    if (sink !== undefined) rear.unshift(pick); else head.push(pick);
  }
  const place = new Int32Array(n);
  head.concat(rear).forEach((k, i) => { place[k] = i; });
  // A folder and what lies inside it may use each other.
  const home = l => (l.go > 0 && isFolder(l.go) ? l.go : parent[l.all[0]]);
  const nested = (p, q) => isFolder(p) && isFolder(q) && p !== q && (within(p, q) || within(q, p));
  // Which files are in a circle was found by the analysis; here only the order
  // is, and only among what one file holds are circles found on the spot.
  const known = new Map(at === 0 && list[0]?.part === 0 ? lean.uses.map(u => [u[0] + '>' + u[1], u]) : []), tight = new Set();
  const fileOver = i => { while (i > 0 && nodes[i].kind !== 'file') i = parent[i]; return i; };
  for (const [a, b] of links) {
    const u = of[a], v = of[b], x = circleOf.get(fileOver(a));
    if (u >= 0 && v >= 0 && u !== v && (fileOver(a) === fileOver(b) || (x !== undefined && x === circleOf.get(fileOver(b))))) tight.add(u * n + v);
  }
  for (const u of uses) {
    const told = known.get(u.a + '>' + u.b);
    u.against = told ? told[3] || (told[6] && place[u.a] > place[u.b] && leads(u.b, u.a)) : place[u.a] > place[u.b] && leads(u.b, u.a);
    u.back = told ? !!(told[3] && told[7]) : u.against && tight.has(u.a * n + u.b) && !nested(home(list[u.a]), home(list[u.b]));
  }
  const depthOf = new Int32Array(n), on = new Int32Array(n).fill(-1);
  // Settled in turns; without the uses that point back there is no circle.
  for (let again = true, turns = 0; again && turns <= n; turns++) {
    again = false;
    for (const u of uses) if (!u.against && depthOf[u.b] <= depthOf[u.a]) { depthOf[u.b] = depthOf[u.a] + 1; again = true; }
  }
  for (const u of uses) {
    if (u.against) continue;
    const best = on[u.b] < 0 ? null : sums.get(on[u.b] * n + u.b);
    if (best === null || u.n > best) on[u.b] = u.a;
  }
  for (const u of uses) u.limb = !u.against && on[u.b] === u.a;
  return { list, uses, depthOf, on, alone: list.map((_, k) => !down[k].length && !up[k].length) };
}

function drawTree() {
  const svg = $('#tree');
  if (state.as !== 'tree' || !view.w) return;
  const key = [state.focus, state.sel, state.lens, state.concept, state.note, view.w, view.h, color.bg].join();
  if (key === tree.key) return;
  tree.key = key;
  const { list, uses, depthOf, on, alone } = grow(state.focus);
  svg.replaceChildren();
  svg.setAttribute('viewBox', `0 0 ${view.w} ${view.h}`);
  const put = (into, tag, attrs, text) => {
    const e = document.createElementNS(SVG, tag);
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    if (text !== undefined) e.textContent = text;
    into.append(e);
    return e;
  };
  const linked = [...list.keys()].filter(k => !alone[k]), single = [...list.keys()].filter(k => alone[k]);
  const under = list.map(() => []);
  for (const k of linked) if (on[k] >= 0) under[on[k]].push(k);
  const weight = list.map(l => l.all.reduce((s, i) => s + size[i], 0));
  const heavy = (a, b) => weight[b] - weight[a] || a - b;
  // Every limb gets a row of its own, what hangs on it right below.
  const rows = [];
  const walk = k => { const c = under[k].sort(heavy), half = c.length >> 1; c.slice(0, half).forEach(walk); rows.push(k); c.slice(half).forEach(walk); };
  linked.filter(k => on[k] < 0).sort(heavy).forEach(walk);
  ctx.font = '11.5px ' + font.sans;
  const room = Math.min(view.w * .3, 240, Math.max(...linked.map(k => measure(list[k].name)), 60));
  const deep = Math.max(1, ...linked.map(k => depthOf[k])), foot = single.length ? 34 : 14;
  const step = (view.h - 24 - foot) / Math.max(1, rows.length), x = list.map((_, k) => 26 + (view.w - 60 - room) * depthOf[k] / deep), y = [];
  rows.forEach((k, r) => { y[k] = 16 + step * (r + .5); });
  const most = Math.max(...weight, 1), radius = k => 3.5 + Math.min(12, step * .55) * Math.sqrt(weight[k] / most);
  const lines = put(svg, 'g', {}), dots = put(svg, 'g', {});
  const strong = Math.max(1, ...uses.map(u => u.n));
  const drawn = uses.slice().sort((p, q) => p.limb - q.limb || p.back - q.back).map(u => {
    const ax = x[u.a], bx = x[u.b], mid = u.against ? -40 : (bx - ax) * .5;
    const d = u.against ? `M${ax},${y[u.a]}C${ax + mid},${y[u.a]} ${bx + mid - 20},${y[u.b]} ${bx},${y[u.b]}` : `M${ax},${y[u.a]}C${ax + mid},${y[u.a]} ${bx - mid},${y[u.b]} ${bx},${y[u.b]}`;
    const e = put(lines, 'path', { d, class: 'use ' + (u.back ? 'back' : u.limb ? 'limb' : 'cross') });
    e.style.strokeWidth = (u.limb ? 1.4 : .7) + 2.6 * Math.sqrt(u.n / strong);
    return { u, e };
  });
  const point = k => {
    svg.classList.toggle('pointed', k >= 0);
    for (const { u, e } of drawn) { e.classList.toggle('out', u.a === k); e.classList.toggle('in', u.b === k); }
  };
  const fillOf = l => {
    // Several files take the colour of the one that shows it most.
    const wash = l.all.map(tint).filter(Boolean).sort((p, q) => q[1] - p[1])[0];
    return wash ? `color-mix(in srgb, var(--${wash[0]}) ${Math.round(Math.min(1, wash[1] * 1.5) * 100)}%, var(--band1))` : 'var(--band1)';
  };
  ctx.font = '11.5px ' + font.sans;
  const chosen = state.sel > 0 ? list.findIndex(l => l.all.includes(state.sel)) : -1;
  const lit = l => !marks || l.all.some(i => marks[i] > 0);
  const node = (k, px, py, r) => {
    const l = list[k], g = put(dots, 'g', { class: 'limb-end' + (k === chosen ? ' chosen' : '') + (lit(l) ? '' : ' unlit'), tabindex: 0, role: 'button', 'aria-label': l.name });
    const c = put(g, 'circle', { cx: px, cy: py, r });
    c.style.fill = fillOf(l);
    const text = put(g, 'text', { x: px + r + 5, y: py + 4 }, trim(l.name, alone[k] ? 120 : room));
    const act = () => {
      tip.hidden = true;
      if (l.go < 0) return;
      if (kids[l.go].length) goTo(l.go); else { state.sel = state.sel === l.go ? -1 : l.go; update(true); }
    };
    g.addEventListener('click', act);
    g.addEventListener('keydown', e => { if (e.key === 'Enter') act(); });
    g.addEventListener('pointerenter', () => point(k));
    const tell = (px, py) => {
      const to = uses.filter(u => u.a === k).length, from = uses.filter(u => u.b === k).length;
      tip.replaceChildren(el('b', null, l.name), el('div', null, el('span', null, `${plural(l.all.reduce((s, i) => s + loc[i], 0), 'line')} · uses ${plural(to, 'item')} · used by ${from}`)),
        l.go > 0 && told(l.go) ? el('div', null, el('span', null, told(l.go))) : '',
        l.loose ? el('div', null, el('span', null, 'Files directly in this folder.')) : '');
      tip.hidden = false;
      tip.style.left = Math.max(4, Math.min(px + 14, view.w - tip.offsetWidth - 4)) + 'px';
      tip.style.top = Math.max(4, Math.min(py + 16, view.h - tip.offsetHeight - 4)) + 'px';
    };
    g.addEventListener('pointermove', e => { const b = svg.getBoundingClientRect(); tell(e.clientX - b.left, e.clientY - b.top); });
    g.addEventListener('focus', () => { point(k); tell(Number(c.getAttribute('cx')), Number(c.getAttribute('cy'))); });
    g.addEventListener('blur', () => { tip.hidden = true; point(chosen); });
    g.addEventListener('pointerleave', () => { tip.hidden = true; point(chosen); });
    return text;
  };
  for (const k of linked) node(k, x[k], y[k], radius(k));
  if (single.length) {
    put(svg, 'text', { x: 16, y: view.h - 12 }, 'No links:');
    let at = 78;
    for (const k of single) {
      const wide = Math.min(120, measure(list[k].name)) + 26;
      if (at + wide > view.w - 60) { put(svg, 'text', { x: at, y: view.h - 12 }, `+${single.length - single.indexOf(k)}`); break; }
      node(k, at, view.h - 16, 4);
      at += wide;
    }
  }
  point(chosen);
  const limbsDrawn = uses.filter(u => u.limb).length;
  const had = !!tree.plot?.back;
  tree.plot = { limbs: list.length, links: uses.length, tree: limbsDrawn, back: uses.filter(u => u.back).length };
  // The legend says whether there are red lines, and is written before they are drawn.
  if (had !== !!tree.plot.back) renderLegend();
  const box = $('#shape');
  // Where the further uses go: to a few foundations, or everywhere.
  const further = new Map();
  for (const u of uses) if (!u.limb) further.set(u.b, (further.get(u.b) || 0) + 1);
  const most3 = [...further].sort((p, q) => q[1] - p[1]).slice(0, 3), rest = uses.length - limbsDrawn;
  const share = Math.round(100 * most3.reduce((s, m) => s + m[1], 0) / (rest || 1));
  const extra = limbsDrawn ? term('extra', plural(rest, 'extra line'), 'Lines beyond one main user for each item.', [
    el('p', null, `${plural(uses.length, 'line')} drawn; ${limbsDrawn} would connect each item once.`),
    el('p', null, `${(uses.length / limbsDrawn).toFixed(1)} per main line.`),
    rest > 5 ? el('p', null, `${share}% of the extra ones go to ${most3.map(m => list[m[0]].name).join(', ')}.`) : null,
    el('p', null, 'Counts what is shown now.')], 'figure') : el('p', null, 'No links here');
  box.replaceChildren(el('h2', null, 'Shared dependencies'), extra);
}
