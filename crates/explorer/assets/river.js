// How the repository came to this: time runs to the right, and every folder is a
// band as tall as its code was then.
const river = { at: '', plot: null };
const SVG = $('#river').namespaceURI;
const inFolder = (path, folder) => folder === '' || path === folder || path.startsWith(folder + '/');
const BANDS = 18;

const realPath = i => chain(i).slice(1).filter(j => nodes[j].kind === 'module').map(j => nodes[j].name).join('/');
const folderAt = new Map(nodes.map((n, i) => [n.kind === 'module' ? realPath(i) : null, i]));

function linesOf(band, i, column = 1) {
  return past[i].sizes.reduce((s, x) => s + ((band.own ? x[0] === band.path : inFolder(x[0], band.path)) ? x[column] : 0), 0);
}

// Opens the largest folder again and again until there are enough bands to read.
function bandsOf(at) {
  const every = [...new Set(past.flatMap(p => p.sizes.map(x => x[0])))].filter(d => inFolder(d, at));
  const open = path => {
    const inner = new Set();
    let own = false;
    for (const d of every) {
      if (d === path || (path === '' && d === '.')) own = true;
      else if (inFolder(d, path)) inner.add(path === '' ? d.split('/')[0] : path + '/' + d.slice(path.length + 1).split('/')[0]);
    }
    const out = [...inner].map(p => ({ path: p }));
    if (own) out.push({ path: path || '.', own: true });
    return out;
  };
  const peak = b => Math.max(...past.map((_, i) => linesOf(b, i)));
  const whole = peak({ path: at });
  let bands = open(at);
  while (bands.length < BANDS) {
    const next = bands.filter(b => !b.own).map(b => ({ b, tall: peak(b), into: open(b.path) }))
      .filter(x => !(x.into.length === 1 && x.into[0].own) && (x.into.length === 1 || x.tall > whole * .09) && bands.length + x.into.length <= BANDS + 8)
      .sort((x, y) => y.tall - x.tall)[0];
    if (!next) break;
    bands.splice(bands.indexOf(next.b), 1, ...next.into);
  }
  return bands.filter(b => peak(b)).sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
}

