// The canvas: camera, blocks, uses, labels.
const canvas = document.getElementById('map');
const ctx = canvas.getContext('2d');
const view = { w: 0, h: 0 };
let camera = { x: 0, y: 0, w: 1, h: 1 };
let flight = null, pending = false, lastFrameMs = 0;

// What is drawn: `shown` blocks are those whose every ancestor is opened.
const shown = new Uint8Array(N), opened = new Uint8Array(N), rep = new Int32Array(N);
const SHAPES = new Set(['type', 'contract', 'choice', 'alias']);
let color = {}, font = {};

// What is chosen. The panel and the address are made from this.
const state = { as: 'boxes', lens: 'outside', focus: 0, sel: -1, part: -1, hover: -1, concept: -1, note: -1 };
let marks = null; // per node: how much of the chosen concept or note is inside

function readTheme() {
  const css = getComputedStyle(document.documentElement);
  const v = name => css.getPropertyValue('--' + name).trim();
  for (const k of ['bg', 'panel', 'line', 'line2', 'text', 'dim', 'faint', 'd0', 'd1', 'd2', 'leaf', 'shape', 'edge', 'out', 'in', 'concept', 'note', 'outside', 'changes', 'heat', 'pin', 'guard', 'outer', 'session', 'runs', 'bare', 'copies']) color[k] = v(k);
  font = { sans: v('sans'), mono: v('mono') };
  widths.clear();
}

function resize() {
  const box = canvas.parentElement.getBoundingClientRect();
  if (!box.width || !box.height) return;
  const ratio = window.devicePixelRatio || 1;
  view.w = box.width; view.h = box.height;
  canvas.width = Math.round(box.width * ratio);
  canvas.height = Math.round(box.height * ratio);
  ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
  if (state.as === 'time') return drawRiver();
  layout(view.w, view.h);
  flight = null;
  camera = frame(state.focus, fit());
  redraw();
}
const fit = () => ({ x: 6, y: 6, w: view.w - 12, h: view.h - 12 });

function redraw() {
  if (pending) return;
  pending = true;
  requestAnimationFrame(tick);
}

