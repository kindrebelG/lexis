// The woven matrix. Every file is one thread, running once across (who uses) and
// once down (who is used), in the same order. A knot says: this row uses that
// column. Folders are kept together and laid in the direction of use, so parts
// are squares on the diagonal, what many rest on is a stripe at the right, and
// the lower left half stays bare unless something is used against the direction.
function draw(root, W, H) {
  // ---------- threads and ties
  const isFolder = i => nodes[i].kind === 'module';
  const isFile = i => !isFolder(i) && (i === 0 || isFolder(parent[i]));
  const fileOf = new Int32Array(N).fill(-1);
  for (let i = 0; i < N; i++) fileOf[i] = isFile(i) ? i : i && !isFolder(i) ? fileOf[parent[i]] : -1;
  const pairs = new Map();
  for (const [a, b, n] of links) {
    const u = fileOf[a], v = fileOf[b];
    if (u < 0 || v < 0 || u === v) continue;
    pairs.set(u * N + v, (pairs.get(u * N + v) || 0) + n);
  }
  const ties = [...pairs].map(([k, n]) => ({ a: Math.floor(k / N), b: k % N, n }));
  const degree = new Float64Array(N);
  for (const t of ties) { degree[t.a]++; degree[t.b]++; }
  const holds = new Int32Array(N);
  for (let i = N - 1; i >= 0; i--) { if (isFile(i)) holds[i] = 1; if (i) holds[parent[i]] += holds[i]; }

  // ---------- order: inside every folder, users first and what they rest on last
  const between = new Map();
  for (const t of ties) {
    let a = t.a, b = t.b;
    const meet = common(a, b);
    while (parent[a] !== meet) a = parent[a];
    while (parent[b] !== meet) b = parent[b];
    if (!between.has(meet)) between.set(meet, new Map());
    const m = between.get(meet), k = a * N + b;
    m.set(k, (m.get(k) || 0) + Math.sqrt(t.n));
  }
  function arrange(box) {
    const ids = kids[box].filter(c => holds[c]), k = ids.length;
    if (k < 2) return ids;
    const at = new Map(ids.map((c, i) => [c, i]));
    const out = ids.map(() => new Map()), into = ids.map(() => new Map());
    for (const [key, w] of between.get(box) || []) {
      const a = at.get(Math.floor(key / N)), b = at.get(key % N);
      out[a].set(b, w); into[b].set(a, w);
    }
    const tied = [], loose = [];
    ids.forEach((_, i) => (out[i].size || into[i].size ? tied : loose).push(i));
    // A first order with little pointing back (Eades), then each one moved to
    // the place where least points back.
    const left = new Set(tied), head = [], rear = [];
    const sum = m => { let s = 0; for (const [j, w] of m) if (left.has(j)) s += w; return s; };
    while (left.size) {
      let pick = -1, end = false, best = -Infinity;
      for (const i of left) {
        const o = sum(out[i]), n = sum(into[i]);
        if (!o) { pick = i; end = true; break; }
        if (!n) { pick = i; end = false; break; }
        if (o - n > best) { best = o - n; pick = i; }
      }
      left.delete(pick);
      end ? rear.unshift(pick) : head.push(pick);
    }
    const order = head.concat(rear);
    for (let pass = 0; pass < 6; pass++) {
      let moved = false;
      for (const i of tied) {
        const from = order.indexOf(i);
        order.splice(from, 1);
        let cost = 0;
        for (const w of into[i].values()) cost += w;   // placed first: all who use it come after
        let best = cost, to = 0, here = from === 0 ? cost : 0;
        for (let p = 0; p < order.length; p++) {
          const j = order[p];
          cost += (out[i].get(j) || 0) - (into[i].get(j) || 0);
          if (p + 1 === from) here = cost;
          if (cost < best - 1e-9) { best = cost; to = p + 1; }
        }
        if (best < here - 1e-9) { order.splice(to, 0, i); moved = true; } else order.splice(from, 0, i);
      }
      if (!moved) break;
    }
    // Keep those directions, and among the orders that do, keep a user close to
    // what it uses; what many here rest on waits for the end.
    const place = []; order.forEach((i, p) => { place[i] = p; });
    const waits = tied.map(() => 0), wait = new Map(tied.map(i => [i, 0]));
    for (const i of tied) for (const j of out[i].keys()) if (place[j] > place[i]) wait.set(j, wait.get(j) + 1);
    const shared = i => into[i].size >= Math.max(3, tied.length * .3) && into[i].size > 1.5 * out[i].size;
    const ready = tied.filter(i => !wait.get(i)), done = [], when = new Map();
    while (ready.length) {
      let best = 0, score = null;
      ready.forEach((i, r) => {
        let near = -1;
        for (const j of into[i].keys()) if (when.has(j)) near = Math.max(near, when.get(j));
        const s = shared(i) ? [0, -into[i].size, -place[i]] : [1, near, -place[i]];
        if (!score || s[0] > score[0] || (s[0] === score[0] && (s[1] > score[1] || (s[1] === score[1] && s[2] > score[2])))) { score = s; best = r; }
      });
      const i = ready.splice(best, 1)[0];
      when.set(i, done.length); done.push(i);
      for (const j of out[i].keys()) if (place[j] > place[i]) { wait.set(j, wait.get(j) - 1); if (!wait.get(j)) ready.push(j); }
    }
    // What nothing beside it uses or needs lies first, out of the way.
    return loose.concat(done).map(i => ids[i]);
  }
  const threads = [], span = new Map();
  (function walk(i) {
    const from = threads.length;
    if (isFile(i)) threads.push(i);
    else arrange(i).forEach(walk);
    span.set(i, [from, threads.length]);
  })(0);
  const T = threads.length;
  const pos = new Int32Array(N).fill(-1);
  threads.forEach((f, p) => { pos[f] = p; });

  // ---------- real circles among files (Tarjan)
  const uses = threads.map(() => []);
  for (const t of ties) uses[pos[t.a]].push(pos[t.b]);
  const loop = new Int32Array(T).fill(-1), loops = [];
  {
    const num = new Int32Array(T), low = new Int32Array(T), stack = [], on = new Uint8Array(T);
    let c = 0;
    for (let s = 0; s < T; s++) {
      if (num[s]) continue;
      const todo = [[s, 0]];
      while (todo.length) {
        const f = todo[todo.length - 1], v = f[0];
        if (!f[1] && !num[v]) { num[v] = low[v] = ++c; stack.push(v); on[v] = 1; }
        if (f[1] < uses[v].length) {
          const u = uses[v][f[1]++];
          if (!num[u]) todo.push([u, 0]); else if (on[u]) low[v] = Math.min(low[v], num[u]);
        } else {
          todo.pop();
          if (todo.length) { const p = todo[todo.length - 1][0]; low[p] = Math.min(low[p], low[v]); }
          if (low[v] === num[v]) {
            const part = [];
            let u; do { u = stack.pop(); on[u] = 0; part.push(u); } while (u !== v);
            if (part.length > 1) { part.forEach(x => { loop[x] = loops.length; }); loops.push(part); }
          }
        }
      }
    }
  }

  // ---------- the parts named and coloured: folders, opened from the largest on
  let groups = kids[0].filter(c => holds[c]);
  if (!groups.length) groups = [0];
  for (;;) {
    const big = groups.filter(g => isFolder(g) && kids[g].some(c => isFolder(c) && holds[c]) && kids[g].filter(isFile).length <= Math.max(1, kids[g].filter(c => isFolder(c) && holds[c]).length) && (holds[g] > T * .22 || groups.length < 5))
      .sort((a, b) => holds[b] - holds[a])
      .find(g => groups.length + kids[g].filter(c => holds[c]).length - 1 <= 22)
      // A folder holding nothing but folders is only a shelf; name what is on it.
      ?? groups.find(g => isFolder(g) && kids[g].filter(c => holds[c]).length > 1 && !kids[g].some(c => isFile(c))
        && holds[g] > T * .1 && groups.length + kids[g].filter(c => holds[c]).length - 1 <= 26);
    if (big === undefined) break;
    groups.splice(groups.indexOf(big), 1, ...kids[big].filter(c => holds[c]));
  }
  groups.sort((a, b) => span.get(a)[0] - span.get(b)[0]);
  const groupAt = new Int32Array(T).fill(-1);
  groups.forEach((g, k) => { const [s, e] = span.get(g); for (let p = s; p < e; p++) groupAt[p] = k; });

  // ---------- paper
  const ink = DARK
    ? { bg: '#111317', cloth: '#171a20', warp: 'rgba(214,220,232,.050)', weft: 'rgba(214,220,232,.050)', text: '#e3e5ea', dim: '#969dab', line: 'rgba(220,226,240,.26)', back: '#ff8a3d', spine: 'rgba(230,235,245,.5)',
        dye: ['#63a8ee', '#e397c8', '#4fc7b0', '#b39cf5', '#c9d2e0', '#8fdcf2'] }
    : { bg: '#f7f4ec', cloth: '#fffdf7', warp: 'rgba(70,55,30,.065)', weft: 'rgba(70,55,30,.065)', text: '#23252b', dim: '#666a73', line: 'rgba(50,45,35,.34)', back: '#d24a00', spine: 'rgba(40,40,45,.45)',
        dye: ['#1d5fae', '#9c3d7a', '#00796b', '#6c47b5', '#4a5568', '#117a9c'] };
  const dye = k => ink.dye[((k % ink.dye.length) + ink.dye.length) % ink.dye.length];

  const ratio = window.devicePixelRatio || 1;
  const cv = document.createElement('canvas');
  cv.width = W * ratio; cv.height = H * ratio; cv.style.width = W + 'px'; cv.style.height = H + 'px';
  root.textContent = ''; root.appendChild(cv);
  const g = cv.getContext('2d');
  g.scale(ratio, ratio);
  g.fillStyle = ink.bg; g.fillRect(0, 0, W, H);

  const M = 22;
  const LEFT = LABELS ? Math.min(230, W * .19) : M, RIGHT = LABELS ? Math.min(280, W * .23) : M, TOP = LABELS ? 40 : M;
  const S = Math.floor(Math.max(100, Math.min(H - TOP - M, W - LEFT - RIGHT)));
  const X = LABELS ? Math.round(LEFT + Math.max(0, W - LEFT - RIGHT - S) / 2) : Math.round((W - S) / 2), Y = LABELS ? TOP : Math.round((H - S) / 2);

  // A thread is as broad as its file is tied, so bare files take little cloth.
  const broad = threads.map(f => degree[f] ? 1 + Math.sqrt(degree[f]) * .55 : .45);
  // Parts stand a little apart, like the stripes of a cloth.
  const gap = threads.map(() => 0);
  let gaps = 0;
  for (let p = 1; p < T; p++) if (groupAt[p] !== groupAt[p - 1]) { gap[p] = Math.min(4, S / 220); gaps += gap[p]; }
  const unit = (S - gaps) / (broad.reduce((s, x) => s + x, 0) || 1);
  const lo = new Float64Array(T), wide = new Float64Array(T);
  for (let p = 0, at = 0; p < T; p++) { at += gap[p]; lo[p] = at; wide[p] = broad[p] * unit; at += wide[p]; }
  const end = p => lo[p] + wide[p];
  const box = n => { const [s, e] = span.get(n); return [lo[s], end(e - 1)]; };

  // ---------- cloth: every thread, faintly, both ways, dyed by its part, so
  // that the parts cross like the colours of a plaid
  g.fillStyle = ink.cloth; g.fillRect(X, Y, S, S);
  groups.forEach((n, k) => {
    const [a, b] = box(n);
    g.globalAlpha = DARK ? .028 : .03; g.fillStyle = dye(k);
    g.fillRect(X, Y + a, S, b - a); g.fillRect(X + a, Y, b - a, S);
  });
  g.globalAlpha = 1;
  for (let p = 0; p < T; p++) {
    const w = Math.max(.5, wide[p] * .62);
    g.fillStyle = ink.weft; g.fillRect(X, Y + lo[p] + (wide[p] - w) / 2, S, w);
    g.fillStyle = ink.warp; g.fillRect(X + lo[p] + (wide[p] - w) / 2, Y, w, S);
  }
  // Over and under, where the threads are broad enough to show it.
  if (S / T > 3.2) {
    g.fillStyle = ink.weft;
    for (let r = 0; r < T; r++) for (let c = 0; c < T; c++) {
      const w = wide[c], h = wide[r];
      if ((r + c) & 1) g.fillRect(X + lo[c] - w * .12, Y + lo[r] + h * .2, w * 1.24, h * .6);
      else g.fillRect(X + lo[c] + w * .2, Y + lo[r] - h * .12, w * .6, h * 1.24);
    }
  }

  // Where one part uses another the cloth takes the used part's colour, deeper
  // the more of their possible file pairs are tied.
  const G = groups.length, filled = new Map();
  for (const t of ties) {
    const u = groupAt[pos[t.a]], v = groupAt[pos[t.b]];
    if (u >= 0 && v >= 0) filled.set(u * G + v, (filled.get(u * G + v) || 0) + 1);
  }
  for (let u = 0; u < G; u++) for (let v = 0; v < G; v++) {
    const n = filled.get(u * G + v) || 0;
    if (!n && u !== v) continue;
    const [r0, r1] = box(groups[u]), [c0, c1] = box(groups[v]);
    const share = n / (holds[groups[u]] * holds[groups[v]]);
    g.globalAlpha = u === v ? (DARK ? .17 : .13) - .09 * Math.min(1, (r1 - r0) / S * 1.6) : Math.min(.2, .025 + Math.sqrt(share) * .3);
    g.fillStyle = u > v ? ink.back : dye(v);
    if (u > v) g.globalAlpha *= .6;
    g.fillRect(X + c0, Y + r0, c1 - c0, r1 - r0);
  }
  g.globalAlpha = 1;

  // ---------- knots
  const back = [], fore = [];
  for (const t of ties) (pos[t.b] < pos[t.a] ? back : fore).push(t);
  const byPlace = (s, t) => pos[s.a] - pos[t.a] || pos[s.b] - pos[t.b];
  fore.sort(byPlace); back.sort(byPlace);
  const least = Math.max(2, Math.min(2.6, S / 420));
  const heft = n => .6 + .4 * Math.min(1, Math.log2(1 + n) / 4);
  for (const t of fore) {
    const r = pos[t.a], c = pos[t.b];
    // A float: the row's thread passing over the column's.
    const w = Math.max(least * 1.25, wide[c] * 1.02), h = Math.max(least, wide[r] * .76);
    const x = X + lo[c] + (wide[c] - w) / 2, y = Y + lo[r] + (wide[r] - h) / 2;
    g.globalAlpha = heft(t.n);
    g.fillStyle = dye(groupAt[c]);
    g.beginPath(); g.roundRect(x, y, w, h, Math.min(w, h) * .42); g.fill();
    if (h > 4) { g.globalAlpha = .28; g.fillStyle = '#fff'; g.fillRect(x + w * .14, y + h * .18, w * .72, h * .16); }
  }
  g.globalAlpha = 1;

  // The diagonal: each file meeting itself, the seam the two halves fold on.
  g.fillStyle = ink.spine;
  for (let p = 0; p < T; p++) {
    const d = Math.max(1, wide[p] * .42);
    g.save(); g.translate(X + lo[p] + wide[p] / 2, Y + lo[p] + wide[p] / 2); g.rotate(Math.PI / 4);
    g.fillRect(-d / 2, -d / 2, d, d); g.restore();
  }

  // Folders as hems around their own squares.
  g.lineWidth = 1;
  for (let i = 0; i < N; i++) {
    if (!i || !isFolder(i) || holds[i] < 2) continue;
    const [a, b] = box(i), main = groups.includes(i);
    if (b - a < (main ? 6 : 16)) continue;
    // Each folder inside a part is dyed once more, so depth shows as depth of colour.
    const of = groups.findIndex(n => within(i, n));
    if (!main && of >= 0) { g.fillStyle = dye(of); g.globalAlpha = .05; g.fillRect(X + a, Y + a, b - a, b - a); }
    g.strokeStyle = ink.line; g.globalAlpha = main ? 1 : .7;
    g.strokeRect(X + a - .5, Y + a - .5, b - a + 1, b - a + 1);
  }
  g.globalAlpha = 1;

  // ---------- stains: what is used against the direction
  const looped = back.filter(t => loop[pos[t.a]] >= 0 && loop[pos[t.a]] === loop[pos[t.b]]);
  const mid = p => lo[p] + wide[p] / 2;
  // The way round: from the stain to the diagonal and on, the circle it closes.
  g.strokeStyle = ink.back; g.lineWidth = 1;
  g.globalAlpha = Math.max(.04, Math.min(.5, 1.3 / Math.sqrt(looped.length + 1)));
  g.beginPath();
  for (const t of looped) {
    const r = pos[t.a], c = pos[t.b];
    g.moveTo(X + mid(c), Y + mid(c)); g.lineTo(X + mid(c), Y + mid(r)); g.lineTo(X + mid(r), Y + mid(r));
  }
  g.stroke();
  const real = new Set(looped);
  // Few stains are given a bleed so that they are found; many need none.
  const bleed = Math.max(0, Math.min(.14, (120 - back.length) / 600));
  for (const t of back) {
    const r = pos[t.a], c = pos[t.b], x = X + mid(c), y = Y + mid(r);
    const d = Math.max(back.length > 150 ? 2.7 : 3.6, Math.min(wide[r], wide[c]) * .95);
    g.fillStyle = g.strokeStyle = ink.back;
    if (bleed) { g.globalAlpha = bleed; g.beginPath(); g.arc(x, y, d * 1.6, 0, 7); g.fill(); }
    g.globalAlpha = 1;
    const k = real.has(t) ? d * .72 : d * .62;
    g.beginPath(); g.moveTo(x, y - k); g.lineTo(x + k, y); g.lineTo(x, y + k); g.lineTo(x - k, y); g.closePath();
    if (real.has(t)) g.fill(); else { g.lineWidth = d < 5 ? .9 : 1.4; g.stroke(); }
  }
  g.globalAlpha = 1;

  // ---------- selvedge: the part each thread belongs to, along top and left
  groups.forEach((n, k) => {
    const [a, b] = box(n);
    g.fillStyle = dye(k);
    g.fillRect(X - 9, Y + a, 5, Math.max(1, b - a));
    g.fillRect(X + a, Y - 9, Math.max(1, b - a), 5);
  });

  if (!LABELS) return;

  // ---------- words
  const font = (px, weight) => { g.font = `${weight || 400} ${px}px -apple-system, BlinkMacSystemFont, sans-serif`; };
  const fit = (s, w) => { if (g.measureText(s).width <= w) return s; while (s.length > 2 && g.measureText('…' + s).width > w) s = s.slice(1); return '…' + s; };
  const fullName = n => n ? chain(n).slice(1).map(j => nodes[j].name).join('/') : nodes[0].name;
  // Names shared by every part are left off.
  let cut = groups.map(n => fullName(n).split('/'));
  while (cut.length > 1 && cut.every(c => c.length > 1 && c[0] === cut[0][0])) cut = cut.map(c => c.slice(1));
  const names = cut.map(c => c.join('/').replace(/\/src(?=\/|$)/g, ''));

  font(11.5);
  const tags = groups.map((n, k) => { const [a, b] = box(n); return { k, a, b, y: (a + b) / 2, big: holds[n] * 100 + (b - a) }; });
  const room = Math.floor(S / 14);
  const shown = tags.slice().sort((s, t) => (t.b - t.a) - (s.b - s.a)).slice(0, room).sort((s, t) => s.y - t.y);
  let prev = -1e9;
  for (const t of shown) { t.at = Math.max(t.y, prev + 14); prev = t.at; }
  let next = S + 2;
  for (let i = shown.length - 1; i >= 0; i--) { shown[i].at = Math.min(shown[i].at, next - 7); next = shown[i].at - 7; }
  g.textBaseline = 'middle'; g.textAlign = 'right';
  for (const t of shown) {
    g.strokeStyle = dye(t.k); g.globalAlpha = .65; g.lineWidth = 1;
    g.beginPath(); g.moveTo(X - 10, Y + t.y); g.lineTo(X - 16, Y + t.y); g.lineTo(X - 24, Y + t.at); g.lineTo(X - 28, Y + t.at); g.stroke();
    g.globalAlpha = 1; g.fillStyle = dye(t.k);
    g.fillText(fit(names[t.k], X - 40), X - 32, Y + t.at);
  }

  g.textAlign = 'center'; g.fillStyle = ink.dim; font(11.5);
  g.fillText('used →  the same files in the same order; the most built upon lie to the right', X + S / 2, Y - 22);
  g.save(); g.translate(Math.max(12, X - LEFT + 16), Y + S / 2); g.rotate(-Math.PI / 2); g.fillText('← is used by · users lie at the top', 0, 0); g.restore();

  // Folders within a part are named inside their own square, in the bare corner
  // under the seam, and only where no stain would be covered.
  const taken = [[X, Y + S - 30, X + 330, Y + S]];
  const clear = (x0, y0, x1, y1) => !taken.some(r => x0 < r[2] && x1 > r[0] && y0 < r[3] && y1 > r[1])
    && !back.some(t => { const x = X + mid(pos[t.b]), y = Y + mid(pos[t.a]); return x > x0 - 4 && x < x1 + 4 && y > y0 - 4 && y < y1 + 4; });
  const inner = [];
  for (let i = 1; i < N; i++) if (isFolder(i) && holds[i] > 2 && !groups.includes(i) && groups.some(n => within(i, n))) inner.push(i);
  inner.sort((a, b) => holds[b] - holds[a] || a - b);
  font(10.5);
  for (const i of inner) {
    const [a, b] = box(i), name = nodes[i].name.replace(/\/src$/, '');
    const w = g.measureText(name).width;
    if (name === 'src' || b - a < Math.max(46, (w + 10) * 1.15)) continue;
    const x0 = X + a + 4, y0 = Y + b - 16;
    if (!clear(x0, y0, x0 + w + 4, y0 + 13)) continue;
    taken.push([x0, y0, x0 + w + 4, y0 + 13]);
    g.textAlign = 'left'; g.fillStyle = ink.text; g.globalAlpha = .78; g.fillText(name, x0 + 1, y0 + 7); g.globalAlpha = 1;
  }

  // A word in the bare half, where there is room for it.
  const tag = (text, x, y, color) => {
    font(11.5); const w = g.measureText(text).width;
    g.fillStyle = ink.cloth; g.globalAlpha = .88; g.fillRect(x - 6, y - 9, w + 12, 18); g.globalAlpha = 1;
    g.fillStyle = color; g.textAlign = 'left'; g.fillText(text, x, y);
  };
  // Never over a stain: if one lies there, the count beside the cloth says it.
  if (!back.some(t => mid(pos[t.b]) < 340 && mid(pos[t.a]) > S - 34)) {
    if (!back.length) tag('bare: nothing is used against the direction', X + 14, Y + S - 18, ink.dim);
    else tag(`below the seam: ${plural(back.length, 'tie runs', 'ties run')} backwards`, X + 14, Y + S - 18, ink.back);
  }

  // ---------- how to read it
  const px = X + S + 26, pw = W - px - 14;
  if (pw < 150) return;
  let y = Y + 8;
  const say = (text, color, weight, size_) => {
    font(size_ || 11.5, weight); g.fillStyle = color || ink.dim; g.textAlign = 'left';
    let line = '';
    for (const word of text.split(' ')) {
      if (line && g.measureText(line + ' ' + word).width > pw) { g.fillText(line, px, y); y += 15; line = word; }
      else line = line ? line + ' ' + word : word;
    }
    g.fillText(line, px, y); y += 15;
  };
  say(nodes[0].name, ink.text, 600, 17); y += 2;
  say(`${plural(T, 'file')}, ${plural(ties.length, 'tie')} between them`); y += 12;
  say('How to read the cloth', ink.text, 600, 13); y += 4;
  say('Each file is one thread, across and down, in the same order: the slanted line of small diamonds, the seam, is each file meeting itself. A stitch means: the file of this row uses the file of that column.');
  y += 8;
  // A small cloth with the four shapes to look for.
  const s = Math.min(pw, 170), c = s / 10, ox = px, oy = y - 4;
  g.fillStyle = ink.cloth; g.fillRect(ox, oy, s, s);
  g.strokeStyle = ink.line; g.lineWidth = 1;
  for (const [a, b] of [[0, 3], [3, 7]]) g.strokeRect(ox + a * c, oy + a * c, (b - a) * c, (b - a) * c);
  g.fillStyle = ink.spine; for (let i = 0; i < 10; i++) g.fillRect(ox + i * c + c * .35, oy + i * c + c * .35, c * .3, c * .3);
  const stitch = (r, col, color) => { g.fillStyle = color; g.beginPath(); g.roundRect(ox + col * c + c * .08, oy + r * c + c * .2, c * .84, c * .6, c * .25); g.fill(); };
  for (const [r, k] of [[0, 1], [0, 2], [1, 2]]) stitch(r, k, dye(0));
  for (const [r, k] of [[3, 4], [3, 6], [4, 5], [5, 6]]) stitch(r, k, dye(1));
  for (const r of [0, 1, 3, 4, 5, 6, 7]) stitch(r, 8, dye(2));
  for (const r of [1, 4, 6, 8]) stitch(r, 9, dye(2));
  g.fillStyle = ink.back; { const x = ox + 3.5 * c, yy = oy + 6.5 * c; g.beginPath(); g.moveTo(x, yy - c * .55); g.lineTo(x + c * .55, yy); g.lineTo(x, yy + c * .55); g.lineTo(x - c * .55, yy); g.fill(); }
  const num = (t, x, yy, color) => { g.fillStyle = ink.cloth; g.beginPath(); g.arc(x, yy, 7.5, 0, 7); g.fill(); g.strokeStyle = color; g.stroke(); font(10, 600); g.fillStyle = color; g.textAlign = 'center'; g.fillText(t, x, yy + .5); };
  num('1', ox + 5.9 * c, oy + 2.1 * c, ink.text); num('2', ox + 8.5 * c, oy + 2.5 * c, ink.text); num('3', ox + 2 * c, oy + 8 * c, ink.text); num('4', ox + 3.5 * c, oy + 5 * c, ink.back);
  y = oy + s + 16;
  say('1  A square on the seam: a part whose files work with each other.');
  say('2  A stripe: something many others are built on.');
  say('3  A bare lower half: use flows one way.');
  say('4  An orange knot below the seam: use running backwards. A line to the seam marks a real circle of files; a hollow knot is only against the order of the folders.', ink.back);
  y += 10;
  say('In this one', ink.text, 600, 13); y += 2;
  const pct = v => (v > 0 && v < .01 ? 'under 1' : Math.round(v * 100)) + '%';
  const inside = ties.filter(t => groupAt[pos[t.a]] === groupAt[pos[t.b]]).length;
  if (ties.length) {
    say(`${pct(inside / ties.length)} of ties stay inside their part`);
    say(back.length ? `${pct(back.length / ties.length)} of ties run backwards (${back.length})` : 'no tie runs backwards', back.length ? ink.back : ink.dim);
  }
  const caught = loops.reduce((a, l) => a + l.length, 0);
  say(loops.length ? `${plural(caught, 'file')} of ${T} ${caught === 1 ? 'is' : 'are'} caught in ${plural(loops.length, 'circle')}; the largest holds ${Math.max(...loops.map(l => l.length))}` : 'no files use each other in a circle');
  const bare = threads.filter(f => !degree[f]).length;
  if (bare) say(`${plural(bare, 'file')} with no ties (thinnest threads)`);
  const within_ = links.filter(l => fileOf[l[0]] >= 0 && fileOf[l[0]] === fileOf[l[1]]).length;
  if (within_) say(`${plural(within_, 'use')} inside single files ${within_ === 1 ? 'is' : 'are'} not drawn`);
  y += 6;
  say('A broader thread is a file with more ties. A stronger stitch is used more often. Colour is the part being used. Orange knots are drawn a little larger than other stitches, so that none is lost.');
}
