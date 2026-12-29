// The system as a circuit board. A part is a chip, a folder is an outlined area of
// the board, and every use between two parts is a trace from the user's right side
// to the used part's left side. All uses of one part join into one bus. Users
// stand left of what they are built on, so a trace that has to run back is a
// use against the grain. No use is left out.
function draw(root, W, H) {
  const MOST = 46;
  const isDir = i => nodes[i].kind === 'module';

  // ---- which parts are chips ----
  const linked = new Float64Array(N);
  for (const [a, b, n] of links) { linked[a] += n; linked[b] += n; }
  // The tree of the board: a folder is {at, sub:[...]}, a chip is {chip, all:[ids]}.
  const made = i => ({ at: i, all: [i], sub: null });
  const top = made(0);
  let count = 1;
  const opening = f => {
    const dirs = kids[f.at].filter(isDir), loose = kids[f.at].filter(c => !isDir(c));
    let files = loose.slice().sort((a, b) => size[b] - size[a] || a - b), rest = [];
    const room = Math.max(4, 16 - dirs.length);
    if (files.length > room + 1) { rest = files.slice(room); files = files.slice(0, room); }
    const out = dirs.concat(files.sort((a, b) => a - b)).map(made);
    if (rest.length) out.push({ at: f.at, all: rest, sub: null, rest: true });
    return out;
  };
  const leaves = [top];
  for (;;) {
    let best = null, into = null;
    const order = leaves.filter(l => !l.rest && isDir(l.at) && kids[l.at].length).sort((a, b) => size[b.at] - size[a.at] || a.at - b.at);
    for (const l of order) {
      const o = opening(l);
      const small = count >= 14 && size[l.at] < size[0] * .022;
      if (!small && (count + o.length - 1 <= MOST || count < 8)) { best = l; into = o; break; }
    }
    if (!best) break;
    best.sub = into;
    leaves.splice(leaves.indexOf(best), 1, ...into);
    count += into.length - 1;
  }
  const chips = [];
  const owner = new Int32Array(N).fill(-1);
  (function walk(t, up, chain) {
    t.up = up;
    // A folder holding one thing is that thing.
    while (t.sub && t.sub.length === 1) { const only = t.sub[0]; t.at = only.at; t.all = only.all; t.sub = only.sub; t.rest = only.rest; }
    if (t.sub) { for (const s of t.sub) walk(s, t); return; }
    t.chip = chips.length; chips.push(t);
    for (const i of t.all) owner[i] = t.chip;
  })(top, null);
  for (let i = 1; i < N; i++) if (owner[i] < 0) owner[i] = owner[parent[i]];
  const C = chips.length;
  const short = (t) => {
    const from = t.up ? t.up.at : 0;
    if (t.rest) return '+' + t.all.length + ' more files';
    let names = [], i = t.at;
    while (i > 0 && i !== from) { names.unshift(nodes[i].name); i = parent[i]; }
    return names[0] || nodes[0].name;
  };

  const family = new Map();
  for (const t of chips) {
    const m = /^([^-_./+]+[-_])./.exec(short(t));
    if (m) family.set(t.up.at + m[1], (family.get(t.up.at + m[1]) || 0) + 1);
  }

  const sums = new Map();
  for (const [a, b, n] of links) {
    const u = owner[a], v = owner[b];
    if (u >= 0 && v >= 0 && u !== v) sums.set(u * C + v, (sums.get(u * C + v) || 0) + n);
  }
  const uses = [...sums].map(([k, n]) => ({ a: Math.floor(k / C), b: k % C, n })).sort((p, q) => q.n - p.n || p.a - q.a || p.b - q.b);
  const outs = chips.map(() => []), ins = chips.map(() => []);
  for (const u of uses) { outs[u.a].push(u); ins[u.b].push(u); }

  // ---- chip sizes: height by share of the code, and room for its pins ----
  chips.forEach((t, c) => {
    t.lines = t.all.reduce((s, i) => s + size[i], 0);
    t.name = short(t);
    const m = /^([^-_./+]+[-_])./.exec(t.name);
    if (m && family.get(t.up.at + m[1]) > 2) t.name = t.name.slice(m[1].length - 1);
    const share = Math.sqrt(t.lines / size[0] * C);
    t.h = Math.round(Math.max(4, Math.min(16, 2.5 + share * 3.2), Math.min(18, outs[c].length + 2)));
    t.w = Math.round(Math.max(11, Math.min(19, t.name.length * .95 + 2.5)));
  });

  // ---- the order of siblings ----
  const boxes = [];
  (function list(t) {
    t.members = t.sub ? [] : [t.chip];
    if (t.sub) { for (const s of t.sub) { list(s); t.members.push(...s.members); } boxes.push(t); }
  })(top);
  for (const box of boxes) {
    const n = box.sub.length, of = new Int32Array(C).fill(-1);
    box.sub.forEach((s, k) => s.members.forEach(c => { of[c] = k; }));
    const w = new Map(), ext = box.sub.map(() => [0, 0]);
    for (const u of uses) {
      const a = of[u.a], b = of[u.b];
      if (a >= 0 && b >= 0) { if (a !== b) w.set(a * n + b, (w.get(a * n + b) || 0) + u.n); }
      else if (a >= 0) ext[a][0] += u.n;
      else if (b >= 0) ext[b][1] += u.n;
    }
    const es = [...w].map(([k, v]) => ({ a: Math.floor(k / n), b: k % n, n: v }));
    // Users first, used last, with as little weight as can be pointing back.
    const left = new Set(box.sub.keys()), head = [], tail = [];
    const deg = (k, side) => es.reduce((s, e) => s + (e[side] === k && left.has(e.a) && left.has(e.b) ? e.n : 0), 0);
    while (left.size) {
      let moved = false;
      for (const k of [...left]) if (!deg(k, 'a') && deg(k, 'b')) { tail.unshift(k); left.delete(k); moved = true; }
      for (const k of [...left]) if (!deg(k, 'b') && deg(k, 'a')) { head.push(k); left.delete(k); moved = true; }
      if (moved) continue;
      let pick = -1, most = -Infinity;
      for (const k of left) { const o = deg(k, 'a'), i = deg(k, 'b'), v = (o - i) / (o + i || 1); if (v > most) { most = v; pick = k; } }
      head.push(pick); left.delete(pick);
    }
    const seq = head.concat(tail);
    // Then move one at a time to wherever least points back.
    const weigh = new Map(es.map(e => [e.a * n + e.b, Math.pow(e.n, .7)]));
    for (let pass = 0, moved = true; moved && pass < 8; pass++) {
      moved = false;
      for (const k of seq.slice()) {
        const i = seq.indexOf(k);
        let gain = 0, best = 0, to = i;
        for (let j = i - 1; j >= 0; j--) { gain += (weigh.get(k * n + seq[j]) || 0) - (weigh.get(seq[j] * n + k) || 0); if (gain > best + 1e-9) { best = gain; to = j; } }
        gain = 0;
        for (let j = i + 1; j < n; j++) { gain += (weigh.get(seq[j] * n + k) || 0) - (weigh.get(k * n + seq[j]) || 0); if (gain > best + 1e-9) { best = gain; to = j; } }
        if (to !== i) { seq.splice(i, 1); seq.splice(to, 0, k); moved = true; }
      }
    }
    const place = new Int32Array(n);
    seq.forEach((k, i) => { place[k] = i; });
    const fwd = es.filter(e => place[e.a] < place[e.b]);
    const layer = new Array(n).fill(0);
    for (const k of seq) for (const e of fwd) if (e.a === k) layer[e.b] = Math.max(layer[e.b], layer[k] + 1);
    // A user nothing here uses stands right before the first thing it uses.
    for (let i = n - 1; i >= 0; i--) {
      const k = seq[i], to = fwd.filter(e => e.a === k).map(e => layer[e.b]);
      if (to.length && !fwd.some(e => e.b === k)) layer[k] = Math.min(...to) - 1;
    }
    const deepest = Math.max(0, ...layer);
    box.sub.forEach((s, k) => {
      const alone = !es.some(e => e.a === k || e.b === k);
      const [o, i] = ext[k];
      if (alone) layer[k] = o + i ? Math.round(deepest * i / (o + i)) : -1;
      s.layer = layer[k];
    });
    box.es = es;
  }

  // ---- placing: columns inside every area, areas among their siblings ----
  const want = new Float64Array(C).fill(-1);
  const PAD = 2, TITLE = 2, VGAP = 4;
  function arrange(t, most) {
    if (!t.sub) return;
    t.sub.forEach(s => arrange(s, most));
    const score = s => {
      let v = 0, n = 0;
      for (const c of s.members) if (want[c] >= 0) { v += want[c]; n++; }
      return n ? v / n : 1e9;
    };
    const layers = [...new Set(t.sub.map(s => s.layer))].filter(l => l >= 0).sort((a, b) => a - b);
    const cols = [];
    for (const l of layers) {
      const here = t.sub.filter(s => s.layer === l);
      here.forEach(s => { s.score = score(s); });
      here.sort((a, b) => a.score - b.score || b.h * b.w - a.h * a.w);
      const total = here.reduce((s, x) => s + x.h + VGAP, -VGAP);
      const parts = Math.max(1, Math.ceil(total / most));
      let col = [], high = 0;
      for (const s of here) {
        if (col.length && high + s.h > total / parts * 1.08) { cols.push({ items: col, layer: l }); col = []; high = 0; }
        col.push(s); high += s.h + VGAP;
      }
      cols.push({ items: col, layer: l });
    }
    let x = t.up ? PAD : 0;
    const tall = Math.max(0, ...cols.map(c => c.items.reduce((s, i) => s + i.h + VGAP, -VGAP)));
    cols.forEach((col, k) => {
      const wide = Math.max(...col.items.map(i => i.w));
      if (k) {
        const before = new Set(), after = new Set();
        cols.forEach((c, j) => c.items.forEach(s => (j < k ? before : after).add(t.sub.indexOf(s))));
        const nets = new Set(t.es.filter(e => (before.has(e.a) && after.has(e.b)) || (before.has(e.b) && after.has(e.a))).map(e => e.b)).size;
        x += cols[k - 1].layer === col.layer ? 3 : 3 + Math.min(6, Math.round(nets * .35));
      }
      // Each as near to what it deals with as the ones above and below allow.
      let y = 0;
      const free = tall - col.items.reduce((s, i) => s + i.h + VGAP, -VGAP);
      let spent = 0;
      for (const s of col.items) {
        const off = want.length && s.score < 1e9 && s.wantY !== undefined ? s.wantY - y - s.h / 2 : free / (col.items.length + 1);
        const slide = Math.max(0, Math.min(free - spent, Math.round(off)));
        spent += slide; y += slide;
        s.x = x + Math.floor((wide - s.w) / 2); s.y = y + (t.up ? PAD + TITLE : 0);
        y += s.h + VGAP;
      }
      x += wide;
    });
    // What deals with nothing beside it is stacked in a bank underneath.
    const bank = t.sub.filter(s => s.layer < 0).sort((a, b) => b.h - a.h || b.w - a.w);
    let wide = x - (t.up ? PAD : 0), high = tall;
    if (bank.length) {
      const each = bank.reduce((s, b) => s + (b.w + 3) * (b.h + 2), 0);
      const room = Math.max(wide, ...bank.map(b => b.w), Math.round(Math.sqrt(each * 2.5)));
      let bx = 0, by = tall ? tall + VGAP + 1 : 0, row = 0;
      for (const s of bank) {
        if (bx && bx + s.w > room) { bx = 0; by += row + 2; row = 0; }
        s.x = bx + (t.up ? PAD : 0); s.y = by + (t.up ? PAD + TITLE : 0);
        bx += s.w + 3; row = Math.max(row, s.h); wide = Math.max(wide, bx - 3);
      }
      high = by + row;
    }
    t.w = wide + (t.up ? 2 * PAD : 0);
    t.h = high + (t.up ? 2 * PAD + TITLE : 0);
    if (t.up) t.w = Math.max(t.w, 14);
  }
  const settle = (t, x, y) => {
    t.X = x; t.Y = y;
    if (t.sub) t.sub.forEach(s => settle(s, x + s.x, y + s.y));
  };
  const EDGE = 4, FOOT = LABELS ? 26 : 0;
  const area = chips.reduce((s, t) => s + (t.w + 7) * (t.h + VGAP + 1), 0);
  let most = 0, fit = 0;
  for (const f of [.45, .6, .75, .9, 1.1, 1.35, 1.7, 2.2, 3]) {
    const m = Math.sqrt(area * H / W) * f;
    want.fill(-1); arrange(top, m);
    const px = Math.min(11, (W - 24) / (top.w + 2 * EDGE)), py = (H - 24 - FOOT) / (top.h + 2 * EDGE);
    const p = Math.min(px, py, 11) + .6 * Math.min(py, px * 2);
    if (p > fit + .01) { fit = p; most = m; }
  }
  want.fill(-1); arrange(top, most); settle(top, 0, 0);
  for (let round = 0; round < 5; round++) {
    const mid = chips.map(t => t.Y + t.h / 2);
    for (let c = 0; c < C; c++) {
      let v = 0, n = 0;
      for (const u of outs[c]) { v += mid[u.b] * Math.sqrt(u.n); n += Math.sqrt(u.n); }
      for (const u of ins[c]) { v += mid[u.a] * Math.sqrt(u.n); n += Math.sqrt(u.n); }
      want[c] = n ? v / n : -1;
    }
    (function aim(t) {
      if (t.up) {
        const known = t.members.filter(c => want[c] >= 0);
        t.wantY = known.length ? known.reduce((s, c) => s + want[c], 0) / known.length - t.up.Y - (t.up.up ? PAD + TITLE : 0) : undefined;
      }
      if (t.sub) t.sub.forEach(aim);
    })(top);
    arrange(top, most); settle(top, 0, 0);
  }

  // ---- routing on a grid ----
  const GW = top.w + 2 * EDGE, GH = top.h + 2 * EDGE, cells = GW * GH;
  const block = new Uint8Array(cells), toll = new Float32Array(cells);
  const at = (x, y) => y * GW + x;
  for (const t of chips) {
    t.gx = t.X + EDGE; t.gy = t.Y + EDGE;
    for (let y = t.gy - 1; y <= t.gy + t.h; y++) for (let x = t.gx - 1; x <= t.gx + t.w; x++) {
      if (x >= t.gx && x < t.gx + t.w && y >= t.gy && y < t.gy + t.h) block[at(x, y)] = 1;
      else if (x >= 0 && y >= 0 && x < GW && y < GH) toll[at(x, y)] += 1.5;
    }
  }
  for (const b of boxes) if (b.up) {
    const x0 = b.X + EDGE, y0 = b.Y + EDGE;
    for (let x = x0; x < x0 + b.w; x++) {
      toll[at(x, y0)] += 2; toll[at(x, y0 + b.h - 1)] += 2;
      if (x < x0 + 14) toll[at(x, y0 + 1)] += 5;
    }
    for (let y = y0; y < y0 + b.h; y++) { toll[at(x0, y)] += 2; toll[at(x0 + b.w - 1, y)] += 2; }
  }
  // Pins: what a chip uses leaves on the right, in the order the targets lie.
  chips.forEach((t, c) => {
    const list = outs[c].slice().sort((p, q) => chips[p.b].gy + chips[p.b].h / 2 - chips[q.b].gy - chips[q.b].h / 2 || p.b - q.b);
    const slots = t.h - 2, step = list.length > 1 ? Math.min(2, (slots - 1) / (list.length - 1)) : 0;
    const start = t.gy + 1 + (slots - 1 - step * (list.length - 1)) / 2;
    list.forEach((u, k) => { u.py = Math.round(start + step * k); });
  });
  for (const u of uses) u.back = chips[u.a].gx + chips[u.a].w >= chips[u.b].gx;
  const entry = u => {
    const t = chips[u.b], both = ins[u.b].some(v => v.back !== u.back);
    return t.gy + Math.max(1, Math.min(t.h - 2, Math.round(both ? t.h * (u.back ? .75 : .3) : t.h / 2 - .5)));
  };

  const horiz = new Int32Array(cells), vert = new Int32Array(cells);
  const DX = [1, 0, -1, 0], DY = [0, 1, 0, -1];
  const cost = new Float32Array(cells * 4), from = new Int32Array(cells * 4), stamp = new Int32Array(cells * 4), done = new Int32Array(cells * 4);
  const heapK = new Float64Array(cells * 16), heapV = new Int32Array(cells * 16);
  const nets = new Map();
  let run = 0;
  const route = u => {
    const net = u.b * 2 + (u.back ? 1 : 0) + 1, a = chips[u.a], b = chips[u.b];
    let tree = nets.get(net);
    if (!tree) {
      const y = entry(u), x = b.gx - 1;
      tree = { next: new Map(), x0: x, x1: x, y0: y, y1: y, root: at(x, y) };
      tree.next.set(tree.root, -1);
      nets.set(net, tree);
    }
    const sxp = a.gx + a.w, start = at(sxp, u.py);
    run++;
    let n = 0;
    const push = (k, v) => {
      let i = n++;
      while (i) { const p = (i - 1) >> 1; if (heapK[p] <= k) break; heapK[i] = heapK[p]; heapV[i] = heapV[p]; i = p; }
      heapK[i] = k; heapV[i] = v;
    };
    const pop = () => {
      const out = heapV[0], k = heapK[--n], v = heapV[n];
      let i = 0;
      for (;;) {
        let c = 2 * i + 1;
        if (c >= n) break;
        if (c + 1 < n && heapK[c + 1] < heapK[c]) c++;
        if (heapK[c] >= k) break;
        heapK[i] = heapK[c]; heapV[i] = heapV[c]; i = c;
      }
      heapK[i] = k; heapV[i] = v;
      return out;
    };
    const s0 = start * 4;
    cost[s0] = 0; stamp[s0] = run; from[s0] = -1; push(0, s0);
    let end = -1;
    while (n) {
      const s = pop();
      if (done[s] === run) continue;
      done[s] = run;
      const cell = s >> 2, d = s & 3;
      if (tree.next.has(cell)) { end = s; break; }
      const x = cell % GW, y = (cell / GW) | 0;
      for (let e = 0; e < 4; e++) {
        if (e === (d ^ 2)) continue;
        const nx = x + DX[e], ny = y + DY[e];
        if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
        const to = cell + DX[e] + DY[e] * GW;
        if (block[to]) continue;
        const same = e & 1 ? vert : horiz, cross = e & 1 ? horiz : vert;
        let c = 1 + toll[to];
        if (e !== d) c += 3 + (cross[cell] && cross[cell] !== net ? 3 : 0);
        if (tree.next.has(to)) c *= .3;
        else {
          if (same[to] && same[to] !== net) c += 14;
          if (cross[to] && cross[to] !== net) c += 1.2;
          // Leave a track between neighbours.
          const side = e & 1 ? 1 : GW;
          if ((same[to - side] && same[to - side] !== net) || (same[to + side] && same[to + side] !== net)) c += .7;
        }
        const next = to * 4 + e, v = cost[s] + c;
        if (stamp[next] === run && cost[next] <= v) continue;
        stamp[next] = run; cost[next] = v; from[next] = s;
        const hx = nx < tree.x0 ? tree.x0 - nx : nx > tree.x1 ? nx - tree.x1 : 0;
        const hy = ny < tree.y0 ? tree.y0 - ny : ny > tree.y1 ? ny - tree.y1 : 0;
        push(v + (hx + hy) * 1.05, next);
      }
    }
    if (end < 0) { u.path = null; return; }
    const path = [];
    for (let s = end; s >= 0; s = from[s]) path.push(s >> 2);
    path.reverse();
    const join = path[path.length - 1];
    u.joins = tree.next.get(join) !== -1 ? join : -1;
    for (let i = 0; i < path.length - 1; i++) {
      const p = path[i], q = path[i + 1];
      tree.next.set(p, q);
      const flat = Math.abs(p - q) === 1;
      (flat ? horiz : vert)[p] = net; (flat ? horiz : vert)[q] = net;
      const x = p % GW, y = (p / GW) | 0;
      tree.x0 = Math.min(tree.x0, x); tree.x1 = Math.max(tree.x1, x); tree.y0 = Math.min(tree.y0, y); tree.y1 = Math.max(tree.y1, y);
    }
    // On along the bus to the part used.
    for (let p = tree.next.get(join); p >= 0; p = tree.next.get(p)) path.push(p);
    u.path = path;
  };
  // Forward first, strongest first: they get the straight ways.
  uses.filter(u => !u.back).forEach(route);
  uses.filter(u => u.back).forEach(route);

  // ---- drawing ----
  const c = document.createElement('canvas'), ratio = window.devicePixelRatio || 1;
  c.width = W * ratio; c.height = H * ratio; c.style.width = W + 'px'; c.style.height = H + 'px';
  root.appendChild(c);
  const g = c.getContext('2d');
  g.scale(ratio, ratio);
  const ink = DARK
    ? { bg: '#0d1114', area: 'rgba(150,180,200,.045)', silk: 'rgba(190,205,215,.30)', chip: '#232c33', rim: '#8496a3', die: '#3f4e59', text: '#eef2f4', dim: '#93a2ad', wire: [80, 124, 146], strong: [178, 232, 246], back: '#ff8a1f', pin: '#c3ced6' }
    : { bg: '#f7f5ef', area: 'rgba(40,60,80,.035)', silk: 'rgba(40,60,75,.34)', chip: '#ffffff', rim: '#4b5a66', die: '#cbd2d6', text: '#14191e', dim: '#59666f', wire: [138, 172, 192], strong: [12, 60, 96], back: '#d45500', pin: '#38444d' };
  g.fillStyle = ink.bg; g.fillRect(0, 0, W, H);
  // The board is stretched, within reason, to the shape of the page.
  let px = Math.min(11, (W - 24) / GW), py = Math.min(11, (H - 24 - FOOT) / GH);
  px = Math.min(px, py * 1.5); py = Math.min(py, px * 2.7);
  const p = Math.min(px, py);
  const ox = (W - GW * px) / 2, oy = (H - FOOT - GH * py) / 2;
  const PX = x => ox + (x + .5) * px, PY = y => oy + (y + .5) * py;
  const box = (x, y, w, h, r) => { g.beginPath(); g.roundRect(x, y, w, h, r); };

  for (const b of boxes.slice().reverse()) if (b.up) {
    const x = ox + (b.X + EDGE) * px, y = oy + (b.Y + EDGE) * py;
    box(x, y, b.w * px, b.h * py, p * 1.2);
    g.fillStyle = ink.area; g.fill();
    g.strokeStyle = ink.silk; g.lineWidth = 1; g.stroke();
  }

  // Traces. A stretch is as wide as all the uses that run over it.
  const flow = [new Map(), new Map()];
  const seg = (p, q) => (p < q ? p * cells + q : q * cells + p);
  for (const u of uses) if (u.path) {
    const f = flow[+u.back];
    for (let i = 0; i < u.path.length - 1; i++) { const k = seg(u.path[i], u.path[i + 1]); f.set(k, (f.get(k) || 0) + u.n); }
  }
  const total = uses.reduce((s, u) => s + u.n, 0) || 1;
  const peak = Math.max(1, ...ins.map(l => l.reduce((s, u) => s + u.n, 0)));
  const wide = n => Math.max(.8, Math.min(p * 1.05, p * (.06 + Math.pow(n / peak, .55))));
  const pt = k => [PX(k % GW), PY((k / GW) | 0)];
  const trace = pts => {
    // Corners cut at 45 degrees.
    const turn = [pts[0]];
    for (let i = 1; i < pts.length - 1; i++) {
      const [ax, ay] = pts[i - 1], [bx, by] = pts[i], [cx, cy] = pts[i + 1];
      if (Math.abs((bx - ax) * (cy - by) - (by - ay) * (cx - bx)) > 1e-3) turn.push(pts[i]);
    }
    turn.push(pts[pts.length - 1]);
    g.beginPath(); g.moveTo(...turn[0]);
    for (let i = 1; i < turn.length - 1; i++) {
      const [ax, ay] = turn[i - 1], [bx, by] = turn[i], [cx, cy] = turn[i + 1];
      const l1 = Math.hypot(bx - ax, by - ay), l2 = Math.hypot(cx - bx, cy - by), r = Math.min(p * 1.3, l1 / 2, l2 / 2);
      g.lineTo(bx - (bx - ax) / l1 * r, by - (by - ay) / l1 * r);
      g.lineTo(bx + (cx - bx) / l2 * r, by + (cy - by) / l2 * r);
    }
    g.lineTo(...turn[turn.length - 1]);
    g.stroke();
  };
  const shade = n => {
    const t = Math.min(1, Math.pow(n / peak, .42) * 1.15);
    return `rgb(${ink.wire.map((v, i) => Math.round(v + (ink.strong[i] - v) * t)).join()})`;
  };
  g.lineCap = g.lineJoin = 'round';
  for (const back of [false, true]) {
    const list = uses.filter(u => u.path && u.back === back).sort((a, b) => a.n - b.n);
    const f = flow[+back], seen = new Set(), runs = [];
    for (const u of list) {
      let now = null, w = 0;
      for (let i = 0; i < u.path.length - 1; i++) {
        const k = seg(u.path[i], u.path[i + 1]);
        if (seen.has(k)) { now = null; continue; }
        seen.add(k);
        const here = wide(f.get(k));
        if (!now || Math.abs(here - w) > .15) { now = [pt(u.path[i])]; w = here; runs.push({ pts: now, w, n: f.get(k) }); }
        now.push(pt(u.path[i + 1]));
      }
    }
    runs.sort((a, b) => a.n - b.n);
    for (const r of runs) {
      const col = back ? ink.back : shade(r.n);
      // A gap in the ground colour keeps crossing traces apart.
      g.strokeStyle = ink.bg; g.globalAlpha = .75; g.lineWidth = r.w + Math.min(2.4, p * .35); g.lineCap = 'butt'; trace(r.pts);
      g.lineCap = 'round'; g.globalAlpha = 1;
      g.strokeStyle = col; g.lineWidth = back ? Math.max(1.3, r.w) : r.w; trace(r.pts);
    }
    for (const u of list) {
      if (u.joins >= 0) {
        const [x, y] = pt(u.joins);
        g.fillStyle = back ? ink.back : shade(f.get(seg(u.path[u.path.length - 2], u.path[u.path.length - 1])));
        g.beginPath(); g.arc(x, y, Math.max(1.2, wide(u.n) * .9), 0, 7); g.fill();
      }
      if (back) {
        // Arrows on the stretches that run leftwards.
        let len = 0;
        for (let i = 0; i < u.path.length - 1; i++) {
          if (u.path[i + 1] - u.path[i] !== -1) { len = 0; continue; }
          if (++len % 14 !== 5) continue;
          const [x, y] = pt(u.path[i]), r = Math.max(2.6, p * .6);
          g.fillStyle = ink.back;
          g.beginPath(); g.moveTo(x - r, y); g.lineTo(x + r * .6, y - r * .8); g.lineTo(x + r * .6, y + r * .8); g.fill();
        }
      }
    }
  }

  // Chips.
  const size9 = Math.max(8.5, Math.min(12.5, px * 1.55));
  const clip = (s, w) => {
    const fits = v => g.measureText(v).width <= w;
    const tail = s.endsWith('/') ? '/' : '';
    let body = tail ? s.slice(0, -1) : s;
    while (!fits(body + tail) && body.lastIndexOf('/') > 0) body = body.slice(0, body.lastIndexOf('/'));
    if (fits(body + tail)) return body + tail;
    body = body.replace(/(.)\.[a-z]{1,4}$/i, '$1');
    if (fits(body)) return body;
    let n = body.length - 1;
    while (n > 2 && !fits(body.slice(0, n) + '…')) n--;
    return body.slice(0, n) + '…';
  };
  chips.forEach((t, ci) => {
    const x = ox + t.gx * px, y = oy + t.gy * py, w = t.w * px, h = t.h * py;
    // Pins.
    g.strokeStyle = ink.pin; g.lineWidth = Math.max(1, p * .28); g.lineCap = 'butt';
    for (const u of outs[ci]) if (u.path) { g.strokeStyle = u.back ? ink.back : ink.pin; g.beginPath(); g.moveTo(x + w, PY(u.py)); g.lineTo(PX(t.gx + t.w), PY(u.py)); g.stroke(); }
    for (const back of [false, true]) {
      const tree = nets.get(ci * 2 + back + 1);
      if (!tree) continue;
      const [rx, ry] = pt(tree.root);
      g.fillStyle = back ? ink.back : `rgb(${ink.strong})`;
      const r = Math.max(3, p * .65);
      g.beginPath(); g.moveTo(x, ry); g.lineTo(x - r * 1.2, ry - r); g.lineTo(x - r * 1.2, ry + r); g.fill();
      g.strokeStyle = g.fillStyle; g.lineWidth = Math.max(1, p * .25); g.beginPath(); g.moveTo(rx, ry); g.lineTo(x, ry); g.stroke();
    }
    box(x, y, w, h, Math.min(4, p * .6));
    g.fillStyle = ink.chip; g.fill();
    g.strokeStyle = ink.rim; g.lineWidth = 1; g.stroke();
    // The die: one block for each thing inside, as long as its share of the code.
    const inside = (t.all.length === 1 && kids[t.all[0]].length ? kids[t.all[0]] : t.all).map(i => size[i]).sort((a, b) => b - a);
    const head = LABELS ? size9 + 5 : 3, dx = x + 3, dy = y + head, dw = w - 6, dh = h - head - 3;
    if (dh >= 3) {
      g.fillStyle = ink.die;
      (function split(list, x, y, w, h) {
        if (list.length === 1 || w * h < 24) { g.fillRect(x, y, Math.max(.6, w - 1), Math.max(.6, h - 1)); return; }
        const sum = list.reduce((s, v) => s + v, 0);
        let k = 0, part = 0;
        while (k < list.length - 1 && part + list[k] / 2 < sum / 2) part += list[k++];
        k = Math.max(1, k); part = list.slice(0, k).reduce((s, v) => s + v, 0);
        const r = part / sum;
        if (w > h) { split(list.slice(0, k), x, y, w * r, h); split(list.slice(k), x + w * r, y, w * (1 - r), h); }
        else { split(list.slice(0, k), x, y, w, h * r); split(list.slice(k), x, y + h * r, w, h * (1 - r)); }
      })(inside, dx, dy, dw, dh);
    }
    if (LABELS) {
      g.font = `600 ${size9}px -apple-system, sans-serif`; g.textBaseline = 'middle'; g.textAlign = 'left';
      g.fillStyle = ink.text;
      g.fillText(clip(t.name, w - 7), x + 4, y + Math.min(h / 2, size9 / 2 + 3));
    }
  });

  if (LABELS) {
    g.textBaseline = 'middle'; g.textAlign = 'left';
    for (const b of boxes) if (b.up) {
      const x = ox + (b.X + EDGE) * px, y = oy + (b.Y + EDGE) * py;
      g.font = `600 ${size9}px ui-monospace, Menlo, monospace`;
      const s = clip(short(b) + '/', b.w * px - 10);
      g.fillStyle = ink.bg; g.fillRect(x + 6, y - size9 * .6, g.measureText(s).width + 8, size9 * 1.2);
      g.fillStyle = ink.dim; g.fillText(s, x + 10, y);
    }
    const wrong = uses.filter(u => u.back).reduce((s, u) => s + u.n, 0);
    g.font = '12px -apple-system, sans-serif';
    let x = 16; const y = H - 15;
    const key = (col, text) => {
      if (col) { g.strokeStyle = col; g.lineWidth = 3; g.beginPath(); g.moveTo(x, y); g.lineTo(x + 24, y); g.stroke(); x += 30; }
      g.fillStyle = ink.dim; g.fillText(text, x, y); x += g.measureText(text).width + 22;
    };
    key(null, `${nodes[0].name || data.name || ''}   ${C} parts`);
    key(`rgb(${ink.wire.map((v, i) => (v + ink.strong[i]) >> 1)})`, 'uses: leaves a part on the right, enters what it is built on from the left');
    key(ink.back, `runs back: ${(100 * wrong / total).toFixed(wrong / total < .1 ? 1 : 0)}% of ${total.toLocaleString('en')} uses`);
    const inside = links.reduce((s, l) => s + (owner[l[0]] === owner[l[1]] ? l[2] : 0), 0);
    key(null, `wider = more uses; all between parts are drawn, ${inside.toLocaleString('en')} inside a part are not`);
    const lost = uses.filter(u => !u.path).length;
    if (lost) key(null, lost + ' could not be routed');
  }
}