function tick(now) {
  pending = false;
  if (flight) {
    flight.start ??= now;
    const t = Math.min(1, (now - flight.start) / flight.ms);
    camera = between(flight.from, flight.to, t < .5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
    if (t === 1) flight = null; else redraw();
  }
  draw();
}

// Zooming by equal ratios, with the one point that does not move held still.
function between(a, b, t) {
  const along = (p, s, q, r) => {
    const now = s * Math.pow(r / s, t);
    const f = Math.abs(r - s) > s * 1e-3 ? (now - s) / (r - s) : t;
    return [p + (q - p) * f, now];
  };
  const [x, w] = along(a.x, a.w, b.x, b.w), [y, h] = along(a.y, a.h, b.y, b.h);
  return { x, y, w, h };
}

const still = window.matchMedia('(prefers-reduced-motion: reduce)');
function flyTo(node) {
  const to = frame(node, fit());
  flight = { from: camera, to, ms: still.matches ? 1 : 480 };
  redraw();
}

// Where a block's name and uses belong.
const middle = i => (inCells(i) && comb.heart[i]
  ? [comb.x + comb.heart[i][0] * comb.z, comb.y + comb.heart[i][1] * comb.z]
  : [X[i] + W[i] / 2, Y[i] + H[i] / 2]);

function cull(i) { return X[i] < view.w && Y[i] < view.h && X[i] + W[i] > 0 && Y[i] + H[i] > 0; }

const roomy = i => (state.as === 'honeycomb' ? roomyComb(i) : Math.min(W[i], H[i] * 1.4) >= 118);

// Decides what is shown, and which block stands for each hidden node.
function decide() {
  let key = 0;
  for (let i = 0; i < N; i++) {
    const p = parent[i];
    shown[i] = p < 0 || (shown[p] && opened[p]) ? 1 : 0;
    opened[i] = shown[i] && kids[i].length && (i === 0 || (roomy(i) && cull(i))) ? 1 : 0;
    rep[i] = shown[i] ? i : rep[p];
    if (opened[i]) key = (Math.imul(key, 31) + i + 1) | 0;
  }
  return key;
}

// Uses rolled up to the blocks now shown; kept until that set changes.
let rolled = { key: null, list: [] };
let own = { key: null, list: [] };

function roll(pick, all = links) {
  const sums = new Map();
  for (let k = 0; k < all.length; k++) {
    const l = all[k];
    const pair = pick(l);
    if (!pair) continue;
    const [a, b, way] = pair;
    if (a === b || within(a, b) || within(b, a)) continue;
    const key = a * N + b;
    const found = sums.get(key);
    const bad = way !== 'twin' && goesBack(l) ? l[2] : 0;
    if (found) { found.n += l[2]; found.back += bad; } else sums.set(key, { a, b, n: l[2], back: bad, way });
  }
  const out = [...sums.values()];
  for (const e of out) if (e.way === 'all' && e.back * 2 > e.n) e.way = 'back';
  return out.sort((p, q) => q.n - p.n);
}

// Seen from afar, uses run between files and modules; definitions join only
// once what holds them is large on screen.
const coarse = i => {
  const r = rep[i], p = parent[r];
  return !kids[r].length && p > 0 && Math.min(W[p], H[p]) < 420 ? p : r;
};
// What goes against the direction is a matter of folders, and drawn between them.
const folder = i => rep[lean.parts[partOf[i]].at];
// Copies are joined, not used: neither end comes first.
const joined = (a, b) => (a < b ? [a, b, 'twin'] : [b, a, 'twin']);
const overviewUses = () => state.lens === 'copies' ? roll(l => joined(coarse(l[0]), coarse(l[1])), doubles) : roll(l => (goesBack(l) ? [folder(l[0]), folder(l[1]), 'all'] : [coarse(l[0]), coarse(l[1]), 'all']));

// The strongest uses that can be seen: those with both ends in view come first.
// A small screen gets fewer lines.
function seenUses(list) {
  const most = Math.max(18, Math.min(46, Math.round(view.w * view.h / 16000)));
  const both = [], one = [], red = [];
  const inView = i => {
    const [x, y] = middle(i);
    return x > 0 && y > 0 && x < view.w && y < view.h;
  };
  for (const e of list) {
    // What goes against the rest is always worth its line.
    if (e.way === 'back' && red.length < most) { red.push(e); continue; }
    if (both.length === most) continue;
    const a = inView(e.a), b = inView(e.b);
    if (a && b) both.push(e);
    else if ((a || b) && one.length < most) one.push(e);
  }
  return both.concat(one.slice(0, most - both.length)).sort((p, q) => q.n - p.n).concat(red);
}

// Only the uses that enter or leave `s`, each drawn from or to `s` itself.
const ownUses = s => state.lens === 'copies' ? roll(l => {
  const one = within(l[0], s), other = within(l[1], s);
  return one === other ? null : one ? [s, rep[l[1]], 'twin'] : [s, rep[l[0]], 'twin'];
}, doubles).slice(0, 160) : roll(l => {
  const out = within(l[0], s), into = within(l[1], s);
  if (out === into) return null;
  return out ? [s, rep[l[1]], 'out'] : [rep[l[0]], s, 'in'];
}).slice(0, 160);

function curve(a, b) {
  const [ax, ay] = middle(a), [bx, by] = middle(b);
  const meet = common(a, b);
  const under = i => { while (parent[i] !== meet) i = parent[i]; return i; };
  const pa = under(a), pb = under(b);
  const [mx, my] = middle(meet);
  // Uses that share a way out of a module run together through its middle.
  const pull = (x, y, hub, own, ox, oy) => {
    if (hub !== own) { const [hx, hy] = middle(hub); return [hx * .7 + mx * .3, hy * .7 + my * .3]; }
    const dx = ox - x, dy = oy - y;
    return [x + dx * .3 - dy * .12, y + dy * .3 + dx * .12];
  };
  const c1 = pull(ax, ay, pa, a, bx, by), c2 = pull(bx, by, pb, b, ax, ay);
  return [ax, ay, c1[0], c1[1], c2[0], c2[1], bx, by];
}

function drawUses(list, strong) {
  if (!list.length) return;
  const top = Math.max(...list.map(e => e.n));
  // Strong over weak, and circular over all.
  const order = list.slice().sort((p, q) => (p.way === 'back') - (q.way === 'back') || p.n - q.n);
  for (const e of order) {
    const weight = Math.sqrt(e.n / top), red = e.way === 'back', twin = e.way === 'twin';
    const p = curve(e.a, e.b);
    const paint = e.way === 'out' ? color.out : e.way === 'in' ? color.in : red ? color.text : twin ? color.copies : color.edge;
    // Circular links are dashed, and have no colour of their own.
    ctx.setLineDash(red ? [7, 4] : []);
    ctx.strokeStyle = paint;
    ctx.globalAlpha = strong ? .4 + .5 * weight : marks ? .06 : red ? .85 : twin ? .35 + .5 * weight : .08 + .26 * weight;
    ctx.lineWidth = (strong ? 1.1 : .8) + weight * (strong ? 3 : 2.4);
    ctx.beginPath();
    ctx.moveTo(p[0], p[1]);
    ctx.bezierCurveTo(p[2], p[3], p[4], p[5], p[6], p[7]);
    ctx.stroke();
    ctx.setLineDash([]);
    if ((strong && !twin) || red) {
      // The head sits at the used end.
      const angle = Math.atan2(p[7] - p[5], p[6] - p[4]), len = 6 + weight * 4;
      ctx.fillStyle = paint;
      ctx.beginPath();
      ctx.moveTo(p[6], p[7]);
      ctx.lineTo(p[6] - len * Math.cos(angle - .45), p[7] - len * Math.sin(angle - .45));
      ctx.lineTo(p[6] - len * Math.cos(angle + .45), p[7] - len * Math.sin(angle + .45));
      ctx.fill();
    }
  }
  ctx.globalAlpha = 1;
}

function box(x, y, w, h, r) {
  ctx.beginPath();
  if (w > 14 && h > 14) ctx.roundRect(x, y, w, h, r); else ctx.rect(x, y, w, h);
}

const widths = new Map();
function measure(text) {
  const key = ctx.font + '|' + text;
  let w = widths.get(key);
  if (w === undefined) widths.set(key, w = ctx.measureText(text).width);
  return w;
}
// The text cut to `room` pixels, or nothing when too little of it would be left.
function trim(text, room) {
  if (measure(text) <= room) return text;
  let lo = 0, hi = text.length;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (measure(text.slice(0, mid) + '…') <= room) lo = mid; else hi = mid - 1;
  }
  return lo >= 3 ? text.slice(0, lo) + '…' : '';
}

