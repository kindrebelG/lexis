// Growth. Files are placed by their links alone; folders only colour them. So a
// head of one colour means the folders agree with the links, a mixed one that
// they do not. Foundations are at the bottom and what uses them grows upward.
function draw(root, W, H) {
  // ---- files and the links between them
  const unit = new Int32Array(N).fill(-1);
  for (let i = 0; i < N; i++) {
    if (nodes[i].kind === 'module') continue;
    let j = i;
    while (j > 0 && nodes[j].kind !== 'file' && nodes[parent[j]].kind !== 'module') j = parent[j];
    unit[i] = j;
  }
  const ids = [...new Set(unit)].filter(i => i >= 0).sort((a, b) => (paths[a] < paths[b] ? -1 : paths[a] > paths[b] ? 1 : 0));
  const n = ids.length, at = new Map(ids.map((i, k) => [i, k]));
  const uses = new Map(); // from*n+to -> times
  for (const [a, b, t] of links) {
    const x = at.get(unit[a]), y = at.get(unit[b]);
    if (x === undefined || y === undefined || x === y) continue;
    uses.set(x * n + y, (uses.get(x * n + y) || 0) + (t || 1));
  }
  const pairs = [...uses].map(([k, t]) => [Math.floor(k / n), k % n, t]).sort((p, q) => p[0] - q[0] || p[1] - q[1]);
  const adj = Array.from({ length: n }, () => new Map());
  const used = new Float64Array(n);
  for (const [a, b, t] of pairs) {
    const w = Math.sqrt(t);
    adj[a].set(b, (adj[a].get(b) || 0) + w);
    adj[b].set(a, (adj[b].get(a) || 0) + w);
    used[b] += w;
  }

  // ---- communities: Louvain, visiting in path order, so the same every time
  function louvain(graph, self, gamma) {
    const m = graph.length;
    let comm = graph.map((_, i) => i);
    const deg = graph.map((g, i) => { let s = 2 * self[i]; for (const w of g.values()) s += w; return s; });
    const tot = deg.slice(), two = deg.reduce((a, b) => a + b, 0) || 1;
    let moved = true;
    for (let pass = 0; moved && pass < 20; pass++) {
      moved = false;
      for (let i = 0; i < m; i++) {
        const to = new Map();
        for (const [j, w] of graph[i]) to.set(comm[j], (to.get(comm[j]) || 0) + w);
        const was = comm[i];
        tot[was] -= deg[i];
        let best = was, gain = (to.get(was) || 0) - gamma * tot[was] * deg[i] / two;
        for (const [c, w] of to) {
          const g = w - gamma * tot[c] * deg[i] / two;
          if (g > gain + 1e-9 || (g > gain - 1e-9 && c < best)) { best = c; gain = g; }
        }
        tot[best] += deg[i];
        if (best !== was) { comm[i] = best; moved = true; }
      }
    }
    return comm;
  }
  let label = adj.map((_, i) => i);
  {
    let graph = adj, self = new Array(n).fill(0);
    for (let level = 0; level < 6; level++) {
      const comm = louvain(graph, self, 1.0);
      const name = new Map();
      comm.forEach(c => { if (!name.has(c)) name.set(c, name.size); });
      if (name.size === graph.length) break;
      label = label.map(l => name.get(comm[l]));
      const next = Array.from({ length: name.size }, () => new Map()), s = new Array(name.size).fill(0);
      graph.forEach((g, i) => {
        const a = name.get(comm[i]);
        s[a] += self[i];
        for (const [j, w] of g) {
          const b = name.get(comm[j]);
          if (a === b) s[a] += w / 2; else next[a].set(b, (next[a].get(b) || 0) + w);
        }
      });
      graph = next; self = s;
    }
  }
  const groups = new Map();
  const alone = [];
  label.forEach((l, i) => {
    if (!adj[i].size) return alone.push(i);
    if (!groups.has(l)) groups.set(l, []);
    groups.get(l).push(i);
  });
  const heads = [...groups.values()].sort((a, b) => b.length - a.length || a[0] - b[0]).map(files => ({ files }));
  const headOf = new Int32Array(n).fill(-1);
  heads.forEach((h, k) => h.files.forEach(i => { headOf[i] = k; }));
  const K = heads.length;

  // ---- folders, opened until no one group holds too much of the files
  const folderOf = i => { let j = parent[ids[i]]; while (j > 0 && nodes[j].kind !== 'module') j = parent[j]; return Math.max(j, 0); };
  let cut = [{ dir: 0, files: ids.map((_, i) => i), open: true }];
  for (let guard = 0; guard < 60; guard++) {
    const g = cut.filter(c => c.open).sort((a, b) => b.files.length - a.files.length || a.dir - b.dir)[0];
    if (!g || (cut.length >= 7 && g.files.length <= n * .3) || cut.length >= 16) break;
    const parts = new Map();
    for (const i of g.files) {
      let j = folderOf(i);
      if (j !== g.dir) while (parent[j] !== g.dir && j > 0) j = parent[j];
      if (!parts.has(j)) parts.set(j, []);
      parts.get(j).push(i);
    }
    cut.splice(cut.indexOf(g), 1, ...[...parts].map(([dir, files]) => ({ dir, files, open: dir !== g.dir })));
  }
  cut.sort((a, b) => b.files.length - a.files.length || a.dir - b.dir);
  const HUES = DARK ? ['#56b4e9', '#e69f00', '#2fc79b', '#f0e442', '#e08cc0', '#5b7fe8', '#e8e4da']
    : ['#1f8fd1', '#c46a00', '#00875f', '#b0a400', '#b8528e', '#2b3fa8', '#6b4a2b'];
  const GREY = DARK ? '#6d737a' : '#9ca0a5';
  const folder = new Int32Array(n);
  cut.forEach((c, k) => c.files.forEach(i => { folder[i] = k; }));
  const hue = i => HUES[folder[i]] || GREY;
  const dirName = d => (d ? paths[d].split('/').map(decodeURIComponent).join('/') : '(top)');

  // ---- the shape of each head
  const rad = i => 2.6 + Math.min(9, Math.sqrt(size[ids[i]]) / 5.5);
  for (const h of heads) {
    const mine = new Set(h.files), inner = i => [...adj[i]].filter(([j]) => mine.has(j));
    h.edges = pairs.filter(p => mine.has(p[0]) && mine.has(p[1]));
    const und = new Set(h.edges.map(p => Math.min(p[0], p[1]) * n + Math.max(p[0], p[1])));
    const hubness = i => used[i] * 2 + inner(i).reduce((s, x) => s + x[1], 0);
    const hub = h.files.slice().sort((a, b) => hubness(b) - hubness(a) || a - b)[0];
    h.hub = hub;
    // How much more than a tree is it? Links beyond the ones a tree needs, per file.
    h.web = h.files.length >= 5 && und.size / h.files.length > 2.1;
    const pos = new Map();
    h.pos = pos;
    // The stems: every file hangs, as near the hub as it can, on its strongest tie.
    const level = new Map([[hub, 0]]), up = new Map();
    let ring = [hub];
    for (;;) {
      const next = new Map();
      for (const a of ring) for (const [b, w] of inner(a)) {
        if (level.has(b)) continue;
        if (!next.has(b) || w > next.get(b)[1]) next.set(b, [a, w]);
      }
      if (!next.size) {
        const lost = h.files.find(i => !level.has(i));
        if (lost === undefined) break;
        next.set(lost, [hub, 0]);
      }
      for (const [b, [a]] of next) { level.set(b, level.get(a) + 1); up.set(b, a); }
      ring = [...next.keys()];
    }
    h.up = up;
    if (h.web) {
      // A crystal: a hexagonal lattice, the busiest in the middle, then swaps
      // that shorten the links.
      const step = 2 * Math.max(...h.files.map(rad)) * .62 + 13;
      const spots = [];
      const R = Math.ceil(Math.sqrt(h.files.length)) + 2;
      for (let q = -R; q <= R; q++) for (let r = -R; r <= R; r++) {
        const x = step * (q + r / 2), y = step * r * .866;
        spots.push([x, y, Math.hypot(x, y * 1.12), Math.atan2(y, x)]);
      }
      spots.sort((a, b) => a[2] - b[2] || a[3] - b[3]);
      const order = h.files.slice().sort((a, b) => hubness(b) - hubness(a) || a - b);
      order.forEach((i, k) => pos.set(i, [spots[k][0], spots[k][1]]));
      const near = new Map(order.map(i => [i, inner(i)]));
      const cost = (i, p, skip) => near.get(i).reduce((s, [j, w]) => { if (j === skip) return s; const q = pos.get(j); return s + w * Math.hypot(p[0] - q[0], p[1] - q[1]); }, 0);
      for (let pass = 0; pass < (order.length > 90 ? 3 : 6); pass++) {
        for (let a = 0; a < order.length; a++) for (let b = a + 1; b < order.length; b++) {
          const i = order[a], j = order[b], p = pos.get(i), q = pos.get(j);
          if (cost(i, q, j) + cost(j, p, i) < cost(i, p, j) + cost(j, q, i) - .5) { pos.set(i, q); pos.set(j, p); }
        }
      }
    } else {
      // A fan: branches open upward from the hub, each as wide as what it carries.
      const under = new Map(h.files.map(i => [i, []]));
      for (const [b, a] of up) under.get(a).push(b);
      const weight = new Map(), measure = i => {
        const k = under.get(i);
        const w = k.length ? k.reduce((s, c) => s + measure(c), 0) : 1;
        weight.set(i, w); return w;
      };
      measure(hub);
      const small = h.files.length;
      const span = Math.PI * Math.min(1.75, .55 + small / 30);
      const angle = new Map();
      const spread = (i, a0, a1) => {
        angle.set(i, (a0 + a1) / 2);
        // Heaviest in the middle, lighter to either side.
        const k = under.get(i).slice().sort((a, b) => weight.get(b) - weight.get(a) || a - b);
        const row = [];
        k.forEach((c, j) => (j % 2 ? row.push(c) : row.unshift(c)));
        let a = a0;
        for (const c of row) { const s = (a1 - a0) * weight.get(c) / weight.get(i); spread(c, a, a + s); a += s; }
      };
      spread(hub, -Math.PI / 2 - span / 2, -Math.PI / 2 + span / 2);
      let r = 0;
      const deepest = Math.max(...level.values());
      pos.set(hub, [0, 0]);
      for (let d = 1; d <= deepest; d++) {
        const row = h.files.filter(i => level.get(i) === d).sort((a, b) => angle.get(a) - angle.get(b) || a - b);
        const need = row.reduce((s, i) => s + 2 * rad(i) + 3, 0);
        const tiers = Math.max(1, Math.min(3, Math.ceil(need / (span * (r + 34)))));
        const base = Math.max(r + 30, need / tiers / span);
        row.forEach((i, k) => {
          const rr = base + (k % tiers) * 15;
          pos.set(i, [rr * Math.cos(angle.get(i)), rr * Math.sin(angle.get(i))]);
        });
        r = base + (tiers - 1) * 15;
      }
    }
    // Centre on the middle of its box; the circle around it is what keeps room.
    let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9;
    for (const [i, [x, y]] of pos) { const q = rad(i); x0 = Math.min(x0, x - q); x1 = Math.max(x1, x + q); y0 = Math.min(y0, y - q); y1 = Math.max(y1, y + q); }
    const cx = (x0 + x1) / 2, cy = (y0 + y1) / 2;
    for (const p of pos.values()) { p[0] -= cx; p[1] -= cy; }
    h.w = x1 - x0 + 22; h.h = y1 - y0 + 14;
  }

  // ---- which head stands on which
  const flow = new Map(); // user*K+used -> count of uses
  let inside = 0, all = 0;
  for (const [a, b, t] of pairs) {
    all += t;
    const x = headOf[a], y = headOf[b];
    if (x === y) inside += t; else flow.set(x * K + y, (flow.get(x * K + y) || 0) + t);
  }
  const stems = [...flow].map(([k, t]) => ({ a: Math.floor(k / K), b: k % K, t })).sort((p, q) => q.t - p.t || p.a - q.a || p.b - q.b);
  // An order from foundations to users that lets as few uses as it can run
  // against it: move one head at a time to its best place until none helps.
  const net = (i, j) => flow.get(i * K + j) || 0;
  const order = heads.map((_, i) => i).sort((i, j) => {
    const lean = h => stems.reduce((s, e) => s + (e.a === h ? e.t : 0) - (e.b === h ? e.t : 0), 0);
    return lean(i) - lean(j) || i - j;
  });
  for (let pass = 0, moved = true; moved && pass < 30; pass++) {
    moved = false;
    for (let h = 0; h < K; h++) {
      const from = order.indexOf(h);
      order.splice(from, 1);
      // cost of standing at p: uses of those above (by h) plus uses of h by those below
      let c = 0;
      for (const o of order) c += net(h, o);
      let best = c, where = 0, here = from === 0 ? c : Infinity;
      for (let p = 0; p < order.length; p++) {
        c += net(order[p], h) - net(h, order[p]);
        if (p + 1 === from) here = c;
        if (c < best) { best = c; where = p + 1; }
      }
      if (best < here) { order.splice(where, 0, h); moved = true; }
      else order.splice(from, 0, h);
    }
  }
  const rank = new Int32Array(K);
  order.forEach((h, p) => { rank[h] = p; });
  stems.forEach(e => { e.back = rank[e.a] < rank[e.b]; });
  // ---- room: heads are set down from the foundations up, each above what it is
  // chiefly built on and as near to its partners as there is space. The largest
  // scale at which all of them fit is the one drawn.
  const headerH = LABELS ? 72 : 10, footH = LABELS ? 42 : 10, pad = 30;
  const areaW = W - 24, areaH = H - headerH - footH;
  // Heads that no stem reaches stand apart, after the others.
  const bound = new Set(stems.flatMap(e => [e.a, e.b]));
  const seq = order.filter(h => bound.has(h)).concat(order.filter(h => !bound.has(h)).sort((a, b) => a - b));
  const footing = heads.map((_, i) => stems.filter(e => !e.back && e.a === i).slice(0, 3));
  function pack(s) {
    const aw = areaW / s, ah = areaH / s, out = [];
    const step = Math.max(aw, ah) / 90;
    for (const h of seq) {
      const w = Math.max(heads[h].w, 112 / s), hh = heads[h].h + pad / s;
      if (w > aw || hh > ah) return null;
      let best = null, cost = Infinity;
      for (let y = ah - hh / 2; y >= hh / 2 - .01; y -= step) {
        let low = true;
        for (const e of footing[h]) {
          const o = out[e.b];
          if (o && y > o.y - 22 - Math.min(o.hh, hh) * .2) low = false;
        }
        if (!low) continue;
        for (let k = 0, x = w / 2; x <= aw - w / 2 + .01; k++, x += step) {
          let free = true;
          for (const o of out) if (o && Math.abs(o.x - x) < (o.w + w) / 2 + 26 && Math.abs(o.y - y) < (o.hh + hh) / 2 + 6) { free = false; break; }
          if (!free) continue;
          let c = 0, sum = 0;
          for (const e of stems) {
            const j = e.a === h ? e.b : e.b === h ? e.a : -1;
            if (j < 0 || !out[j]) continue;
            c += e.t * (Math.abs(out[j].x - x) + Math.abs(out[j].y - y) * .9); sum += e.t;
          }
          // near partners; else near the middle and low down
          c = (sum ? c / sum : 0) + Math.abs(x - aw / 2) * (sum ? .15 : .5) + (ah - y) * (sum ? .25 : bound.has(h) ? .6 : .05);
          if (c < cost) { cost = c; best = { x, y, w, hh }; }
        }
      }
      if (!best) return null;
      out[h] = best;
    }
    return out;
  }
  let lo = .05, hi = 2.1, spots = null, scale = lo;
  for (let it = 0; it < 11; it++) {
    const mid = it ? (lo + hi) / 2 : hi;
    const p = pack(mid);
    if (p) { lo = scale = mid; spots = p; if (!it) break; } else hi = mid;
  }
  if (!spots) spots = pack(scale) || heads.map((h, i) => ({ x: i * 40, y: 40, w: h.w, hh: h.h }));
  const hx = spots.map(o => o.x), hy = spots.map(o => o.y);
  let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9;
  for (const o of spots) { x0 = Math.min(x0, o.x - o.w / 2); x1 = Math.max(x1, o.x + o.w / 2); y0 = Math.min(y0, o.y - o.hh / 2); y1 = Math.max(y1, o.y + o.hh / 2); }
  // Sideways there is often room to spare: spread into it, which moves no head
  // past another.
  const wide = Math.max(1, Math.min(1.7, areaW / ((x1 - x0) * scale)));
  const ox = W / 2 - (x0 + x1) / 2 * scale * wide, oy = headerH + areaH / 2 - (y0 + y1) / 2 * scale;
  const X = i => ox + hx[i] * scale * wide, Y = i => oy + (hy[i] - pad / scale / 2) * scale;
  const spot = i => { const h = headOf[i], p = heads[h].pos.get(i); return [X(h) + p[0] * scale, Y(h) + p[1] * scale]; };

  // ---- paint
  const ratio = window.devicePixelRatio || 1;
  const cv = document.createElement('canvas');
  cv.width = W * ratio; cv.height = H * ratio; cv.style.width = W + 'px'; cv.style.height = H + 'px';
  root.appendChild(cv);
  const g = cv.getContext('2d');
  g.scale(ratio, ratio);
  g.lineCap = 'round'; g.lineJoin = 'round';
  const BG = DARK ? '#101214' : '#fbfaf7', INK = DARK ? '#e4e6e8' : '#22262a', DIM = DARK ? '#8d949c' : '#686e74';
  const WOOD = DARK ? '176,190,170' : '92,108,88';
  const RED = DARK ? '#ff5a45' : '#d0301c';

  // the stems between heads, under everything
  const most = stems.length ? stems[0].t : 1;
  const main = new Map(); // each head's strongest footing
  for (const e of stems) if (!e.back && !main.has(e.a)) main.set(e.a, e);
  const thick = t => Math.max(.7, Math.sqrt(t / most) * Math.min(17, 9 + 6 * scale) * Math.min(1.2, scale));
  const curve = e => {
    const A = [X(e.a), Y(e.a)], B = [X(e.b), Y(e.b)];
    const a = spot(heads[e.a].hub), b = spot(heads[e.b].hub);
    const p = [(A[0] + a[0]) / 2, (A[1] + a[1]) / 2], q = [(B[0] + b[0]) / 2, (B[1] + b[1]) / 2];
    const dy = q[1] - p[1];
    if (e.back && Math.abs(dy) < 60) { // side by side and against the grain: sag under
      const lift = Math.min(130, 30 + Math.abs(q[0] - p[0]) * .2);
      return [p, [p[0], p[1] + lift], [q[0], q[1] + lift], q];
    }
    const bow = e.back ? (p[0] < W / 2 ? -90 : 90) : 0;
    const inY = y => Math.max(headerH, Math.min(H - footH, y));
    return [p, [p[0] + bow, inY(p[1] + dy * .55)], [q[0] + bow, inY(q[1] - dy * .55)], q];
  };
  const bez = (c, t) => [0, 1].map(k => (1 - t) ** 3 * c[0][k] + 3 * (1 - t) ** 2 * t * c[1][k] + 3 * (1 - t) * t * t * c[2][k] + t ** 3 * c[3][k]);
  // A stem is wide where it is used and thin where it reaches the user.
  const ribbon = (c, w0, w1) => {
    const L = [], R = [];
    for (let s = 0; s <= 28; s++) {
      const t = s / 28, p = bez(c, t), q = bez(c, Math.min(1, t + .01)), o = bez(c, Math.max(0, t - .01));
      const dx = q[0] - o[0], dy = q[1] - o[1], d = Math.hypot(dx, dy) || 1, w = (w0 + (w1 - w0) * t) / 2;
      L.push([p[0] - dy / d * w, p[1] + dx / d * w]); R.push([p[0] + dy / d * w, p[1] - dx / d * w]);
    }
    g.beginPath();
    L.concat(R.reverse()).forEach((p, k) => (k ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1])));
    g.closePath(); g.fill();
  };
  for (const e of stems.slice().reverse()) {
    const c = curve(e), w = thick(e.t);
    e.c = c;
    if (e.back) {
      g.strokeStyle = RED; g.globalAlpha = .34 + .62 * Math.sqrt(e.t / most);
      g.lineWidth = Math.max(.9, w * .4); g.setLineDash([5, 4]);
      g.beginPath(); g.moveTo(...c[0]); g.bezierCurveTo(...c[1], ...c[2], ...c[3]); g.stroke();
      g.setLineDash([]);
    } else {
      const is = main.get(e.a) === e;
      g.globalAlpha = 1;
      g.fillStyle = `rgba(${WOOD},${is ? .5 : .09 + .2 * Math.sqrt(e.t / most)})`;
      ribbon(c, Math.max(.6, w * .28), w);
    }
  }
  g.globalAlpha = 1;

  // inside each head
  for (const h of heads) {
    const count = h.edges.length;
    // every link inside the head that is not a stem
    g.lineWidth = Math.max(.5, .65 * Math.min(1.4, scale));
    const faint = Math.max(.1, Math.min(.5, 14 / Math.sqrt(count + 1) / 7));
    for (const [a, b] of h.edges) {
      const stem = h.up.get(a) === b || h.up.get(b) === a;
      if (stem) continue;
      const p = spot(a), q = spot(b);
      g.strokeStyle = hue(b); g.globalAlpha = h.web ? Math.min(.6, faint * 1.5) : faint;
      g.beginPath(); g.moveTo(...p);
      if (h.web) g.lineTo(...q);
      else { // bend toward the root of the fan, as a tendril would
        const o = spot(h.hub), mx = (p[0] + q[0]) / 2, my = (p[1] + q[1]) / 2;
        g.quadraticCurveTo(mx + (o[0] - mx) * .35, my + (o[1] - my) * .35, ...q);
      }
      g.stroke();
    }
    g.globalAlpha = 1;
    // the stems, thicker the more they carry
    const carry = new Map(h.files.map(i => [i, 1]));
    const far = i => { let d = 0; while (h.up.has(i)) { i = h.up.get(i); d++; } return d; };
    const outward = h.files.slice().sort((a, b) => far(b) - far(a) || a - b);
    for (const i of outward) if (h.up.has(i)) carry.set(h.up.get(i), carry.get(h.up.get(i)) + carry.get(i));
    for (const i of outward) {
      const a = h.up.get(i);
      if (a === undefined || !adj[i].has(a)) continue;
      const p = spot(a), q = spot(i);
      g.strokeStyle = h.web ? hue(i) : `rgba(${WOOD},.85)`;
      g.globalAlpha = h.web ? .45 : 1;
      g.lineWidth = Math.min(7, .5 + Math.sqrt(carry.get(i)) * .75) * Math.min(1.5, scale) * (h.web ? .6 : 1);
      g.beginPath(); g.moveTo(...p);
      if (h.web) g.lineTo(...q);
      else {
        const o = spot(h.hub), rp = Math.hypot(p[0] - o[0], p[1] - o[1]), rq = Math.hypot(q[0] - o[0], q[1] - o[1]);
        const aq = Math.atan2(q[1] - o[1], q[0] - o[0]);
        const m = (rp + rq) / 2;
        if (rp < 1) g.quadraticCurveTo(o[0] + Math.cos(aq) * m, o[1] + Math.sin(aq) * m, ...q);
        else g.bezierCurveTo(o[0] + (p[0] - o[0]) / rp * m, o[1] + (p[1] - o[1]) / rp * m, o[0] + Math.cos(aq) * m, o[1] + Math.sin(aq) * m, ...q);
      }
      g.stroke();
    }
    g.globalAlpha = 1;
    // the files: buds on a fan, cells of a crystal
    for (const i of h.files.slice().sort((a, b) => a - b)) {
      const [x, y] = spot(i), r = Math.max(1.8, rad(i) * scale);
      g.fillStyle = hue(i); g.strokeStyle = BG; g.lineWidth = Math.min(1.6, r * .35);
      g.beginPath();
      if (h.web) for (let k = 0; k < 6; k++) { const a = Math.PI / 6 + k * Math.PI / 3; g[k ? 'lineTo' : 'moveTo'](x + Math.cos(a) * r * 1.12, y + Math.sin(a) * r * 1.12); }
      else g.arc(x, y, r, 0, 7);
      g.closePath(); g.fill(); g.stroke();
      if (i === h.hub && h.files.length >= 5) { g.strokeStyle = INK; g.lineWidth = 1.4; g.beginPath(); g.arc(x, y, r + 3, 0, 7); g.stroke(); }
    }
  }

  // files nothing ties to anything lie on the ground as seeds
  if (alone.length) {
    const per = Math.ceil(Math.sqrt(alone.length * 2.5)), y0 = H - footH - 4;
    alone.sort((a, b) => folder[a] - folder[b] || a - b).forEach((i, k) => {
      g.fillStyle = hue(i); g.globalAlpha = .55;
      g.beginPath(); g.arc(16 + (k % per) * 6, y0 - Math.floor(k / per) * 6, 1.7, 0, 7); g.fill();
    });
    g.globalAlpha = 1;
    alone.top = y0 - Math.floor((alone.length - 1) / per) * 6;
  }
  if (!LABELS) return;

  // ---- words
  const text = (s, x, y, color, font, align) => {
    g.font = font; g.textAlign = align || 'left'; g.lineWidth = 3; g.strokeStyle = BG;
    g.strokeText(s, x, y); g.fillStyle = color; g.fillText(s, x, y);
  };
  const F = w => `${w || 400} 11px -apple-system, sans-serif`;
  const pct = (a, b) => Math.round(100 * a / (b || 1)) + '%';
  const short = d => { const s = dirName(d).split('/'); if (s.length > 1 && s[s.length - 1] === 'src') s.pop(); return s.slice(-2).join('/'); };
  // how far the folders agree with the links
  let agree = 0, tied = 0;
  for (const h of heads) {
    const c = new Map();
    for (const i of h.files) c.set(folderOf(i), (c.get(folderOf(i)) || 0) + 1);
    const c2 = new Map();
    for (const i of h.files) c2.set(folder[i], (c2.get(folder[i]) || 0) + 1);
    const best = [...c2].sort((a, b) => b[1] - a[1] || a[0] - b[0])[0];
    h.lead = best[0]; h.share = best[1] / h.files.length;
    agree += best[1]; tied += h.files.length;
  }
  const backT = stems.filter(e => e.back).reduce((s, e) => s + e.t, 0);
  text(data.name || 'repository', 14, 20, INK, '600 15px -apple-system, sans-serif');
  text(`${plural(n, 'file')} grouped by their links into ${plural(K, 'head')}  ·  ${pct(inside, all)} of uses stay inside a head  ·  ${pct(agree, tied)} of files share their head’s main folder`
    + `  ·  ${backT ? pct(backT, all) + ' of uses run back downhill' : 'none run back'}`, 14, 37, DIM, F());
  text(`Upward = built on what is below.  Stem = all uses between two heads, width by count (${plural(all - inside, 'use')} in ${plural(stems.length, 'stem')}); red dashed = against the grain.  Fan = near a tree, crystal = web.`, 14, 50, DIM, F());
  text(`Name under a head: its main folder, and that folder’s share of it.  Ringed file = the head’s busiest.`, 14, 63, DIM, F());
  const taken = [];
  heads.forEach((h, k) => {
    const where = short(cut[h.lead].dir), hub = decodeURIComponent(paths[ids[h.hub]].split('/').pop());
    const a = h.share > .995 ? where : `${where} ${pct(h.share, 1)}`;
    const wide = h.w * scale;
    g.font = F(600);
    if (h.files.length < 3 && K > 10) return;
    const two = `${hub} · ${plural(h.files.length, 'file')}`;
    let y = Y(k) + h.h * scale / 2 + 6;
    const half = Math.max(g.measureText(a).width, g.measureText(two).width * .92) / 2;
    const x = Math.max(half + 4, Math.min(W - half - 4, X(k)));
    for (let tries = 0; tries < 4 && taken.some(t => Math.abs(t[0] - x) < t[2] + half && Math.abs(t[1] - y) < 25); tries++) y += 13;
    if (taken.some(t => Math.abs(t[0] - x) < t[2] + half && Math.abs(t[1] - y) < 25)) return;
    taken.push([x, y, half]);
    text(a, x, y, HUES[h.lead] || DIM, F(600), 'center');
    text(two, x, y + 12, DIM, F(), 'center');
  });
  // counts on the heaviest stems
  for (const e of stems.filter(e => !e.back).slice(0, 4).concat(stems.filter(e => e.back).slice(0, 3))) {
    // where the stem is in the open
    const t = [.5, .4, .6, .3, .7, .22, .78].find(t => { const [x, y] = bez(e.c, t); return !heads.some((h, k) => Math.abs(x - X(k)) < h.w * scale / 2 - 4 && Math.abs(y - Y(k)) < h.h * scale / 2 + 18); });
    if (t === undefined) continue;
    { const [x, y] = bez(e.c, t); if (taken.some(k => Math.abs(k[0] - x) < k[2] + 14 && y > k[1] - 16 && y < k[1] + 22)) continue; taken.push([x, y, 16]); }
    const [x, y] = bez(e.c, t);
    text(e.t.toLocaleString('en'), x, y + 4, e.back ? RED : DIM, F(), 'center');
  }
  // key: folder colours, and how much of each folder sits in one head
  let x = 14;
  const y = H - 10;
  if (alone.length) text(`${plural(alone.length, 'file')} with no links`, 14, alone.top - 8, DIM, F());
  text('folder (share held by its main head):', x, y, DIM, F()); x += g.measureText('folder (share held by its main head):').width + 12;
  for (let k = 0; k < Math.min(cut.length, HUES.length); k++) {
    const c = new Map();
    let t = 0;
    for (const i of cut[k].files) if (headOf[i] >= 0) { c.set(headOf[i], (c.get(headOf[i]) || 0) + 1); t++; }
    const s = `${short(cut[k].dir)} ${t ? pct(Math.max(...c.values()), t) : '–'}`;
    g.font = F();
    if (x + g.measureText(s).width + 16 > W - 4) break;
    g.fillStyle = HUES[k]; g.beginPath(); g.arc(x + 4, y - 4, 4.5, 0, 7); g.fill();
    text(s, x + 12, y, INK, F());
    x += g.measureText(s).width + 28;
  }
  if (cut.length > HUES.length && x < W - 90) { g.fillStyle = GREY; g.beginPath(); g.arc(x + 4, y - 4, 4.5, 0, 7); g.fill(); text(`${cut.length - HUES.length} more`, x + 12, y, DIM, F()); }
}
