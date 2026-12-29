// Transit map: each part is a station and higher uses lower. A few coloured lines
// run up from the parts most others are built on. Circular links are violet. When
// one circle holds most parts, its stations sit on one circle line. Parts, circles,
// steps and directions are the engine's; only places and routes are worked out here.
(() => {
  function draw(root, sketch, { W, H, dark, pick, hover }) {
    const parts = sketch.parts, links = sketch.links, n = parts.length;
    const times = {};
    for (const p of parts) times[p.name] = (times[p.name] || 0) + 1;
    const nm = k => (times[parts[k].name] > 1 ? parts[k].path : parts[k].name);
    const down = parts.map(p => p.uses.map(j => links[j])), up = parts.map(p => p.usedBy.map(j => links[j]));
    const linked = [...parts.keys()].filter(k => n === 1 || down[k].length || up[k].length);
    const alone = [...parts.keys()].filter(k => !linked.includes(k));
    // Links that say what is built on what: not inside a circle, not turned, not a folder and its inside.
    const firmLinks = links.filter(l => !l.circular && !l.nested && !l.back);
    const out = parts.map(() => []), into = parts.map(() => []);
    for (const l of firmLinks) { out[l.from].push(l); into[l.to].push(l); }
    const below = [], belowOf = k => { if (below[k]) return below[k]; const s = (below[k] = new Set()); for (const l of out[k]) { s.add(l.to); for (const j of belowOf(l.to)) s.add(j); } return s; };
    linked.forEach(belowOf);
    const big = sketch.circles[0] || [];
    const ringed = big.length >= 8 && big.length > linked.length * .6;
    // The coloured lines start at parts that use nothing and carry the most.
    const carries = k => linked.filter(j => j !== k && belowOf(j).has(k)).length;
    const sinks = linked.filter(k => !down[k].length).sort((a, b) => carries(b) - carries(a) || parts[b].lines - parts[a].lines || a - b);
    const most = sinks.length ? carries(sinks[0]) : 0;
    let hubs = sinks.filter(k => carries(k) >= Math.max(3, most * .4)).slice(0, 3);
    if (sinks.filter(k => carries(k) === most).length > 3) hubs = [];
    if (ringed) hubs = big.slice().sort((a, b) => up[b].length - up[a].length || parts[b].lines - parts[a].lines || a - b).slice(0, 3);

    const ink = dark ? '#eceae5' : '#1d1f23', soft = dark ? '#989ba1' : '#6e6b65', paper = dark ? '#101214' : '#fbfaf7';
    const calm = dark ? '#b3a0ea' : '#6f52b5', band = dark ? '#1a1d22' : '#f1eee6';
    const HUE = dark ? ['#4f9fee', '#e9ac35', '#3fbf86'] : ['#1763bd', '#cf8500', '#0f8055'];
    const plain = hubs.length ? (dark ? '#6d727b' : '#a5a199') : HUE[0];
    const SANS = '"Helvetica Neue",Helvetica,Arial,sans-serif';
    const hue = k => HUE[hubs.indexOf(k)];
    const lanesOf = k => hubs.map((h, i) => (h === k || belowOf(k).has(h) ? i : -1)).filter(i => i >= 0);

    root.textContent = '';
    const NS = SVG;
    const el = (into_, tag, a, t) => {
      const e = document.createElementNS(NS, tag);
      for (const k in a) e.setAttribute(k, a[k]);
      if (t !== undefined) e.textContent = t;
      into_.appendChild(e); return e;
    };
    const svg = el(root, 'svg', { width: W, height: H, viewBox: `0 0 ${W} ${H}`, 'font-family': SANS });
    const measure = document.createElement('canvas').getContext('2d');
    const wide = (t, px, wt) => { measure.font = `${wt || 400} ${px}px ${SANS}`; return measure.measureText(t).width; };
    const layer = {};
    for (const k of ['ground', 'tracks', 'circ', 'stations', 'over', 'words']) layer[k] = el(svg, 'g', {});
    const text = (x, y, t, px, o = {}) => el(o.into || layer.words, 'text', {
      x, y, 'font-size': px, style: 'white-space:pre', fill: o.fill || ink, 'font-weight': o.wt || 400, 'text-anchor': o.anchor || 'start',
      ...(o.halo === 0 ? {} : { stroke: paper, 'stroke-width': o.halo ?? 4, 'stroke-linejoin': 'round', 'paint-order': 'stroke' }) }, t);
    const onHue = fill => (dark || fill === HUE[1] ? '#15161a' : '#ffffff');
    const plate = (into_, x, y, t, px, fill) => {
      const w = wide(t, px, 700) + px * .9, h = px + 8;
      el(into_, 'rect', { x, y, width: w, height: h, rx: 3, fill });
      el(into_, 'text', { x: x + w / 2, y: y + h / 2 + px * .36, 'font-size': px, 'font-weight': 700, 'text-anchor': 'middle', fill: onHue(fill) }, t);
      return w;
    };

    // ---- the heading
    text(48, 56, sketch.name, 32, { wt: 700, halo: 0 });
    let sx = 48;
    const SY = 90;
    const say = (t, fill) => { text(sx, SY, t, 17, { fill: fill || ink, halo: 0 }); sx += wide(t, 17); };
    const tag = k => { sx += plate(layer.words, sx, SY - 17, nm(k), 15, hubs.includes(k) ? hue(k) : ink); };
    const named = list => list.forEach((k, i) => { if (i) say(i === list.length - 1 ? ' and ' : ', '); tag(k); });
    const f = sketch.files;
    const fact = f.inCircles ? `${f.inCircles} of ${f.all} files are in a circle.` : 'No files are in a circle.';
    if (!links.length) say('No part here uses another. ');
    else if (ringed) say(`${big.length === linked.length ? 'All ' + big.length : big.length + ' of the ' + linked.length} parts form one circular link.  `);
    else if (hubs.length) { say('Coloured lines start at '); named(hubs); say('.  '); }
    say(fact);
    if (!ringed && links.some(l => l.circular)) {
      sx += 30;
      el(layer.words, 'path', { d: `M${sx},${SY - 6}h34`, stroke: calm, 'stroke-width': 3, fill: 'none' });
      sx += 42; say('circular link', calm);
    }

    // ---- geometry
    const pt = {};
  function route(p, q) {
    const dx = q.x - p.x, dy = q.y - p.y, ax = Math.abs(dx), ay = Math.abs(dy), sx_ = Math.sign(dx), sy = Math.sign(dy);
    if (ax < .5 || ay < .5 || Math.abs(ax - ay) < .5) return [p, q];
    if (ay > ax) { const a = (ay - ax) / 2, y = p.y + sy * a; return [p, { x: p.x, y }, { x: q.x, y: y + sy * ax }, q]; }
    const a = (ax - ay) / 2, x = p.x + sx_ * a; return [p, { x, y: p.y }, { x: x + sx_ * ay, y: q.y }, q];
  }
  function path(pts, r = 16) {
    const p = pts.filter((v, i) => !i || Math.hypot(v.x - pts[i - 1].x, v.y - pts[i - 1].y) > .5);
    let d = `M${p[0].x},${p[0].y}`;
    for (let i = 1; i < p.length - 1; i++) {
      const a = p[i - 1], b = p[i], c = p[i + 1], l1 = Math.hypot(b.x - a.x, b.y - a.y), l2 = Math.hypot(c.x - b.x, c.y - b.y), t = Math.min(r, l1 / 2, l2 / 2);
      d += `L${b.x - (b.x - a.x) / l1 * t},${b.y - (b.y - a.y) / l1 * t}Q${b.x},${b.y} ${b.x + (c.x - b.x) / l2 * t},${b.y + (c.y - b.y) / l2 * t}`;
    }
    const z = p[p.length - 1];
    return d + `L${z.x},${z.y}`;
  }
  // A track beside another: each corner moved along both normals.
  function beside(p, d) {
    if (!d) return p;
    const nor = p.slice(1).map((b, i) => { const l = Math.hypot(b.x - p[i].x, b.y - p[i].y) || 1; return { x: -(b.y - p[i].y) / l, y: (b.x - p[i].x) / l }; });
    // Keep the same side whichever way the track runs.
    const s = p[p.length - 1].y >= p[0].y ? -1 : 1;
    return p.map((v, i) => {
      const a = nor[i - 1] || nor[i], b = nor[i] || nor[i - 1], k = d * s / Math.max(.5, 1 + a.x * b.x + a.y * b.y);
      return { x: v.x + (a.x + b.x) * k, y: v.y + (a.y + b.y) * k };
    });
  }
  const solid = []; // boxes and segments that words must keep off
  const segs = (pts, w) => { for (let i = 1; i < pts.length; i++) solid.push({ s: [pts[i - 1], pts[i]], w }); };
  const head_ = (into_, from, to, gap, fill, s = 6) => {
    const l = Math.hypot(to.x - from.x, to.y - from.y) || 1, ux = (to.x - from.x) / l, uy = (to.y - from.y) / l, x = to.x - ux * gap, y = to.y - uy * gap;
    el(into_, 'path', { d: `M${x},${y}L${x - ux * s * 1.7 - uy * s},${y - uy * s * 1.7 + ux * s}L${x - ux * s * 1.7 + uy * s},${y - uy * s * 1.7 - ux * s}Z`, fill, stroke: paper, 'stroke-width': 1.5 });
  };
  const hits = box => {
    let bad = 0;
    for (const o of solid) {
      if (o.box) { const b = o.box; const ox = Math.min(box[2], b[2]) - Math.max(box[0], b[0]), oy = Math.min(box[3], b[3]) - Math.max(box[1], b[1]); if (ox > 0 && oy > 0) bad += 300 + ox * oy; }
      else {
        const [a, b] = o.s, len = Math.hypot(b.x - a.x, b.y - a.y), m = Math.ceil(len / 4) || 1;
        for (let i = 0; i <= m; i++) {
          const x = a.x + (b.x - a.x) * i / m, y = a.y + (b.y - a.y) * i / m, r = o.w / 2;
          if (x > box[0] - r && x < box[2] + r && y > box[1] - r && y < box[3] + r) bad += 5;
        }
      }
    }
    if (box[0] < 30 || box[2] > W - 34 || box[1] < 110 || box[3] > H - 50) bad += 5000;
    return bad;
  };
  const labelled = [];
  function label(k, p, prefer) {
    const hub = p.hub, px = hub ? 16 : 14, name = nm(k), sub = parts[k].circled && !ringed ? `${parts[k].circled} in a circle` : '';
    const w = Math.max(hub ? wide(name, px, 700) + px * .9 : wide(name, px, 500), sub ? wide(sub, 11.5) : 0);
    const h = (hub ? px + 8 : px + 1) + (sub ? 14 : 0);
    const rx = p.rx + 8, ry = p.ry + 5;
    const spots = {
      e: [p.x + rx, p.y - h / 2, 0], w: [p.x - rx - w, p.y - h / 2, 1],
      s: [p.x - w / 2, p.y + ry, .5], n: [p.x - w / 2, p.y - ry - h, .5],
      se: [p.x + rx - 8, p.y + ry - 4, 0], sw: [p.x - rx + 8 - w, p.y + ry - 4, 1],
      ne: [p.x + rx - 8, p.y - ry - h + 4, 0], nw: [p.x - rx + 8 - w, p.y - ry - h + 4, 1],
      s2: [p.x - w / 2, p.y + ry + h + 2, .5], n2: [p.x - w / 2, p.y - ry - 2 * h - 2, .5],
    };
    const order = [...new Set([...prefer, 'e', 'w', 's', 'n', 'se', 'sw', 'ne', 'nw', 's2', 'n2'])];
    let best = null;
    order.forEach((key, i) => {
      const [x, y, side] = spots[key], box = [x - 2.5, y - 1, x + w + 2.5, y + h + 1], cost = hits(box) + i * 2 + (key.endsWith('2') ? 40 : 0);
      if (!best || cost < best.cost) best = { cost, x, y, side, box };
    });
    solid.push({ box: best.box });
    const g_ = el(layer.words, 'g', {});
    const tx = best.x + w * best.side, anchor = best.side === 0 ? 'start' : best.side === 1 ? 'end' : 'middle';
    if (hub) { const pw = wide(name, px, 700) + px * .9; plate(g_, tx - pw * best.side, best.y, name, px, p.plate); }
    else text(tx, best.y + px * .84, name, px, { anchor, wt: 500, into: g_ });
    if (sub) text(tx, best.y + h - 2, sub, 11.5, { anchor, fill: calm, into: g_ });
    live(g_, k);
    labelled.push([g_, k]);
  }
  const lit = el(svg, 'g', { 'pointer-events': 'none' });
  svg.insertBefore(lit, layer.stations);
  const stationEls = [];
  // A station and its name answer alike.
  function live(g, k) {
    g.style.cursor = 'pointer';
    g.addEventListener('pointerenter', () => { light(k); hover(k); });
    g.addEventListener('pointerleave', () => { light(-1); hover(-1); });
    g.addEventListener('click', () => pick(k));
  }
  function station(k, p) {
    const g = el(layer.stations, 'g', { 'data-k': k, tabindex: 0 });
    g.style.cursor = 'pointer';
    if (p.hub) el(g, 'rect', { x: p.x - p.rx, y: p.y - p.ry, width: p.rx * 2, height: p.ry * 2, rx: p.ry, fill: p.plate, stroke: paper, 'stroke-width': 2.5 });
    else if (p.lanes > 1) el(g, 'rect', { x: p.x - p.rx, y: p.y - p.ry, width: p.rx * 2, height: p.ry * 2, rx: p.ry, fill: paper, stroke: ink, 'stroke-width': 2.8 });
    else el(g, 'circle', { cx: p.x, cy: p.y, r: 7, fill: paper, stroke: p.col, 'stroke-width': 3.2 });
    el(g, 'circle', { cx: p.x, cy: p.y, r: Math.max(16, p.rx), fill: 'transparent' });
    el(g, 'title', {}, `${nm(k)}: ${parts[k].files} files, ${parts[k].lines} lines${parts[k].circled ? `\n${parts[k].circled} of its files are in a circle` : ''}\nuses: ${down[k].map(l => nm(l.to)).join(', ') || 'no other part'}\nused by: ${up[k].map(l => nm(l.from)).join(', ') || 'no other part'}`);
    live(g, k);
    g.addEventListener('keydown', ev => { if (ev.key === 'Enter') pick(k); });
    stationEls.push(g);
  }
  // Pointing at a station draws every one of its own links.
  function light(k) {
    lit.textContent = '';
    for (const key of ['tracks', 'circ', 'over']) layer[key].setAttribute('opacity', k < 0 ? 1 : .12);
    const near = new Set([k]);
    for (const l of links) if (k >= 0 && (l.from === k || l.to === k)) {
      near.add(l.from); near.add(l.to);
      if (!pt[l.from] || !pt[l.to]) continue;
      const r = route(pt[l.from], pt[l.to]), col = l.circular ? calm : ink;
      el(lit, 'path', { d: path(r), fill: 'none', stroke: col, 'stroke-width': 2 });
      head_(lit, r[r.length - 2], r[r.length - 1], pt[l.to].rx + 3, col, 5);
    }
    for (const [a, j] of labelled) a.setAttribute('opacity', k < 0 || near.has(j) ? 1 : .18);
  }
  const notes = [];
  if (ringed) ring(); else layered();

  // ---- what is left out, said at the foot
  const nested = links.filter(l => l.nested).length;
  if (nested) notes.push(`${nested} uses between a folder and something inside it are not drawn.`);
  if (alone.length) notes.push(`Not on the map, as they use no other part and none uses them: ${alone.map(nm).join(', ')}.`);
  notes.slice(0, 3).forEach((t, i, a) => {
    if (wide(t, 11.5) > W - 96) { while (wide(t + ' and more.', 11.5) > W - 96 && t.includes(',')) t = t.slice(0, t.lastIndexOf(',')); t += ' and more.'; }
    text(48, H - 18 - (a.length - 1 - i) * 16, t, 11.5, { fill: soft });
  });
  // ---- levels, foundations at the bottom ----
  function layered() {
    // Rows are the engine's steps, top to bottom; a line's start goes to the floor.
    const steps = [...new Set(linked.map(k => parts[k].step))].sort((a, b) => a - b);
    const rowNo = k => steps.indexOf(parts[k].step);
    const floorRow = Math.max(0, ...linked.map(rowNo));
    const rowFor = k => (hubs.includes(k) ? floorRow : rowNo(k));
    const top = Math.max(0, ...linked.map(rowFor));
    // A use that a longer way down already shows is not drawn twice.
    const drawn = links.filter(l => !l.circular && !l.nested && !(out[l.from].some(v => v.to !== l.to && belowOf(v.to).has(l.to))));
    const shortcuts = links.filter(l => !l.circular && !l.nested).length - drawn.length;
    // The two directions of a circular pair share one line, with an arrow at each end.
    const pairs = new Map();
    for (const l of links) if (l.circular) {
      const key = Math.min(l.from, l.to) + ':' + Math.max(l.from, l.to);
      if (pairs.has(key)) pairs.get(key).both = true; else pairs.set(key, { a: l.from, b: l.to, circ: true, both: false, cs: [] });
    }
    if (shortcuts) notes.push('A use that a longer way down already shows is not drawn.');

    // Rows and places. Long ways are felt on every level they pass.
    const items = linked.map(k => ({ k, row: rowFor(k), up: [], dn: [] })), at = new Map(items.map(i => [i.k, i]));
    const rows = Array.from({ length: top + 1 }, () => []);
    items.forEach(i => rows[i.row].push(i));
    const edges = drawn.map(l => ({ a: l.from, b: l.to, circ: false, cs: lanesOf(l.to) })).concat([...pairs.values()]);
    for (const e of edges) {
      let p = at.get(e.a), q = at.get(e.b);
      if (p.row > q.row) [p, q] = [q, p];
      if (p.row !== q.row) { p.dn.push(q); q.up.push(p); }
    }
    rows.forEach(r => r.forEach((v, i) => { v.pos = i; }));
    const mean = (l, f) => l.reduce((s, v) => s + f(v), 0) / l.length;
    const centre = r => r.forEach((v, i) => { v.pos = i - (r.length - 1) / 2; });
    rows.forEach(centre);
    for (let it = 0; it < 24; it++) {
      const seq = it % 2 ? rows.slice().reverse() : rows;
      for (const r of seq) {
        for (const v of r) { const l = it % 2 ? (v.dn.length ? v.dn : v.up) : (v.up.length ? v.up : v.dn); v.key = l.length ? mean(l, x => x.pos) : v.pos; }
        r.sort((a, b) => a.key - b.key); centre(r);
      }
    }
    const G = 20, x0 = 220, x1 = W - 120;
    const widest = Math.max(...rows.map(r => r.length));
    const pitch = Math.max(80, Math.min(240, (x1 - x0) / Math.max(1, widest - 1)));
    const gap = Math.floor(Math.min(170, (x1 - x0) / Math.max(1, widest - 1)) / G) * G;
    const fit = r => {
      for (let i = 1; i < r.length; i++) r[i].x = Math.max(r[i].x, r[i - 1].x + gap);
      if (r.length) r[r.length - 1].x = Math.min(r[r.length - 1].x, x1);
      for (let i = r.length - 2; i >= 0; i--) r[i].x = Math.min(r[i].x, r[i + 1].x - gap);
      if (r.length && r[0].x < x0) { const d = x0 - r[0].x; r.forEach(v => { v.x += d; }); }
    };
    for (const r of rows) { r.forEach(v => { v.x = (x0 + x1) / 2 + v.pos * pitch; }); fit(r); }
    for (let it = 0; it < 30; it++) {
      for (const r of it % 2 ? rows.slice().reverse() : rows) {
        for (const v of r) {
          const l = v.up.concat(v.dn);
          if (!l.length) continue;
          const xs = l.map(q => q.x).sort((a, b) => a - b), m = xs.length >> 1;
          v.x += ((xs.length % 2 ? xs[m] : (xs[m - 1] + xs[m]) / 2) - v.x) * .6;
        }
        fit(r);
      }
    }
    for (let it = 0; it < 3; it++) for (let r = rows.length - 2; r >= 0; r--) {
      const row = rows[r];
      for (const v of row) if (v.dn.length) { const xs = v.dn.map(q => q.x); v.x = (Math.min(...xs) + Math.max(...xs)) / 2; }
      const a = row.reduce((m, v, i) => v.dn.length > row[m].dn.length ? i : m, 0);
      for (let i = a + 1; i < row.length; i++) row[i].x = Math.max(row[i].x, row[i - 1].x + gap);
      for (let i = a - 1; i >= 0; i--) row[i].x = Math.min(row[i].x, row[i + 1].x - gap);
    }
    // Pieces that nothing joins to the rest are brought in beside it.
    const piece = new Map();
    for (const v of items) {
      if (piece.has(v)) continue;
      const g = [v]; piece.set(v, g);
      for (let i = 0; i < g.length; i++) for (const q of g[i].up.concat(g[i].dn)) if (!piece.has(q)) { piece.set(q, g); g.push(q); }
    }
    const pieces = [...new Set(piece.values())].sort((a, b) => b.length - a.length);
    const mid = g => (Math.min(...g.map(v => v.x)) + Math.max(...g.map(v => v.x))) / 2;
    for (const g of pieces.slice(1)) {
      const to = mid(pieces[0]);
      for (let turn = 0; turn < 80; turn++) {
        const d = Math.sign(to - mid(g)) * 10;
        if (!d || g.some(v => rows[v.row].some(q => !g.includes(q) && Math.abs(q.x - v.x - d) < Math.min(gap, 150) && Math.abs(q.x - v.x - d) < Math.abs(q.x - v.x)))) break;
        g.forEach(v => { v.x += d; });
      }
    }
    // A narrow map is opened out, so that it has room to breathe.
    const xs = items.map(v => v.x), lo = Math.min(...xs), hi = Math.max(...xs), mx = (lo + hi) / 2;
    const stretch = hi > lo ? Math.max(1, Math.min(1.6, (x1 - x0) / (hi - lo))) : 1;
    items.forEach(v => { v.x = Math.round(((x0 + x1) / 2 + (v.x - mx) * stretch) / G) * G; });
    const y0 = 150, y1 = H - 110, rowH = top ? Math.floor(Math.min(200, (y1 - y0) / top) / G) * G : 0, yTop = Math.round(((y0 + y1) / 2 - rowH * top / 2) / G) * G;
    rows.forEach((r, i) => {
      const crowd = r.length > 7;
      r.forEach(v => { v.y = yTop + i * rowH; });
      if (crowd) r.slice().sort((a, b) => a.x - b.x).forEach((v, j) => { v.y += (j % 2 ? 1 : -1) * (rowH < 80 ? 10 : 20); });
    });
    for (const v of items) {
      const cs = lanesOf(v.k);
      v.lanes = cs.length;
      v.hub = hubs.includes(v.k);
      v.plate = v.hub ? hue(v.k) : null;
      v.col = cs.length ? HUE[cs[0]] : hubs.length ? plain : HUE[0];
      v.rx = v.hub ? 17 : v.lanes > 1 ? v.lanes * 3.5 + 5 : 7;
      v.ry = v.hub ? 10 : 8;
      pt[v.k] = v;
    }

    if (top) {
      const yf = yTop + top * rowH, lift = Math.max(30, Math.min(50, rowH - 40));
      if (hubs.length && rows[top].every(v => v.hub)) el(layer.ground, 'rect', { x: 36, y: yf - lift, width: W - 72, height: lift + 46, rx: 4, fill: band });
      text(52, yTop - 2, 'higher uses lower', 12, { fill: soft });
      el(layer.words, 'path', { d: `M60,${yTop + 10}v40m-5,-7l5,7l5,-7`, fill: 'none', stroke: soft, 'stroke-width': 1.3 });
      solid.push({ box: [46, yTop - 14, 164, yTop + 52] });
    }

    // Ways are found on a grid: straight or at 45 degrees, never doubling back.
    // Two ways share a track only when they look the same and go to or come from the same place.
    const G2 = 20, gx = Math.floor(W / G2) + 1, gy = Math.floor(H / G2) + 1;
    const DIR = [[0, 1], [1, 1], [1, 0], [1, -1], [0, -1], [-1, -1], [-1, 0], [-1, 1]];
    const blocked = new Int8Array(gx * gy), near = new Float32Array(gx * gy), taken = new Map(), cells = new Map();
    for (const v of items) {
      const i = Math.round(v.x / G2), j = Math.round(v.y / G2);
      blocked[j * gx + i] = 1;
      for (let a = -2; a <= 2; a++) for (let b = -1; b <= 1; b++) {
        const c = (j + b) * gx + i + a;
        if (c >= 0 && c < gx * gy) near[c] = Math.max(near[c], Math.abs(a) < 2 ? 2 : 1);
      }
      for (let a = 3; a <= 5; a++) near[j * gx + i + a] = Math.max(near[j * gx + i + a], .6);
    }
    const seg = (a, b) => a < b ? a + ',' + b : b + ',' + a;
    // Ways may join where they lead to one place, or fan out from one place to ends
    // nothing else leads to. Never both, so that no track can be read as a use that is not there.
    const ends = new Map();
    for (const e of edges) ends.set(e.b, (ends.get(e.b) || 0) + 1);
    const same = (o, e) => o.circ === e.circ && (e.circ ? !e.both && !o.both && o.b === e.b : o.cs === e.cs.join() && (o.b === e.b || (o.a === e.a && ends.get(o.b) === 1 && ends.get(e.b) === 1)));
    function find(e) {
      const s = at.get(e.a), t = at.get(e.b);
      const si = Math.round(s.x / G2), sj = Math.round(s.y / G2), ti = Math.round(t.x / G2), tj = Math.round(t.y / G2);
      const sense = tj >= sj ? 1 : -1, level = Math.abs(tj - sj) < 3;
      const allowed = level ? [0, 1, 2, 3, 4, 5, 6, 7] : DIR.map((d, i) => i).filter(i => DIR[i][1] * sense >= 0);
      const S = gx * gy * 8, cost = new Float64Array(S).fill(Infinity), from = new Int32Array(S).fill(-1), heap = [];
      const push = (f, st) => { let i = heap.push([f, st]) - 1; while (i) { const p = (i - 1) >> 1; if (heap[p][0] <= f) break; heap[i] = heap[p]; i = p; } heap[i] = [f, st]; };
      const pop = () => { const r = heap[0], z = heap.pop(); if (heap.length) { let i = 0; for (;;) { let c = 2 * i + 1; if (c >= heap.length) break; if (c + 1 < heap.length && heap[c + 1][0] < heap[c][0]) c++; if (heap[c][0] >= z[0]) break; heap[i] = heap[c]; i = c; } heap[i] = z; } return r; };
      const guess = (i, j) => { const a = Math.abs(i - ti), b = Math.abs(j - tj); return (Math.max(a, b) + .41 * Math.min(a, b)) * .55; };
      const tilt = d => DIR[d][0] === 0 ? 0 : DIR[d][1] === 0 ? 5 : 1.2;
      const step = (c, st, d, turn) => {
        const i = c % gx, j = (c / gx) | 0, a = i + DIR[d][0], b = j + DIR[d][1];
        if (a < 2 || b < 7 || a >= gx - 2 || b >= gy - 3) return;
        const to = b * gx + a, end = a === ti && b === tj;
        if (blocked[to] && !end) return;
        let w = (d % 2 ? 1.41 : 1) + turn;
        const u = taken.get(seg(c, to));
        if (u) w *= u.every(o => same(o, e)) ? .75 : 9;
        else if (cells.get(to) && !end) w += cells.get(to).every(o => same(o, e)) ? 0 : 1.6;
        if (!end && near[to]) w += near[to] * (Math.abs(a - si) < 3 && Math.abs(b - sj) < 2 ? .3 : 2.5);
        if (end) w += tilt(d);
        const ns = to * 8 + d, v = (st < 0 ? 0 : cost[st]) + w;
        if (v < cost[ns]) { cost[ns] = v; from[ns] = st; push(v + guess(a, b), ns); }
      };
      const start = sj * gx + si;
      for (const d of allowed) step(start, -1, d, tilt(d));
      while (heap.length) {
        const [, st] = pop(), c = (st / 8) | 0, d = st % 8;
        if (c === tj * gx + ti) {
          const chainOf = [c];
          for (let q = st; q >= 0; q = from[q]) chainOf.push(from[q] < 0 ? start : (from[q] / 8) | 0);
          return chainOf.reverse();
        }
        for (const turn of [0, 1, 7]) { const nd = (d + turn) % 8; if (allowed.includes(nd)) step(c, st, nd, turn ? 3 : 0); }
      }
      return null;
    }
    const len = e => { const a = at.get(e.a), b = at.get(e.b); return Math.hypot(a.x - b.x, a.y - b.y); };
    // Coloured lines take the straight ways first.
    edges.sort((p, q) => p.circ - q.circ || q.cs.length - p.cs.length || len(p) - len(q));
    // Ways that run together are painted together, so that where they join is not
    // cut and where unrelated ways cross, one passes over the other.
    const coloured = [], group = new Map();
    const root_ = e => { while (group.has(e)) e = group.get(e); return e; };
    for (const e of edges) {
      const way = find(e) || null;
      const s = at.get(e.a), t = at.get(e.b);
      let pts = way ? way.map(c => ({ x: (c % gx) * G2, y: ((c / gx) | 0) * G2 })) : route(s, t);
      if (way) for (let i = 1; i < way.length; i++) {
        const k = seg(way[i - 1], way[i]), o = { e, a: e.a, b: e.b, cs: e.cs.join(), circ: e.circ, both: e.both };
        for (const q of taken.get(k) || []) if (same(q, e)) { const x = root_(q.e), y = root_(e); if (x !== y) group.set(y, x); }
        if (!taken.has(k)) taken.set(k, []);
        taken.get(k).push(o);
        if (!cells.has(way[i])) cells.set(way[i], []);
        cells.get(way[i]).push(o);
      }
      pts = pts.slice(); pts[0] = { x: s.x, y: s.y }; pts[pts.length - 1] = { x: t.x, y: t.y };
      pts = pts.filter((p, i) => !i || i === pts.length - 1 || Math.abs((p.x - pts[i - 1].x) * (pts[i + 1].y - p.y) - (p.y - pts[i - 1].y) * (pts[i + 1].x - p.x)) > 1);
      if (!e.circ) {
        const cs = e.cs.length ? e.cs.map(c => HUE[c]) : [plain];
        coloured.push({ e, pts, cs });
        segs(pts, cs.length * 6 + 2);
        continue;
      }
      el(layer.circ, 'path', { d: path(pts, 14), fill: 'none', stroke: paper, 'stroke-width': 6 });
      el(layer.circ, 'path', { d: path(pts, 14), fill: 'none', stroke: calm, 'stroke-width': 2.4 });
      segs(pts, 4);
      // The arrow sits where it arrives, so each way says which station it means.
      head_(layer.over, pts[pts.length - 2], pts[pts.length - 1], t.rx + 3, calm, 5.5);
      if (e.both) head_(layer.over, pts[1], pts[0], s.rx + 3, calm, 5.5);
    }
    const painted = new Map();
    for (const c of coloured) { const r = root_(c.e); if (!painted.has(r)) painted.set(r, []); painted.get(r).push(c); }
    for (const list of painted.values()) {
      for (const { pts, cs } of list) el(layer.tracks, 'path', { d: path(pts, 18), fill: 'none', stroke: paper, 'stroke-width': cs.length * 6 + 4, 'stroke-linejoin': 'round' });
      for (const { e, pts, cs } of list) cs.forEach((col, ci) => {
        el(layer.tracks, 'path', { d: path(beside(pts, (ci - (cs.length - 1) / 2) * 6), 18), fill: 'none', stroke: col, 'stroke-width': e.cs.length || !hubs.length ? 6 : 3.5, 'stroke-linejoin': 'round', 'stroke-linecap': 'round' });
      });
    }
    for (const v of items) station(v.k, v);
    for (const v of items) solid.push({ box: [v.x - v.rx - 2, v.y - v.ry - 2, v.x + v.rx + 2, v.y + v.ry + 2] });
    for (const v of items.slice().sort((a, b) => (b.hub - a.hub) || a.y - b.y || a.x - b.x)) {
      const prefer = v.hub ? ['s', 'se', 'sw', 'e'] : v.row === 0 && top ? ['n', 'e', 'w'] : !v.dn.length ? ['s', 'e', 'w'] : ['e', 'w', 'ne', 'se'];
      label(v.k, v, rows[v.row].length > 7 ? (v.y > yTop + v.row * rowH ? ['s', 'se', 'sw'] : ['n', 'ne', 'nw']) : prefer);
    }
  }

  // ---- one circle holds most parts: its stations on one circle line, in step order
  function ring() {
    const inRing = new Set(big);
    const seq = big.slice().sort((a, b) => parts[a].step - parts[b].step || (nm(a) < nm(b) ? -1 : 1));
    const above = linked.filter(k => !inRing.has(k) && down[k].some(l => inRing.has(l.to)));
    const beneath = linked.filter(k => !inRing.has(k) && !above.includes(k));
    const side = above.length || beneath.length;
    const cx = W / 2, cy = (168 + H - 76) / 2, ry = (H - 76 - 168) / 2, rx = Math.min(W * .34, ry * 1.34) - (side ? 30 : 0);
    const gap = .34, m = seq.length;
    const ang = i => -Math.PI / 2 + gap + (i + .0) * (2 * Math.PI - 2 * gap) / Math.max(1, m - 1);
    const on = (th, d) => ({ x: cx + (rx - d) * Math.cos(th), y: cy + (ry - d) * Math.sin(th) });
    const ellipse = (d, col, w, into_ = layer.tracks) => el(into_, 'ellipse', { cx, cy, rx: rx - d, ry: ry - d, fill: 'none', stroke: col, 'stroke-width': w });
    const depth = i => 40 + i * 32;
    ellipse(0, calm, 7);
    hubs.forEach((h, i) => ellipse(depth(i), HUE[i], 5));
    seq.forEach((k, i) => {
      const th = ang(i), p = on(th, 0);
      pt[k] = p;
      const last = on(th, depth(hubs.length - 1));
      el(layer.ground, 'path', { d: `M${p.x},${p.y}L${last.x},${last.y}`, stroke: soft, 'stroke-width': .8, opacity: .45 });
      hubs.forEach((h, j) => {
        const q = on(th, depth(j));
        if (h === k) el(layer.over, 'rect', { x: q.x - 9, y: q.y - 9, width: 18, height: 18, rx: 3, fill: HUE[j], stroke: paper, 'stroke-width': 2.5 });
        else if (down[k].some(l => l.to === h)) el(layer.over, 'circle', { cx: q.x, cy: q.y, r: 7.5, fill: HUE[j], stroke: paper, 'stroke-width': 2.5 });
      });
    });
    // Each line is named where it passes the top, between the first and last station.
    hubs.forEach((h, i) => {
      const t = `${nm(h)} line`, w = wide(t, 13, 700) + 13 * .9, y = cy - ry + depth(i);
      plate(layer.over, cx - w / 2, y - 10.5, t, 13, HUE[i]);
    });
    { const t = 'circular link', w = wide(t, 13, 700) + 12;
      el(layer.over, 'rect', { x: cx - w / 2, y: cy - ry - 11, width: w, height: 22, rx: 11, fill: paper, stroke: calm, 'stroke-width': 2 });
      text(cx, cy - ry + 4.5, t, 13, { into: layer.over, anchor: 'middle', wt: 700, fill: calm, halo: 0 });
    }
    const mid = [
      ['How to read it', 17, 700, ink],
      ['A dot on a coloured line: that station uses the', 13.5, 400, ink],
      ['part the line is named after. A square: the part itself.', 13.5, 400, ink],
      [`The ${m} stations on the violet line use one another,`, 13.5, 400, ink],
      ['directly or through others.', 13.5, 400, ink],
      ['Going clockwise, more is built on each station.', 13.5, 400, ink],
      ['Point at a station to see all its links.', 13.5, 400, soft],
    ];
    mid.forEach(([t, px, wt, fill], i) => text(cx, cy - 56 + i * 21 + (i ? 6 : 0), t, px, { anchor: 'middle', wt, fill }));
    // Parts outside the circle: beside it, each with a line to what it uses or is used by most.
    const column = (list, x, using) => list.forEach((k, i) => {
      pt[k] = { x, y: cy + (i - (list.length - 1) / 2) * Math.min(48, (2 * ry) / list.length) };
    });
    column(above, 110, true); column(beneath, W - 110, false);
    for (const k of above.concat(beneath)) {
      const l = (above.includes(k) ? down[k].filter(l => inRing.has(l.to)) : up[k].filter(l => inRing.has(l.from))).sort((a, b) => b.count - a.count)[0];
      if (!l) continue;
      const pts = route(pt[l.from], pt[l.to]);
      el(layer.ground, 'path', { d: path(pts), fill: 'none', stroke: plain, 'stroke-width': 3 });
    }
    if (above.length || beneath.length) notes.push('Parts beside the circle show one link each: left ones use it, right ones are used.');
    notes.push(`${links.length} uses between parts; the lines show who uses the ${hubs.length} most used parts.`);
    for (const k of linked) {
      const p = pt[k];
      p.hub = false; p.col = ink; p.lanes = 1; p.rx = 8; p.ry = 8;
      station(k, p);
      solid.push({ box: [p.x - 10, p.y - 10, p.x + 10, p.y + 10] });
    }
    for (const k of linked) {
      const p = pt[k], dx = (p.x - cx) / rx, dy = (p.y - cy) / ry;
      label(k, p, !inRing.has(k) ? ['n', 's', 'e', 'w'] : dy < -.88 ? ['n', 'ne', 'nw'] : dy > .88 ? ['s', 'se', 'sw'] : dx > 0 ? ['e', 'ne', 'se'] : ['w', 'nw', 'sw']);
    }
  }
  }

  drawings.push({ id: 'metro', name: 'Transit map', says: 'Parts are stations; lines show what uses what.', draw });
})();