const depthFill = i => [color.d0, color.d1, color.d2][depth[i] ? 1 + (depth[i] - 1) % 2 : 0];

function drawBlocks() {
  ctx.lineWidth = 1;
  for (let i = 0; i < N; i++) {
    if (!shown[i] || !cull(i) || inCells(i)) continue;
    const x = X[i], y = Y[i], w = W[i], h = H[i];
    const leaf = !kids[i].length;
    box(x, y, w, h, 5);
    ctx.fillStyle = leaf ? (SHAPES.has(nodes[i].kind) ? color.shape : state.as === 'honeycomb' ? color.d2 : color.leaf) : opened[i] ? depthFill(i) : color.d2;
    ctx.fill();
    // Files and what is in them; folders only while they are closed.
    const wash = nodes[i].kind === 'module' && opened[i] ? null : tint(i);
    if (wash) {
      ctx.fillStyle = color[wash[0]];
      ctx.globalAlpha = wash[1];
      ctx.fill();
      ctx.globalAlpha = 1;
    }
    if ((!leaf || state.as === 'honeycomb') && w > 4 && h > 4) { ctx.strokeStyle = color.line2; ctx.stroke(); }
    // A closed block hints at what it holds.
    if (!leaf && !opened[i] && w > 34 && h > 34) {
      ctx.fillStyle = color.leaf;
      ctx.globalAlpha = .55;
      for (const c of kids[i]) if (W[c] > 5 && H[c] > 5) ctx.fillRect(X[c], Y[c], W[c], H[c]);
      ctx.globalAlpha = 1;
    }
  }
}

