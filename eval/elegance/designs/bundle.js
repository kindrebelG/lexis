// Hierarchical edge bundling (Holten 2006), radial. Every use of one unit by
// another is one strand that follows the folders from the user to the used.
// Who uses sits at the top, what is built on sits at the bottom.
function draw(root, W, H) {
  // ---- what stands on the circle: files, or their definitions when files are few
  const isDir = i => nodes[i].kind === 'module';
  const open = new Uint8Array(N);
  let units = 0;
  (function walk(i) { if (i === 0 || isDir(i)) { open[i] = 1; kids[i].forEach(walk); } else units++; })(0);
  const queue = [];
  for (let i = 1; i < N; i++) if (!open[i] && !isDir(i) && kids[i].length && (parent[i] === 0 || isDir(parent[i]))) queue.push(i);
  const few = units < 60;
  while (few && units < 180 && queue.length) {
    queue.sort((a, b) => size[b] - size[a] || a - b);
    const i = queue.shift();
    open[i] = 1; units += kids[i].length - 1;
    for (const c of kids[i]) if (kids[c].length) queue.push(c);
  }
  const unitOf = i => { const c = chain(i); for (const j of c) if (!open[j]) return j; return i; };

  // ---- links between units; what stays within one unit is counted, not dropped silently
  const pair = new Map(), self = new Float64Array(N), own = new Uint8Array(N);
  let total = 0, inside = 0, against = 0;
  for (const l of links) {
    const a = unitOf(l[0]), b = unitOf(l[1]), n = l[2] || 1;
    total += n;
    if (a === b) { self[a] += n; inside += n; continue; }
    if (open[a]) own[a] = 1;
    if (open[b]) own[b] = 1;
    const key = a * N + b;
    let p = pair.get(key);
    if (!p) pair.set(key, p = { a, b, n: 0, back: 0 });
    p.n += n;
    if (goesBack(l)) { p.back += n; against += n; }
  }

  // ---- the shown tree: folders (and opened files) over units
  const make = (i, leaf) => ({ i, leaf, ch: [], w: 0, up: null });
  const leafOf = new Map();
  function build(i) {
    if (!open[i]) { const v = make(i, true); v.w = 3 + Math.sqrt(size[i]); leafOf.set(i, v); return v; }
    const v = make(i, false);
    if (own[i]) { const s = make(i, true); s.w = 5; s.own = true; leafOf.set(i, s); v.ch.push(s); }
    for (const c of kids[i]) { const k = build(c); if (k) v.ch.push(k); }
    if (!v.ch.length) return null;
    v.w = v.ch.reduce((s, c) => s + c.w, 0);
    // a folder holding one thing adds no boundary
    if (i && v.ch.length === 1) { v.ch[0].head = i; return v.ch[0]; }
    return v;
  }
  const top = build(0) || make(0, false);
  // a folder that is most of the whole circle says nothing: show its parts
  for (let again = true; again;) {
    again = false;
    top.ch = top.ch.flatMap(c => (!c.leaf && c.w > .5 * top.w ? (again = true, c.ch) : [c]));
  }
  (function link(v, d) {
    v.d = d; v.h = 0;
    for (const c of v.ch) { c.up = v; link(c, d + 1); v.h = Math.max(v.h, c.h + 1); }
  })(top, 0);
  const leaves = [], inner = [];
  (function list(v) { (v.leaf ? leaves : inner).push(v); v.ch.forEach(list); })(top);
  if (!leaves.length) return;

  // ---- which way each part leans: share of its crossing uses that go outward
  for (const v of inner.concat(leaves)) { v.out = 0; v.in = 0; v.keep = v.leaf && !v.own ? self[v.i] : 0; }
  const rise = v => { const s = []; for (; v; v = v.up) s.push(v); return s; };
  const edges = [];
  for (const p of pair.values()) {
    const s = leafOf.get(p.a), t = leafOf.get(p.b);
    if (!s || !t) continue;
    const us = rise(s), ut = rise(t);
    let i = us.length - 1, j = ut.length - 1;
    while (i >= 0 && j >= 0 && us[i] === ut[j]) { i--; j--; }
    for (let k = 0; k <= i; k++) us[k].out += p.n;
    for (let k = 0; k <= j; k++) ut[k].in += p.n;
    if (i + 1 < us.length) us[i + 1].keep += p.n;
    let path = us.slice(0, i + 2).concat(ut.slice(0, j + 1).reverse());
    if (path.length > 3) path.splice(i + 1, 1); // Holten: leave out the meeting point
    edges.push({ s, t, n: p.n, back: p.back, path });
  }
  for (let k = inner.length - 1; k >= 0; k--) for (const c of inner[k].ch) inner[k].keep += c.keep;
  const home = v => v.keep / (v.keep + v.out + v.in || 1);
  const level = v => (v.out - v.in) / (v.out + v.in + 4);

  // ---- angles: within every part, users towards the top and foundations towards the bottom
  const TAU = Math.PI * 2;
  const gapOf = v => (v.d === 1 ? 0 : v.d === 2 ? 1.1 : .45);
  const sumW = leaves.reduce((s, v) => s + v.w, 0);
  let gapUnits = 0;
  for (const v of inner) if (v !== top) gapUnits += gapOf(v);
    const gapAngle = Math.min(TAU * .09 / (gapUnits || 1), .022);
  // the breaks between top parts are wide enough to be seen at a glance
  const between = Math.min(.04, TAU * .1 / (top.ch.length || 1));
  const free = TAU - gapAngle * gapUnits - between * top.ch.length;
  const gapsIn = v => (v.leaf ? 0 : (v === top ? 0 : gapOf(v)) + v.ch.reduce((s, c) => s + gapsIn(c), 0));
  const span = v => free * v.w / sumW + gapAngle * gapsIn(v) + (v.d === 1 ? between : 0);
  const under = (leaf, c) => { for (let v = leaf; v; v = v.up) if (v === c) return true; return false; };
  const topPart = v => { while (v.up && v.up !== top) v = v.up; return v; };
  function place(v, a0) {
    v.a0 = a0; v.a1 = a0 + span(v) - (v.d === 1 ? between : 0); v.a = (v.a0 + v.a1) / 2;
    if (v.leaf) return;
    let order = v.ch.slice().sort((a, b) => level(b) - level(a) || a.i - b.i);
    if (v === top) {
      // two flanks, both read from the top down
      const right = [], left = [];
      // a part joins the flank that holds more of what it deals with, while the flanks stay near even
      let r = 0, l = 0;
      const all = order.reduce((s, c) => s + span(c), 0);
      const side = new Map();
      for (const c of order) {
        let pull = 0;
        for (const e of edges) {
          const x = under(e.s, c), y = under(e.t, c);
          if (x === y) continue;
          const other = topPart(x ? e.t : e.s);
          pull += (side.get(other) || 0) * e.n;
        }
        const sp = span(c);
        const goRight = pull && Math.abs((pull > 0 ? r - l : l - r) + sp) < all * .2 ? pull > 0 : r <= l;
        side.set(c, goRight ? 1 : -1);
        if (goRight) { right.push(c); r += sp; } else { left.push(c); l += sp; }
      }
      order = right.concat(left.reverse());
    } else if (Math.sin(v.a) < 0) order.reverse();
    let at = a0 + (v === top ? 0 : gapAngle * gapOf(v) / 2);
    for (const c of order) {
      const g = v === top ? between : 0;
      place(c, at + g / 2);
      at = c.a1 + g / 2;
    }
  }
  place(top, 0);

  // ---- geometry
  const ratio = window.devicePixelRatio || 1;
  const cv = document.createElement('canvas');
  cv.width = W * ratio; cv.height = H * ratio; cv.style.width = W + 'px'; cv.style.height = H + 'px';
  root.textContent = ''; root.appendChild(cv);
  const g = cv.getContext('2d');
  g.scale(ratio, ratio);
  const BG = DARK ? '#101214' : '#fbfaf7';
  g.fillStyle = BG; g.fillRect(0, 0, W, H);
  // in a narrow window the key goes under the circle instead of beside it
  const under0 = LABELS && W / 2 - (H / 2 - 82) < 280;
  const room = H - (under0 ? 108 : 0);
  const cx = W / 2, cy = room / 2;
  const R = Math.max(40, Math.min(room / 2 - (LABELS ? (under0 ? 62 : 82) : 54), W / 2 - (LABELS ? 190 : 54)));
  const at = (a, r) => [cx + r * Math.sin(a), cy - r * Math.cos(a)];
  for (const v of inner.concat(leaves)) {
    v.r = v.leaf ? R : R * .97 * Math.pow(v.d / (v.d + v.h), 1.15);
    [v.x, v.y] = v === top ? [cx, cy] : at(v.a, v.r);
  }

  // ---- strands
  const FROM = DARK ? [46, 150, 255] : [0, 92, 196];   // the user's end
  const TO = DARK ? [255, 170, 20] : [214, 112, 0];    // the used end
  const BAD = DARK ? '#ff4fa3' : '#c4005f';
  const mix = (t, al) => `rgba(${FROM.map((c, k) => Math.round(c + (TO[k] - c) * t))},${al})`;
  function spline(e, beta) {
    const P = e.path.map(v => [v.x, v.y]), m = P.length - 1;
    const Q = P.map((p, i) => [
      beta * p[0] + (1 - beta) * (P[0][0] + (P[m][0] - P[0][0]) * i / m),
      beta * p[1] + (1 - beta) * (P[0][1] + (P[m][1] - P[0][1]) * i / m)]);
    // cubic B-spline, clamped at both ends
    const C = [Q[0], Q[0], ...Q, Q[m], Q[m]];
    g.beginPath(); g.moveTo(Q[0][0], Q[0][1]);
    for (let i = 0; i + 3 < C.length; i++) {
      const [a, b, c, d] = [C[i], C[i + 1], C[i + 2], C[i + 3]];
      g.bezierCurveTo((2 * b[0] + c[0]) / 3, (2 * b[1] + c[1]) / 3, (b[0] + 2 * c[0]) / 3, (b[1] + 2 * c[1]) / 3,
        (b[0] + 4 * c[0] + d[0]) / 6, (b[1] + 4 * c[1] + d[1]) / 6);
    }
  }
  const wide = e => .55 + .42 * Math.log2(e.n);
  // one amount of ink for every repository: more strands, each fainter
  const ink = edges.reduce((s, e) => s + wide(e) * Math.hypot(e.s.x - e.t.x, e.s.y - e.t.y), 0);
  const alpha = Math.max(.09, Math.min(.8, (DARK ? .7 : .75) * Math.PI * R * R / (ink || 1)));
  const thick = R / 420;
  // long strands first, so short local ones stay readable on top
  edges.sort((a, b) => a.n - b.n || a.s.i - b.s.i || a.t.i - b.t.i);
  g.lineCap = 'butt';
    for (const e of edges) {
    spline(e, .9);
    const gr = g.createLinearGradient(e.s.x, e.s.y, e.t.x, e.t.y);
    gr.addColorStop(0, mix(0, alpha)); gr.addColorStop(.38, mix(.05, alpha * .85));
    gr.addColorStop(.62, mix(.95, alpha * .85)); gr.addColorStop(1, mix(1, alpha));
    g.strokeStyle = gr; g.lineWidth = wide(e) * thick;
    g.stroke();
  }
  // against the lean: dashed as well as coloured
  const bad = edges.filter(e => e.back);
  if (bad.length) {
    const al = Math.max(.45, Math.min(.95, 40 / Math.sqrt(bad.length) / 3));
    // a handful must still be found among thousands: cut a gap around each
    if (bad.length < 60) for (const e of bad) { spline(e, .9); g.strokeStyle = BG; g.lineWidth = Math.max(1.6 * Math.min(1, thick), (.8 + .4 * Math.log2(e.back)) * thick) + 3; g.stroke(); }
    g.setLineDash([7, 4]);
    for (const e of bad) {
      spline(e, .9);
      g.globalAlpha = al; g.strokeStyle = BAD; g.lineWidth = Math.max(1.6 * Math.min(1, thick), (.8 + .4 * Math.log2(e.back)) * thick); g.stroke();
    }
    g.setLineDash([]); g.globalAlpha = 1;
  }

  // ---- the rim: each unit, coloured by whether it mostly uses or is used
  const ring = (a0, a1, r0, r1, fill) => {
    g.beginPath(); g.arc(cx, cy, r1, a0 - Math.PI / 2, a1 - Math.PI / 2);
    g.arc(cx, cy, r0, a1 - Math.PI / 2, a0 - Math.PI / 2, true); g.closePath();
    g.fillStyle = fill; g.fill();
  };
  const NONE = DARK ? '#4a5058' : '#b9bcc0';
  const maxSelf = Math.max(1, ...leaves.map(v => self[v.i]));
  for (const v of leaves) {
    const pad = Math.min((v.a1 - v.a0) * .12, .7 / R);
    const n = v.out + v.in;
    // the two colours share the cell in proportion: blue uses, orange is used
    if (!n) ring(v.a0 + pad, v.a1 - pad, R + 2, R + 9, NONE);
    else {
      const cut = R + 2 + 7 * v.in / n;
      if (v.in) ring(v.a0 + pad, v.a1 - pad, R + 2, cut, mix(1, 1));
      if (v.out) ring(v.a0 + pad, v.a1 - pad, cut, R + 9, mix(0, 1));
    }
    // uses that never leave the unit, so are no strand
    const k = v.own ? 0 : self[v.i];
    if (k) ring(v.a0 + pad, v.a1 - pad, R + 11, R + 11 + 16 * Math.sqrt(k / maxSelf), DARK ? '#8c949d' : '#6d737b');
  }

  // ---- the folders, nested outside the rim. The bright stretch of each top part is the share
  // of the uses touching it that stay inside it: a full arc is a part that keeps to itself.
  const R1 = R + 31;
  const depthShown = Math.min(3, Math.max(1, ...inner.map(v => v.d)));
  const rTop = R1 + (depthShown - 1) * 5;
  const TRACK = DARK ? '#343a41' : '#d6d8da', SOLID = DARK ? '#e8ebee' : '#2b2f34';
  const SUB = DARK ? ['#6f7780', '#49505a'] : ['#8e949a', '#bfc3c7'];
  for (const v of inner) if (v !== top && v.d > 1 && v.d <= 3) {
    const r = R1 + (depthShown - v.d) * 5;
    ring(v.a0, v.a1, r, r + 1.8, SUB[v.d - 2]);
  }
  for (const v of top.ch) {
    if (v.leaf) continue; // a lone file is not a boundary
    ring(v.a0, v.a1, rTop, rTop + 6, TRACK);
    if (v.keep + v.out + v.in) ring(v.a - (v.a1 - v.a0) * home(v) / 2, v.a + (v.a1 - v.a0) * home(v) / 2, rTop, rTop + 6, SOLID);
  }
  const Rout = rTop + 9;

  if (!LABELS) return;
  // ---- names: the parts, and their larger sub-parts
  const fg = DARK ? '#e4e6e9' : '#1f2226', dim = DARK ? '#8d949c' : '#666c73';
  const short = i => chain(i).slice(1).map(j => nodes[j].name).join('/').split('/').slice(-2).join('/');
  const named = inner.concat(leaves).filter(v => v !== top && (
    (v.d === 1 && v.a1 - v.a0 > (v.leaf ? .07 : .035)) ||
    (v.d === 2 && !v.leaf && v.a1 - v.a0 > .12 && v.up.ch.filter(c => !c.leaf).length > 1)));
  const sides = [[], []];
  for (const v of named) {
    const who = v.head ?? v.i;
    let text = v.d === 1 ? short(who) : nodes[who].name;
    if (text.length > 30) text = '…' + text.slice(-29);
    sides[Math.sin(v.a) >= 0 ? 0 : 1].push({ v, text, y: at(v.a, Rout + 10)[1] });
  }
  sides.forEach((list, side) => {
    list.sort((a, b) => a.y - b.y);
    const STEP = 15;
    for (let i = 0, y = 12; i < list.length; i++) y = (list[i].ly = Math.max(y, list[i].y)) + STEP;
    for (let i = list.length - 1, y = room - 8; i >= 0; i--) y = (list[i].ly = Math.min(y, list[i].ly)) - STEP;
    for (const it of list) {
      const dir = side ? -1 : 1;
      const [x0, y0] = at(it.v.a, it.v.leaf ? R + 12 : Rout - 4);
      const dy = Math.min(Math.abs(it.ly - cy), Rout + 8);
      let x1 = cx + dir * (Math.sqrt((Rout + 8) ** 2 - dy * dy) + 6);
      if (Math.abs(it.ly - cy) > Rout * .9) x1 = cx + dir * Math.max(Math.abs(x1 - cx), Math.abs(at(it.v.a, Rout + 8)[0] - cx));
      g.strokeStyle = DARK ? '#555c65' : '#b4b8bd'; g.lineWidth = .8;
      g.beginPath(); g.moveTo(x0, y0); g.lineTo(x1 - dir * 3, it.ly); g.stroke();
      g.textAlign = side ? 'right' : 'left'; g.textBaseline = 'middle';
      g.font = (it.v.d === 1 ? '600 12.5px' : '11px') + ' -apple-system,sans-serif';
      g.fillStyle = it.v.d === 1 ? fg : dim;
      g.fillText(it.text, x1, it.ly);
      if (it.v.d === 1 && !it.v.leaf && it.v.keep + it.v.out + it.v.in) {
        const w = g.measureText(it.text).width + 6;
        g.font = '11px -apple-system,sans-serif'; g.fillStyle = dim;
        g.fillText(Math.round(100 * home(it.v)) + '%', x1 + dir * w, it.ly);
      }
    }
  });

  // ---- key, with what is not drawn as strands
  const say = (s, x, y, col, font) => { g.fillStyle = col; g.font = font || '11px -apple-system,sans-serif'; g.textAlign = 'left'; g.textBaseline = 'middle'; g.fillText(s, x, y); };
  const num = v => Math.round(v).toLocaleString('en');
  const pc = v => (100 * v / (total || 1)).toFixed(v && v < total / 100 ? 1 : 0) + '%';
  say(nodes[0].name, 16, 22, fg, '600 16px -apple-system,sans-serif');
  let y = H - 108;
  const gr = g.createLinearGradient(16, 0, 76, 0); gr.addColorStop(0, mix(0, 1)); gr.addColorStop(1, mix(1, 1));
  g.fillStyle = gr; g.fillRect(16, y - 2, 60, 4); say('user → used', 84, y, fg); y += 17;
  g.strokeStyle = BAD; g.lineWidth = 2; g.setLineDash([7, 4]); g.beginPath(); g.moveTo(16, y); g.lineTo(76, y); g.stroke(); g.setLineDash([]);
  say(against ? 'against the lean: ' + num(against) + (against === 1 ? ' use' : ' uses') : 'against the lean: none found', 84, y, fg); y += 17;
  g.fillStyle = DARK ? '#8c949d' : '#6d737b'; g.fillRect(70, y - 6, 6, 12);
  say('grey bar: stays inside one unit, ' + pc(inside) + ', no strand', 84, y, fg); y += 17;
  say(num(total - inside) + ' of ' + num(total) + ' uses drawn, none hidden', 16, y, dim); y += 15;
  say('rim: blue share uses, orange share is used', 16, y, dim); y += 15;
  say('users above, foundations below', 16, y, dim); y += 17;
  g.fillStyle = TRACK; g.fillRect(16, y - 3, 60, 6); g.fillStyle = SOLID; g.fillRect(27, y - 3, 38, 6);
  say('outer arc: bright share (and %) stays inside the part', 84, y, fg);
}