function drawRiver() {
  const svg = $('#river'), width = view.w, height = view.h, hint = $('#tip');
  if (state.as !== 'time' || past.length < 2 || !width) return;
  const put = (tag, attrs, text) => {
    const e = document.createElementNS(SVG, tag);
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    if (text !== undefined) e.textContent = text;
    svg.append(e);
    return e;
  };
  svg.replaceChildren();
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  const bands = bandsOf(river.at), end = past.length - 1;
  const narrow = width < 700, box = { l: narrow ? 44 : 58, r: width - (narrow ? 120 : 220), t: 18, b: height - 30 };
  const when = past.map(p => Date.parse(p.at));
  const x = i => box.l + (box.r - box.l) * (when[i] - when[0]) / ((when[end] - when[0]) || 1);
  const lines = bands.map(b => past.map((_, i) => linesOf(b, i))), touching = bands.map(b => past.map((_, i) => linesOf(b, i, 2)));
  const top = Math.max(1, ...past.map((_, i) => lines.reduce((s, l) => s + l[i], 0)));
  const y = n => box.b - (box.b - box.t) * n / top;
  const low = [], high = [];
  let base = past.map(() => 0);
  for (let k = bands.length - 1; k >= 0; k--) { low[k] = base; high[k] = base = base.map((n, i) => n + lines[k][i]); }

  const unit = [100, 1000, 1e4, 1e5, 1e6, 1e7].flatMap(m => [m, 2 * m, 5 * m]).find(s => top / s <= 5);
  for (let n = unit; n < top; n += unit) {
    put('line', { x1: box.l, x2: box.r, y1: y(n), y2: y(n), class: 'grid' });
    put('text', { x: box.l - 6, y: y(n) + 4, 'text-anchor': 'end' }, n >= 1000 ? n / 1000 + 'k' : n);
  }
  const edge = (of, back) => {
    const order = past.map((_, i) => (back ? end - i : i));
    return order.map((i, q) => {
      if (!q) return `${back ? 'L' : 'M'}${x(i)},${y(of[i])}`;
      const j = order[q - 1], mid = (x(i) + x(j)) / 2;
      return `C${mid},${y(of[j])} ${mid},${y(of[i])} ${x(i)},${y(of[i])}`;
    }).join('');
  };
  const tellAt = (px, py, text) => {
    hint.replaceChildren(el('b', null, text[0]), ...text.slice(1).map(t => el('div', null, el('span', null, t))));
    hint.hidden = false;
    hint.style.left = Math.max(4, Math.min(px + 14, width - hint.offsetWidth - 4)) + 'px';
    hint.style.top = Math.max(4, Math.min(py + 14, height - hint.offsetHeight - 4)) + 'px';
  };
  const show = (e, text) => { const r = svg.getBoundingClientRect(); tellAt(e.clientX - r.left, e.clientY - r.top, text); };
  const hide = () => { hint.hidden = true; };
  // A finger lifting is no reason to take the words away.
  const left = e => { if (e.pointerType === 'mouse') hide(); };
  const near = e => {
    const px = e.clientX - svg.getBoundingClientRect().left;
    return past.reduce((best, _, i) => (Math.abs(x(i) - px) < Math.abs(x(best) - px) ? i : best), 0);
  };
  bands.forEach((b, k) => {
    const fill = put('linearGradient', { id: 'band' + k, gradientUnits: 'userSpaceOnUse', x1: box.l, x2: box.r });
    past.forEach((_, i) => {
      const stop = document.createElementNS(SVG, 'stop'), share = lines[k][i] ? touching[k][i] / lines[k][i] : 0;
      stop.setAttribute('offset', (x(i) - box.l) / (box.r - box.l));
      stop.style.stopColor = `color-mix(in srgb, var(--outside) ${Math.round(80 * share)}%, var(--band${k % 2}))`;
      fill.append(stop);
    });
    const e = put('path', { class: b.own ? 'band' : 'band deep', d: edge(high[k]) + edge(low[k], true) + 'Z', fill: `url(#band${k})` });
    const said = i => {
      const n = lines[k][i];
      return [b.path + (b.own ? ' files' : ''), `${day(past[i].at)} · ${past[i].commit}`, plural(n, 'line') + (n ? `, ${Math.round(100 * touching[k][i] / n)}% in I/O files` : '')];
    };
    e.addEventListener('pointermove', m => show(m, said(near(m))));
    e.addEventListener('pointerleave', left);
    if (!b.own) {
      e.setAttribute('tabindex', 0);
      e.setAttribute('role', 'button');
      e.setAttribute('aria-label', 'Open ' + b.path);
      e.addEventListener('focus', () => { if (e.matches(':focus-visible')) tellAt(width / 2, y((high[k][end] + low[k][end]) / 2), said(end)); });
      e.addEventListener('blur', hide);
      e.addEventListener('click', () => riverTo(b.path));
      e.addEventListener('keydown', m => { if (m.key === 'Enter') { m.preventDefault(); riverTo(b.path); } });
    }
  });

  const label = b => (b.path === river.at || b.path === '.' ? 'loose files' : b.path.slice(river.at ? river.at.length + 1 : 0) + (b.own ? ' files' : ''));
  const now = bands.map((_, k) => k).filter(k => lines[k][end]).map(k => ({ k, at: y((high[k][end] + low[k][end]) / 2) }));
  let last = -Infinity;
  for (const n of now) last = n.y = Math.max(n.at, last + 13);
  let floor = box.b;
  for (const n of now.slice().reverse()) { n.y = Math.min(n.y, floor); floor = n.y - 13; }
  ctx.font = '11px ' + font.sans;
  for (const n of now) {
    put('path', { class: 'lead', d: `M${box.r + 2},${n.at}L${box.r + 10},${n.y}` });
    put('text', { class: 'name', x: box.r + 14, y: n.y + 4 }, trim(label(bands[n.k]), width - box.r - 18));
  }
  // What is gone is named where it was tallest.
  bands.forEach((b, k) => {
    const i = lines[k].indexOf(Math.max(...lines[k]));
    if (!lines[k][end] && y(low[k][i]) - y(high[k][i]) > 12) put('text', { class: 'name still', x: Math.max(x(i), box.l + 30), y: y((high[k][i] + low[k][i]) / 2) + 4, 'text-anchor': 'middle' }, label(b));
  });
  let shownTo = -Infinity, shownDay = '';
  past.forEach((p, i) => {
    const name = day(p.at);
    const wide = ctx.measureText(name).width, from = i ? x(i) - wide / 2 : x(i);
    if (from - shownTo < 12 || name === shownDay) return;
    shownTo = from + wide; shownDay = name;
    put('text', { x: x(i), y: height - 9, 'text-anchor': i ? 'middle' : 'start' }, name);
  });

  // Two folders that use each other: where that began, and where it ended.
  const reach = (folder, i) => {
    const inner = bands.map((_, k) => k).filter(k => inFolder(bands[k].path, folder) && lines[k][i]);
    if (inner.length) return { y: (y(high[inner[0]][i]) + y(low[inner[inner.length - 1]][i])) / 2 };
    const k = bands.findIndex((b, k) => !b.own && inFolder(folder, b.path) && lines[k][i]);
    return k < 0 ? null : { y: (y(high[k][i]) + y(low[k][i])) / 2, k };
  };
  const loops = past.map(p => new Map(p.loops.map(l => [[l[0], l[1]].sort().join('\n'), l])));
  let drawn = 0;
  past.forEach((_, i) => {
    const news = [...loops[i]].filter(([k]) => !i || !loops[i - 1].has(k)).map(([, l]) => [l, i, i ? 'new' : 'old']);
    const over = i ? [...loops[i - 1]].filter(([k]) => !loops[i].has(k)).map(([, l]) => [l, i - 1, 'over']) : [];
    [...news, ...over].forEach(([l, j, kind], q) => {
      if (!inFolder(l[0], river.at) || !inFolder(l[1], river.at)) return;
      const a = reach(l[0], j), b = reach(l[1], j);
      if (!a || !b) return;
      drawn++;
      const way = j > end / 2 ? -1 : 1, bulge = way * (14 + Math.min(60, Math.abs(a.y - b.y) * .3) + 5 * (q % 6));
      const e = a.k !== undefined && a.k === b.k
        ? put('circle', { class: 'loop dot ' + kind, cx: x(j) + way * 5 * (1 + q % 8), cy: a.y, r: 3.4 })
        : put('path', { class: 'loop ' + kind, d: `M${x(j)},${a.y}C${x(j) + bulge},${a.y} ${x(j) + bulge},${b.y} ${x(j)},${b.y}` });
      const says = { new: 'Circle begins by ', old: 'Already circular on ', over: 'Last circular on ' }[kind] + day(past[j].at);
      const brief = [`${l[0]} ⇄ ${l[1]}`, says], full = [...brief, `${plural(l[2], 'link')} one way, ${l[3].toLocaleString('en')} back`];
      e.setAttribute('tabindex', 0);
      e.setAttribute('role', 'button');
      e.setAttribute('aria-label', brief.join(', '));
      const mid = () => { const r = e.getBoundingClientRect(), o = svg.getBoundingClientRect(); return [r.left + r.width / 2 - o.left, r.top + r.height / 2 - o.top]; };
      e.addEventListener('pointermove', m => show(m, brief));
      e.addEventListener('pointerleave', left);
      e.addEventListener('focus', () => { if (e.matches(':focus-visible')) tellAt(...mid(), brief); });
      e.addEventListener('blur', hide);
      e.addEventListener('click', () => tellAt(...mid(), full));
      e.addEventListener('keydown', m => { if (m.key === 'Enter') { m.preventDefault(); tellAt(...mid(), full); } });
    });
  });
  river.plot = { bands: bands.length, loops: drawn };
}

function riverTo(path) {
  river.at = path;
  tip.hidden = true;
  // The map follows as far as the folder still exists.
  let near = path;
  while (near && !folderAt.has(near)) near = near.split('/').slice(0, -1).join('/');
  state.focus = folderAt.get(near) ?? 0;
  state.sel = -1;
  update(true);
  drawRiver();
}