// Places are painted where they really are, however small, so scatter shows.
// In the honeycomb a file's cells stand for what it holds until it is opened.
const hidden = i => state.as === 'honeycomb' && (inCells(i) || !shown[i]);

function drawMarks() {
  if (state.concept >= 0) {
    const places = concepts[state.concept].places;
    const top = Math.max(1, ...places.map(p => p[1]));
    ctx.fillStyle = color.concept;
    for (const [i, n] of places) {
      if (!cull(i) || hidden(i)) continue;
      ctx.globalAlpha = opened[i] ? .12 : .45 + .5 * Math.sqrt(n / top);
      const w = Math.max(W[i], 4), h = Math.max(H[i], 4);
      box(X[i] + (W[i] - w) / 2, Y[i] + (H[i] - h) / 2, w, h, 4);
      ctx.fill();
    }
    ctx.globalAlpha = 1;
    const home = concepts[state.concept].home;
    if (valid(home) && cull(home) && !hidden(home)) {
      box(X[home] - 1, Y[home] - 1, Math.max(W[home], 6) + 2, Math.max(H[home], 6) + 2, 6);
      ctx.strokeStyle = color.concept;
      ctx.lineWidth = 3;
      ctx.stroke();
    }
  } else if (state.note >= 0) {
    ctx.strokeStyle = ctx.fillStyle = color.note;
    ctx.lineWidth = 2;
    for (const i of notes[state.note].at) {
      if (!cull(i) || hidden(i)) continue;
      const w = Math.max(W[i], 6), h = Math.max(H[i], 6);
      box(X[i], Y[i], w, h, 5);
      ctx.globalAlpha = opened[i] ? .06 : .28;
      ctx.fill();
      ctx.globalAlpha = 1;
      ctx.stroke();
    }
  }
}

function drawLabels() {
  ctx.textBaseline = 'middle';
  for (let i = 1; i < N; i++) {
    if (!shown[i] || !cull(i) || inCells(i)) continue;
    const x = X[i], y = Y[i], w = W[i], h = H[i];
    if (w < 34 || h < 15) continue;
    const container = kids[i].length;
    const lit = !marks || marks[i] > 0;
    const count = state.concept >= 0 && marks[i] && container && !opened[i] ? String(marks[i]) : '';
    ctx.font = (container ? '600 12px ' + font.sans : '11px ' + font.mono);
    // Stay readable when the block runs off the left or top of the view.
    const left = Math.max(x, 0) + 6, room = Math.min(x + w, view.w) - left - 5;
    const name = trim(nodes[i].name, room);
    if (!name) continue;
    // A definition cut off by the top edge keeps its name in view.
    const mid = opened[i] ? y + Math.min(HEAD, h * .22) / 2 + 1
      : !container && y < 0 ? Math.min(11, y + h - 8) : y + Math.min(h / 2, 11);
    if (mid < 6) continue;
    ctx.fillStyle = lit ? (container ? color.text : color.dim) : color.faint;
    if (marks && lit && !opened[i]) {
      // A plate keeps the name readable on the highlight colour.
      const wide = measure(name) + 8;
      ctx.fillStyle = color.panel;
      ctx.globalAlpha = .9;
      ctx.fillRect(left - 4, mid - 8, wide, 16);
      ctx.globalAlpha = 1;
      ctx.fillStyle = color.text;
    }
    ctx.fillText(name, left, mid);
    // A large definition has room to say what it is.
    if (!container && !marks && w > 170 && h > 60) {
      ctx.font = '11px ' + font.sans;
      ctx.fillStyle = color.faint;
      ctx.fillText(trim(`${kindName(i)} · ${plural(Math.round(loc[i]), 'line')}`, room), left, mid + 17);
    }
    if (count && h >= 32) {
      ctx.font = '600 11px ' + font.sans;
      const wide = measure(count) + 10;
      ctx.fillStyle = color.panel;
      box(left - 3, mid + 10, wide, 16, 8);
      ctx.fill();
      ctx.fillStyle = color.concept;
      ctx.fillText(count, left + 2, mid + 18.5);
    }
  }
  if (state.concept >= 0) {
    const home = concepts[state.concept].home;
    if (valid(home) && cull(home)) {
      ctx.font = '600 11px ' + font.sans;
      const [hx, hy] = inCells(home) ? [middle(home)[0] - 21, middle(home)[1] - 32] : [X[home] + Math.max(W[home], 6) - 44, Y[home] - 9];
      const x = Math.min(Math.max(hx, 2), view.w - 46);
      const y = Math.min(Math.max(hy, 2), view.h - 20);
      box(x, y, 36, 18, 9);
      ctx.fillStyle = color.concept;
      ctx.fill();
      ctx.fillStyle = color.panel;
      ctx.fillText('type', x + 7, y + 9.5);
    }
  }
}

function outline(i, paint, width) {
  if (i <= 0 || !cull(i)) return;
  if (inCells(i)) {
    return inComb(px => { ctx.strokeStyle = paint; ctx.lineWidth = px(width); ctx.stroke(comb.patch(i).line); });
  }
  box(X[i], Y[i], Math.max(W[i], 4), Math.max(H[i], 4), 5);
  ctx.strokeStyle = paint;
  ctx.lineWidth = width;
  ctx.stroke();
}

function draw() {
  if (state.as === 'time') return;
  if (state.as === 'tree') return drawTree();
  if (wholeView(state.as)) return drawWhole();
  const began = performance.now();
  project(camera);
  const key = decide();
  ctx.clearRect(0, 0, view.w, view.h);
  const cells = state.as === 'honeycomb';
  if (cells) drawComb();
  drawBlocks();
  drawMarks();
  const pointed = state.hover > 0 ? state.hover : state.sel;
  if (pointed > 0) {
    const k = key + ':' + pointed;
    if (own.key !== k) own = { key: k, list: ownUses(pointed) };
  } else if (rolled.key !== key) rolled = { key, list: overviewUses() };
  if (pointed > 0) drawUses(own.list, true);
  // Where a patch lies already tells who uses whom, so only what goes against it is drawn.
  else drawUses(seenUses(cells ? rolled.list.filter(e => e.way !== 'all') : rolled.list), false);
  if (cells) nameComb();
  drawLabels();
  outline(state.sel, color.text, 2);
  if (state.hover !== state.sel) outline(state.hover, color.dim, 1.5);
  lastFrameMs = performance.now() - began;
}

// The deepest shown block under a point.
function hit(px, py) {
  if (state.as === 'honeycomb') return hitComb(px, py);
  let found = 0;
  for (let i = 1; i < N; i++) {
    if (shown[i] && px >= X[i] && py >= Y[i] && px <= X[i] + W[i] && py <= Y[i] + H[i] && within(i, found)) found = i;
  }
  return found;
}

// The deepest module or file that fills most of the view, after free zooming.
function under() {
  if (state.as === 'honeycomb') return underComb();
  let at = 0;
  for (;;) {
    const next = kids[at].find(c => kids[c].length &&
      (Math.min(view.w, X[c] + W[c]) - Math.max(0, X[c])) * (Math.min(view.h, Y[c] + H[c]) - Math.max(0, Y[c])) > view.w * view.h * .6 &&
      X[c] < view.w && Y[c] < view.h);
    if (next === undefined) return at;
    at = next;
  }
}

function setMarks() {
  marks = null;
  if (state.concept >= 0) {
    marks = new Float64Array(N);
    for (const [i, n] of concepts[state.concept].places) marks[i] += n;
    for (let i = N - 1; i > 0; i--) marks[parent[i]] += marks[i];
  } else if (state.note >= 0) {
    marks = new Float64Array(N);
    for (const at of notes[state.note].at) {
      for (let i = at; i >= 0; i = parent[i]) marks[i] = 1;
      for (let i = at + 1; i < N; i++) if (within(i, at)) marks[i] = 1;
    }
  }
}
